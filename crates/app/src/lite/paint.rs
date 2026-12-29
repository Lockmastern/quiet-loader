//! Draws egui's triangles into memory, so no graphics driver has to be loaded.
use egui::epaint::{ClippedPrimitive, ImageData, Mesh, Primitive, Vertex};
use egui::{Color32, Rect, TextureId, TexturesDelta};
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};

struct Texture {
    size: [usize; 2],
    pixels: Vec<Color32>,
}

#[derive(Default)]
pub struct Canvas {
    pub size: [usize; 2],
    /// 0x00RRGGBB, top row first.
    pub pixels: Vec<u32>,
    textures: HashMap<TextureId, Texture>,
}

impl Canvas {
    pub fn update_textures(&mut self, delta: &TexturesDelta) {
        for (id, changes) in &delta.set {
            for change in changes {
                let ImageData::Color(image) = &change.image;
                let Some([left, top]) = change.pos else {
                    self.textures.insert(*id, Texture { size: image.resolution(), pixels: image.pixels().to_vec() });
                    continue;
                };
                let Some(texture) = self.textures.get_mut(id) else { continue };
                for (y, row) in image.pixels().chunks_exact(image.resolution()[0]).enumerate() {
                    let start = (top + y) * texture.size[0] + left;
                    texture.pixels[start..start + row.len()].copy_from_slice(row);
                }
            }
        }
    }

    /// Call after painting.
    pub fn free_textures(&mut self, delta: &TexturesDelta) {
        for id in &delta.free {
            self.textures.remove(id);
        }
    }

    pub fn paint(&mut self, size: [usize; 2], scale: f32, primitives: &[ClippedPrimitive]) {
        if self.size != size {
            self.size = size;
            self.pixels = vec![0; size[0] * size[1]];
        }
        for ClippedPrimitive { clip_rect, primitive } in primitives {
            let Primitive::Mesh(mesh) = primitive else { continue };
            let Some(texture) = self.textures.get(&mesh.texture_id) else { continue };
            let clip = clip_pixels(*clip_rect, scale, size);
            paint_mesh(&mut self.pixels, size[0], clip, scale, mesh, texture);
        }
    }
}

/// A number that changes with the picture.
pub fn identify(picture: &[ClippedPrimitive], size: [usize; 2]) -> u64 {
    let mut hash = DefaultHasher::new();
    size.hash(&mut hash);
    for part in picture {
        let r = part.clip_rect;
        [r.min.x, r.min.y, r.max.x, r.max.y].map(f32::to_bits).hash(&mut hash);
        if let Primitive::Mesh(mesh) = &part.primitive {
            mesh.texture_id.hash(&mut hash);
            mesh.indices.hash(&mut hash);
            for v in &mesh.vertices {
                ([v.pos.x, v.pos.y, v.uv.x, v.uv.y].map(f32::to_bits), v.color).hash(&mut hash);
            }
        }
    }
    hash.finish()
}

/// Left, top, right and bottom, the last two exclusive.
fn clip_pixels(clip: Rect, scale: f32, size: [usize; 2]) -> [i32; 4] {
    let at = |v: f32, max: usize| ((v * scale).round() as i32).clamp(0, max as i32);
    [at(clip.left(), size[0]), at(clip.top(), size[1]), at(clip.right(), size[0]), at(clip.bottom(), size[1])]
}

fn paint_mesh(pixels: &mut [u32], width: usize, clip: [i32; 4], scale: f32, mesh: &Mesh, texture: &Texture) {
    for corners in mesh.indices.chunks_exact(3) {
        let v = [0, 1, 2].map(|i| mesh.vertices[corners[i] as usize]);
        triangle(pixels, width, clip, v.map(|v| Vertex { pos: v.pos * scale, ..v }), texture);
    }
}

