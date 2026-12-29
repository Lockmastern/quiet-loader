//! The same window drawn a second time, for the menu inside the game.
//!
//! The pipes are too slow for pictures, so they go through shared memory. It starts with four
//! numbers (see [`Shared::publish`]) followed by two pictures of the largest size.
use crate::paint::{identify, Canvas};
use egui::{pos2, vec2, Event, Modifiers, MouseWheelUnit, PointerButton, Pos2, RawInput, Rect, ViewportCommand, ViewportId};
use quiet_loader::app::{App, Pointer};
use quiet_loader::ui::{self, keyboard};
use std::hash::{BuildHasher, Hasher, RandomState};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Instant;
use windows::core::HSTRING;
use windows::Win32::Foundation::{CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, HANDLE, INVALID_HANDLE_VALUE};
use windows::Win32::System::Memory::{
    CreateFileMappingW, MapViewOfFile, UnmapViewOfFile, FILE_MAP_WRITE, MEMORY_MAPPED_VIEW_ADDRESS, PAGE_READWRITE,
};

const WIDTH: f32 = 760.0;
const HEIGHT: f32 = 540.0;
/// Pixels per point. The game shows the picture larger than a screen does.
const SCALE: f32 = 1.5;
const MAX: [usize; 2] = [(WIDTH * SCALE) as usize, ((HEIGHT + keyboard::HEIGHT) * SCALE) as usize];
const HEADER: usize = 4;

pub struct Panel {
    ctx: egui::Context,
    canvas: Canvas,
    shared: Shared,
    started: Instant,
    shown: u64,
    at: Option<Pos2>,
    down: bool,
    /// The window saw the press, not the keyboard.
    held: bool,
    typing: bool,
}

impl Panel {
    /// `wake` is called when something wants another frame.
    pub fn new(wake: impl Fn(egui::RequestRepaintInfo) + Send + Sync + 'static) -> windows::core::Result<Self> {
        let ctx = egui::Context::default();
        ctx.set_request_repaint_callback(wake);
        ui::style(&ctx);
        ui::draw_for_game(&ctx);
        ctx.options_mut(|o| {
            // A hand moves while it pulls the trigger, and that takes longer than a mouse click.
            o.input_options.max_click_dist = 24.0;
            o.input_options.max_click_duration = 3.0;
        });
        let (canvas, shared) = (Canvas::default(), Shared::new()?);
        Ok(Self { ctx, canvas, shared, started: Instant::now(), shown: 0, at: None, down: false, held: false, typing: false })
    }

    pub fn name(&self) -> &str {
        &self.shared.name
    }

    fn events(&mut self, input: Vec<Pointer>) -> Vec<Event> {
        let mut events = Vec::new();
        for Pointer { at, down, scroll } in input {
            let at = at.map(|(x, y)| pos2(x, y) / SCALE);
            let pressed = down && !self.down;
            let released = !down && self.held;
            self.held &= down;
            self.down = down;
            if let (true, Some(at)) = (self.typing, at.filter(|at| at.y >= HEIGHT)) {
                self.at = Some(at);
                if pressed {
                    events.extend(keyboard::key_at(HEIGHT, WIDTH, at).into_iter().flat_map(keyboard::events));
                }
                // A drag may end down here.
                if released {
                    events.push(button(at, false));
                }
                continue;
            }
            if at != self.at {
                events.push(at.map_or(Event::PointerGone, Event::PointerMoved));
            }
            let last = at.or(self.at);
            self.at = at;
            if let (true, Some(at)) = (pressed || released, last) {
                self.held = down;
                events.push(button(at, down));
            }
            if scroll != 0.0 {
                let (unit, phase, source) = (MouseWheelUnit::Line, egui::TouchPhase::Move, egui::MouseWheelSource::Wheel);
                events.push(Event::MouseWheel { unit, delta: vec2(0.0, scroll), phase, source, modifiers: Modifiers::NONE });
            }
        }
        events
    }

