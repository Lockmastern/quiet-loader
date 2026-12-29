//! The light version: one window, drawn on the CPU and only when something changes.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod paint;

use egui::{ViewportEvent, ViewportId, ViewportInfo};
use paint::Canvas;
use quiet_loader::app::App;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Gdi::{
    GetDC, ReleaseDC, StretchDIBits, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS, SRCCOPY,
};
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::platform::windows::WindowAttributesExtWindows;
use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
use winit::window::{Icon, Window, WindowId};

/// Shortest time between frames.
const FRAME: Duration = Duration::from_millis(16);

/// The time at which something wants the next frame.
type Wake = Instant;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let events = EventLoop::<Wake>::with_user_event().build()?;
    let ctx = egui::Context::default();
    let wake = events.create_proxy();
    ctx.set_request_repaint_callback(move |info| {
        if let Some(at) = Instant::now().checked_add(info.delay) {
            let _ = wake.send_event(at);
        }
    });
    let app = App::new(&ctx, false);
    let mut shell =
        Shell { ctx, app, view: None, canvas: Canvas::default(), last: Instant::now(), next: None, shown: 0 };
    events.run_app(&mut shell)?;
    Ok(())
}

struct View {
    window: Window,
    input: egui_winit::State,
    info: ViewportInfo,
}

struct Shell {
    ctx: egui::Context,
    app: App,
    view: Option<View>,
    canvas: Canvas,
    last: Instant,
    next: Option<Instant>,
    /// Identifies the picture in `canvas`.
    shown: u64,
}

impl Shell {
    fn wake_at(&mut self, at: Instant) {
        let at = at.max(self.last + FRAME);
        self.next = Some(self.next.map_or(at, |next| next.min(at)));
    }

    fn frame(&mut self, events: &ActiveEventLoop) {
        let Some(View { window, input, info }) = &mut self.view else { return };
        self.last = Instant::now();
        self.next = None;
        egui_winit::update_viewport_info(info, &self.ctx, window, false);
        let mut raw = input.take_egui_input(window);
        raw.viewports.insert(ViewportId::ROOT, info.clone());
        info.events.clear();

        let mut output = self.ctx.run_ui(raw, |ui| {
            self.app.update(&ui.ctx().clone());
            self.app.draw(ui);
        });
        input.handle_platform_output(window, output.platform_output);
        for (_, view) in output.viewport_output {
            egui_winit::process_viewport_commands(&self.ctx, info, view.commands, window, &mut Vec::new());
        }
        if info.events.contains(&ViewportEvent::Close) {
            events.exit();
        }

        let size = window.inner_size();
        let size = [size.width as usize, size.height as usize];
        let scale = output.pixels_per_point;
        let textures = !output.textures_delta.is_empty();
        self.canvas.update_textures(&output.textures_delta);
        if size[0] > 0 && size[1] > 0 {
            let picture = self.ctx.tessellate(output.shapes, scale);
            let id = identify(&picture, size);
            if textures || id != self.shown {
                self.shown = id;
                self.canvas.paint(size, scale, &picture);
                show(window, &self.canvas);
            }
        }
        self.canvas.free_textures(&output.textures_delta);
        output.textures_delta.clear();
    }
}

fn identify(picture: &[egui::ClippedPrimitive], size: [usize; 2]) -> u64 {
    let mut hash = DefaultHasher::new();
    size.hash(&mut hash);
    for part in picture {
        let r = part.clip_rect;
        [r.min.x, r.min.y, r.max.x, r.max.y].map(f32::to_bits).hash(&mut hash);
        if let egui::epaint::Primitive::Mesh(mesh) = &part.primitive {
            mesh.texture_id.hash(&mut hash);
            mesh.indices.hash(&mut hash);
            for v in &mesh.vertices {
                ([v.pos.x, v.pos.y, v.uv.x, v.uv.y].map(f32::to_bits), v.color).hash(&mut hash);
            }
        }
    }
    hash.finish()
}

/// Copies the picture to the window.
fn show(window: &Window, canvas: &Canvas) {
    let Ok(RawWindowHandle::Win32(handle)) = window.window_handle().map(|h| h.as_raw()) else { return };
    let hwnd = HWND(handle.hwnd.get() as *mut _);
    let [width, height] = canvas.size.map(|v| v as i32);
    let info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: width,
            biHeight: -height, // top row first
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };
    unsafe {
        let dc = GetDC(Some(hwnd));
        let pixels = Some(canvas.pixels.as_ptr().cast());
        StretchDIBits(dc, 0, 0, width, height, 0, 0, width, height, pixels, &info, DIB_RGB_COLORS, SRCCOPY);
        ReleaseDC(Some(hwnd), dc);
    }
}

impl ApplicationHandler<Wake> for Shell {
    fn resumed(&mut self, events: &ActiveEventLoop) {
        if self.view.is_some() {
            return;
        }
        let logo = quiet_loader::ui::logo();
        let attributes = Window::default_attributes()
            .with_title("Quiet Loader")
            .with_window_icon(Icon::from_rgba(logo.rgba, logo.width, logo.height).ok())
            .with_decorations(false) // ui/window.rs draws the buttons and handles moving
            .with_undecorated_shadow(true)
            .with_visible(false)
            .with_inner_size(LogicalSize::new(760.0, 540.0))
            .with_min_inner_size(LogicalSize::new(620.0, 400.0));
        let window = events.create_window(attributes).expect("Windows can open a window");
        let scale = Some(window.scale_factor() as f32);
        let input = egui_winit::State::new(self.ctx.clone(), ViewportId::ROOT, events, scale, None, None);
        self.view = Some(View { window, input, info: ViewportInfo::default() });
        self.frame(events);
        if let Some(view) = &self.view {
            view.window.set_visible(true);
            quiet_loader::ui::sound::startup();
        }
    }

    fn user_event(&mut self, _: &ActiveEventLoop, at: Wake) {
        self.wake_at(at);
    }

    fn window_event(&mut self, events: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        let Some(view) = &mut self.view else { return };
        let wants_frame = view.input.on_window_event(&view.window, &event).repaint;
        match event {
            WindowEvent::CloseRequested => events.exit(),
            WindowEvent::RedrawRequested => show(&view.window, &self.canvas),
            // At once, so the picture keeps up with the window's edge.
            WindowEvent::Resized(_) => self.frame(events),
            _ if wants_frame => self.wake_at(Instant::now()),
            _ => {}
        }
    }

    // Frames run from here and not from RedrawRequested, which stops while the window is minimized.
    fn about_to_wait(&mut self, events: &ActiveEventLoop) {
        if self.next.is_some_and(|at| at <= Instant::now()) {
            self.frame(events);
        }
        events.set_control_flow(self.next.map_or(ControlFlow::Wait, ControlFlow::WaitUntil));
    }
}