/// Fills the pixels whose centers are inside. Triangles that share an edge never overlap or
/// leave a gap, because the edge is computed the same way for both.
fn triangle(pixels: &mut [u32], width: usize, clip: [i32; 4], v: [Vertex; 3], texture: &Texture) {
    let [a, b, c] = v.map(|v| v.pos);
    let area = (b.x - a.x) * (c.y - a.y) - (c.x - a.x) * (b.y - a.y);
    if area.abs() < 1e-6 || !area.is_finite() {
        return;
    }
    let same_color = v[0].color == v[1].color && v[1].color == v[2].color;
    let solid = (same_color && v[0].uv == v[1].uv && v[1].uv == v[2].uv).then(|| {
        let color = v[0].color.to_array().map(f32::from);
        shade(color, texture.sample(v[0].uv.x, v[0].uv.y))
    });
    if solid.is_some_and(|c| c == [0; 4]) {
        return;
    }
    // Color and texture position change evenly across a triangle.
    let values = v.map(|v| {
        let [r, g, b, a] = v.color.to_array().map(f32::from);
        [r, g, b, a, v.uv.x, v.uv.y]
    });
    let mut per_x = [0.0; 6];
    let mut per_y = [0.0; 6];
    for i in 0..6 {
        let (one, two) = (values[1][i] - values[0][i], values[2][i] - values[0][i]);
        per_x[i] = (one * (c.y - a.y) - two * (b.y - a.y)) / area;
        per_y[i] = (two * (b.x - a.x) - one * (c.x - a.x)) / area;
    }

    let first = |edge: f32| (edge - 0.5).ceil() as i32;
    let top = first(a.y.min(b.y).min(c.y)).max(clip[1]);
    let bottom = first(a.y.max(b.y).max(c.y)).min(clip[3]);
    for y in top..bottom {
        let center = y as f32 + 0.5;
        let (mut left, mut right) = (f32::INFINITY, f32::NEG_INFINITY);
        for (p, q) in [(a, b), (b, c), (c, a)] {
            let (p, q) = if (p.y, p.x) <= (q.y, q.x) { (p, q) } else { (q, p) };
            if p.y <= center && center < q.y {
                let x = p.x + (center - p.y) * (q.x - p.x) / (q.y - p.y);
                left = left.min(x);
                right = right.max(x);
            }
        }
        let (from, to) = (first(left).max(clip[0]), first(right).min(clip[2]));
        if from >= to {
            continue;
        }
        let row = &mut pixels[y as usize * width..][from as usize..to as usize];
        if let Some(color) = solid {
            if color[3] == 255 {
                row.fill(u32::from_be_bytes([0, color[0], color[1], color[2]]));
            } else {
                row.iter_mut().for_each(|p| *p = blend(*p, color));
            }
            continue;
        }
        let (dx, dy) = (from as f32 + 0.5 - a.x, center - a.y);
        let mut value: [f32; 6] = std::array::from_fn(|i| values[0][i] + per_x[i] * dx + per_y[i] * dy);
        for pixel in row {
            let [r, g, b, a, u, v] = value;
            *pixel = blend(*pixel, shade([r, g, b, a], texture.sample(u, v)));
            for i in 0..6 {
                value[i] += per_x[i];
            }
        }
    }
}

fn shade(color: [f32; 4], texel: [f32; 4]) -> [u8; 4] {
    std::array::from_fn(|i| (color[i] * texel[i] / 255.0 + 0.5) as u8)
}

/// Draws a color with premultiplied alpha over a pixel.
fn blend(below: u32, [r, g, b, a]: [u8; 4]) -> u32 {
    let [_, r0, g0, b0] = below.to_be_bytes();
    let keep = 255 - a as u32;
    let mix = |top: u8, below: u8| (top as u32 + (below as u32 * keep + 127) / 255).min(255) as u8;
    u32::from_be_bytes([0, mix(r, r0), mix(g, g0), mix(b, b0)])
}

impl Texture {
    /// Blends the four nearest texels.
    fn sample(&self, u: f32, v: f32) -> [f32; 4] {
        let split = |t: f32, size: usize| {
            let at = (t * size as f32 - 0.5).clamp(0.0, (size - 1) as f32);
            (at as usize, (at as usize + 1).min(size - 1), at.fract())
        };
        let (x0, x1, fx) = split(u, self.size[0]);
        let (y0, y1, fy) = split(v, self.size[1]);
        let texel = |x: usize, y: usize| self.pixels[y * self.size[0] + x].to_array();
        let (p, q, r, s) = (texel(x0, y0), texel(x1, y0), texel(x0, y1), texel(x1, y1));
        std::array::from_fn(|i| {
            let top = p[i] as f32 * (1.0 - fx) + q[i] as f32 * fx;
            let bottom = r[i] as f32 * (1.0 - fx) + s[i] as f32 * fx;
            top * (1.0 - fy) + bottom * fy
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{pos2, vec2};

    fn canvas(texture: [Color32; 4]) -> Canvas {
        let textures = HashMap::from([(TextureId::default(), Texture { size: [2, 2], pixels: texture.to_vec() })]);
        Canvas { textures, ..Default::default() }
    }

    fn show(canvas: &mut Canvas, clip: Rect, mesh: Mesh) {
        canvas.paint([10, 10], 1.0, &[ClippedPrimitive { clip_rect: clip, primitive: Primitive::Mesh(mesh) }]);
    }

    #[test]
    fn a_see_through_square_covers_each_pixel_once() {
        let mut canvas = canvas([Color32::WHITE; 4]);
        let mut mesh = Mesh::default();
        mesh.add_colored_rect(Rect::from_min_size(pos2(1.0, 1.0), vec2(6.0, 6.0)), Color32::from_white_alpha(100));
        show(&mut canvas, Rect::from_min_max(pos2(0.0, 0.0), pos2(5.0, 10.0)), mesh);
        for (i, pixel) in canvas.pixels.iter().enumerate() {
            let inside = (1..5).contains(&(i % 10)) && (1..7).contains(&(i / 10));
            assert_eq!(*pixel, if inside { 0x646464 } else { 0 }, "pixel {i}");
        }
    }

    #[test]
    fn textures_and_colors_multiply() {
        let mut canvas = canvas([Color32::RED, Color32::GREEN, Color32::BLUE, Color32::WHITE]);
        let mut mesh = Mesh::default();
        let all = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
        mesh.add_rect_with_uv(Rect::from_min_size(pos2(0.0, 0.0), vec2(2.0, 2.0)), all, Color32::from_gray(128));
        show(&mut canvas, Rect::EVERYTHING, mesh);
        let corner = [0, 1, 10, 11].map(|i| canvas.pixels[i]);
        assert_eq!(corner, [0x800000, 0x008000, 0x000080, 0x808080]);
    }
}