    /// Draws the window if anything in it changed. Returns false once the user closes it.
    pub fn frame(&mut self, app: &mut App) -> bool {
        let events = self.events(std::mem::take(&mut app.game_menu.input));
        let size = vec2(WIDTH, HEIGHT + if self.typing { keyboard::HEIGHT } else { 0.0 });
        let mut input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
            time: Some(self.started.elapsed().as_secs_f64()),
            events,
            focused: true,
            ..Default::default()
        };
        let viewport = input.viewports.entry(ViewportId::ROOT).or_default();
        viewport.native_pixels_per_point = Some(SCALE);
        // The window itself never uses the keyboard's part.
        input.safe_area_insets = Some(egui::SafeAreaInsets(egui::epaint::MarginF32 {
            bottom: size.y - HEIGHT,
            ..Default::default()
        }));

        let (typing, at) = (self.typing, self.at);
        let mut output = self.ctx.run_ui(input, |ui| {
            let window = Rect::from_min_size(Pos2::ZERO, vec2(WIDTH, HEIGHT));
            app.draw(&mut ui.new_child(egui::UiBuilder::new().max_rect(window)));
            if typing {
                let under = at.and_then(|at| keyboard::key_at(HEIGHT, WIDTH, at));
                keyboard::paint(ui.ctx(), HEIGHT, WIDTH, under);
            }
        });
        let commands = output.viewport_output.values().flat_map(|v| &v.commands);
        let close = commands.into_iter().any(|c| matches!(c, ViewportCommand::Close));

        let textures = !output.textures_delta.is_empty();
        self.canvas.update_textures(&output.textures_delta);
        let picture = self.ctx.tessellate(output.shapes, SCALE);
        let size = [(size.x * SCALE) as usize, (size.y * SCALE) as usize];
        let id = identify(&picture, size);
        if textures || id != self.shown {
            self.shown = id;
            self.canvas.paint(size, SCALE, &picture);
            self.shared.publish(size, &self.canvas.pixels);
        }
        self.canvas.free_textures(&output.textures_delta);
        output.textures_delta.clear();

        let wants = self.ctx.text_edit_focused();
        if wants != self.typing {
            self.typing = wants;
            self.ctx.request_repaint();
        }
        !close
    }
}

fn button(pos: Pos2, pressed: bool) -> Event {
    Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE }
}

struct Shared {
    name: String,
    handle: HANDLE,
    view: MEMORY_MAPPED_VIEW_ADDRESS,
    number: u32,
}

impl Shared {
    fn new() -> windows::core::Result<Self> {
        // Not guessable, so no other program can prepare it first.
        let random = || RandomState::new().build_hasher().finish();
        let name = format!("Local\\QuietLoader-{:016x}{:016x}", random(), random());
        let bytes = (HEADER + 2 * MAX[0] * MAX[1]) * 4;
        unsafe {
            let handle = CreateFileMappingW(INVALID_HANDLE_VALUE, None, PAGE_READWRITE, 0, bytes as u32, &HSTRING::from(&name))?;
            if GetLastError() == ERROR_ALREADY_EXISTS {
                let _ = CloseHandle(handle);
                return Err(ERROR_ALREADY_EXISTS.into());
            }
            let view = MapViewOfFile(handle, FILE_MAP_WRITE, 0, 0, bytes);
            if view.Value.is_null() {
                let error = windows::core::Error::from_thread();
                let _ = CloseHandle(handle);
                return Err(error);
            }
            Ok(Self { name, handle, view, number: 0 })
        }
    }

    /// The header holds the picture's number, its width and its height. Even numbers are in the
    /// first place and odd ones in the second. The game copies a picture and then looks at the
    /// number again: while it is the same, only the other place was being written.
    fn publish(&mut self, size: [usize; 2], pixels: &[u32]) {
        assert!(size[0] == MAX[0] && size[1] <= MAX[1] && pixels.len() == size[0] * size[1]);
        self.number = self.number.wrapping_add(1);
        let base = self.view.Value.cast::<u32>();
        let place = HEADER + (self.number % 2) as usize * MAX[0] * MAX[1];
        unsafe {
            for (i, pixel) in pixels.iter().enumerate() {
                base.add(place + i).write(pixel | 0xFF00_0000);
            }
            // The keyboard's height changes only between pictures, so it has a place for each.
            AtomicU32::from_ptr(base.add(1)).store(size[0] as u32, Ordering::Relaxed);
            AtomicU32::from_ptr(base.add(2 + (self.number % 2) as usize)).store(size[1] as u32, Ordering::Relaxed);
            AtomicU32::from_ptr(base).store(self.number, Ordering::Release);
        }
    }
}

impl Drop for Shared {
    fn drop(&mut self) {
        unsafe {
            let _ = UnmapViewOfFile(self.view);
            let _ = CloseHandle(self.handle);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use quiet_loader::app::Tab;
    use quiet_loader::settings::Settings;

    fn start() -> (App, Panel) {
        let mut app = App::new(&egui::Context::default(), false);
        app.settings = Settings { auto_load: false, ..Default::default() };
        (app, Panel::new(|_| {}).unwrap())
    }

    /// Points, presses and lets go, one frame each. False once the panel wants to close.
    fn click(app: &mut App, panel: &mut Panel, x: f32, y: f32) -> bool {
        [false, true, false].into_iter().all(|down| {
            app.game_menu.input.push(Pointer { at: Some((x * SCALE, y * SCALE)), down, scroll: 0.0 });
            panel.frame(app)
        })
    }

    #[test]
    fn clicks_reach_the_app_and_only_the_x_closes() {
        let (mut app, mut panel) = start();
        assert!(panel.frame(&mut app));
        assert!(app.tab == Tab::Log);
        assert!(click(&mut app, &mut panel, 25.0, 48.0));
        assert!(app.tab == Tab::Dashboard, "the first tab");
        // The strip that moves the real window, and where its other two buttons are.
        for x in [300.0, WIDTH - 57.0, WIDTH - 37.0] {
            assert!(click(&mut app, &mut panel, x, 15.0), "at {x}");
        }
        assert!(!click(&mut app, &mut panel, WIDTH - 16.0, 15.0));
    }

    #[test]
    fn pictures_arrive_whole() {
        let (mut app, mut panel) = start();
        panel.frame(&mut app);
        let number = panel.shared.number;
        panel.frame(&mut app);
        panel.frame(&mut app);
        let still = panel.shared.number;
        panel.frame(&mut app);
        assert!(number > 0 && panel.shared.number == still, "nothing is sent while nothing changes");
        let header = unsafe { std::slice::from_raw_parts(panel.shared.view.Value.cast::<u32>(), HEADER) };
        assert_eq!((header[0], header[1]), (still, 1140));
        assert_eq!(header[2 + still as usize % 2], 810);
        let start = HEADER + (still % 2) as usize * MAX[0] * MAX[1];
        let pixels = unsafe { std::slice::from_raw_parts(panel.shared.view.Value.cast::<u32>().add(start), 1140 * 810) };
        assert!(pixels.iter().zip(&panel.canvas.pixels).all(|(a, b)| *a == b | 0xFF00_0000));
    }

    #[test]
    fn keyboard_goes_under_the_window() {
        let (mut app, mut panel) = start();
        app.tab = Tab::Misc; // Nothing moves there.
        for _ in 0..3 {
            panel.frame(&mut app);
        }
        let window = panel.canvas.pixels.clone();
        panel.typing = true;
        panel.shown = 0;
        panel.frame(&mut app);
        assert_eq!(panel.canvas.size, [1140, 1008]);
        let (top, keys) = panel.canvas.pixels.split_at(1140 * 810);
        let changed: Vec<_> = (0..window.len()).filter(|i| top[*i] != window[*i]).map(|i| (i % 1140, i / 1140)).collect();
        assert!(changed.is_empty(), "the window stays as it was, not {:?} to {:?}", changed.first(), changed.last());
        // Black letters on gray keys.
        let black = keys.iter().filter(|p| **p == 0).count();
        assert!(black > 100 && black < keys.len() / 10, "{black} black pixels");
    }

    #[test]
    fn the_wheel_scrolls() {
        let (mut app, mut panel) = start();
        for _ in 0..60 {
            app.add_log(false, "line");
        }
        for _ in 0..3 {
            panel.frame(&mut app);
        }
        let before = panel.shown;
        app.game_menu.input.push(Pointer { at: Some((500.0, 600.0)), down: false, scroll: -3.0 });
        for _ in 0..20 {
            panel.frame(&mut app);
        }
        assert_ne!(panel.shown, before);
    }

    /// Fills the Log tab, and returns the page's position after each of `steps`.
    fn scroll(steps: &[(f32, f32, bool)]) -> Vec<u64> {
        let (mut app, mut panel) = start();
        for i in 0..60 {
            app.add_log(false, format!("line {i}"));
        }
        for _ in 0..3 {
            panel.frame(&mut app);
        }
        let step = |(x, y, down): &(f32, f32, bool)| {
            app.game_menu.input.push(Pointer { at: Some((x * SCALE, y * SCALE)), down: *down, scroll: 0.0 });
            for _ in 0..4 {
                std::thread::sleep(std::time::Duration::from_millis(5));
                panel.frame(&mut app);
            }
            // The page without the buttons and the status.
            let row = 1140 * (80.0 * SCALE) as usize;
            let mut hash = std::hash::DefaultHasher::new();
            std::hash::Hash::hash(&panel.canvas.pixels[row..1140 * 740], &mut hash);
            hash.finish()
        };
        steps.iter().map(step).collect()
    }

    #[test]
    fn arrows_scroll_while_held() {
        let (up, down) = (678.0, 726.0);
        let at = scroll(&[(down, 48.0, false), (down, 48.0, true), (down, 48.0, true), (down, 48.0, false), (down, 48.0, false)]);
        assert!(at[0] != at[1] && at[1] != at[2], "moves while held");
        assert_eq!(at[3], at[4], "stops when let go");
        let steps: Vec<_> = [(down, true), (up, false), (up, true), (up, true), (up, true), (up, true), (up, false)].map(|(x, d)| (x, 48.0, d)).into();
        let back = scroll(&steps);
        assert_eq!(back[5], at[0], "back at the top");
    }

    #[test]
    fn dragging_moves_the_page() {
        let at = scroll(&[(400.0, 450.0, false), (400.0, 450.0, true), (400.0, 300.0, true), (400.0, 450.0, true)]);
        assert_ne!(at[1], at[2]);
        assert_eq!(at[1], at[3], "follows the hand");
    }

    #[test]
    fn the_game_can_have_its_own_theme() {
        let (mut app, mut panel) = start();
        let themes = quiet_loader::themes::built_in();
        let mut face = |app: &mut App| {
            for _ in 0..2 {
                panel.frame(app);
            }
            let [_, r, g, b] = panel.canvas.pixels[1140 * 795 + 700].to_be_bytes();
            [r, g, b]
        };
        assert_eq!(face(&mut app), themes[0].window);
        app.settings.theme = themes[1].clone();
        assert_eq!(face(&mut app), themes[1].window, "at once");
        app.settings.game_theme = Some(themes[4].clone());
        assert_eq!(face(&mut app), themes[4].window);
    }

    #[test]
    fn keyboard_types_without_losing_the_field() {
        let (_, mut panel) = start();
        panel.typing = true;
        let at = |key| {
            let mut found = None;
            for y in 0..keyboard::HEIGHT as i32 {
                for x in 0..WIDTH as i32 {
                    let p = pos2(x as f32, HEIGHT + y as f32);
                    if keyboard::key_at(HEIGHT, WIDTH, p) == Some(key) {
                        found = Some(p);
                    }
                }
            }
            found.unwrap()
        };
        let mut press = |key| {
            let place = at(key);
            let place = Some((place.x * SCALE, place.y * SCALE));
            let up = Pointer { at: place, down: false, scroll: 0.0 };
            panel.events(vec![up, Pointer { down: true, ..up }])
        };
        assert_eq!(press('Q'), [Event::Text("Q".into())]);
        assert_eq!(press('_'), [Event::Text(" ".into())]);
        assert!(matches!(press('<')[..], [Event::Key { key: egui::Key::Backspace, pressed: true, .. }, _]));
    }
}
