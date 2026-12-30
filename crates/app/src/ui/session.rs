//! What happened since the game started, on the Dashboard.
use super::theme::*;
use super::widgets::{caption, card, stats};
use crate::app::{App, Sample, HISTORY};
use egui::{pos2, vec2, Align2, FontId, Sense, Shape, Stroke, Ui};
use std::time::Instant;

pub fn show(app: &mut App, ui: &mut Ui) {
    let ping = app.state.ping.map_or("-".into(), |p| format!("{p} ms"));
    let mut figures = vec![("FPS", format!("{:.0}", app.state.fps)), ("Ping", ping)];
    if let Some(s) = &app.state.session {
        figures.push(("Time played", played(s.seconds)));
        figures.push(("Tags", s.tags.to_string()));
        figures.push(("Got tagged", s.tagged.to_string()));
        figures.push(("Top speed", format!("{:.1} m/s", s.top_speed)));
    }
    stats(ui, &figures);
    ui.add_space(12.0);
    caption(ui, "Last 5 minutes");
    card(ui, |ui| {
        ui.add_space(4.0);
        graph(ui, "FPS", "", &app.history, |s| Some(s.fps));
        ui.add_space(8.0);
        graph(ui, "Ping", " ms", &app.history, |s| s.ping);
        ui.add_space(4.0);
    });
}

pub fn played(seconds: f32) -> String {
    let minutes = seconds as u32 / 60;
    if minutes < 60 { format!("{minutes} min") } else { format!("{} h {} min", minutes / 60, minutes % 60) }
}

/// The top of the scale: the next round number, so it does not move all the time.
fn top(highest: f32) -> f32 {
    [30.0, 60.0, 100.0, 150.0, 200.0, 300.0, 500.0, 1000.0].into_iter().find(|t| highest <= *t).unwrap_or(highest)
}

/// One line over time, with the numbers that matter in words above it. Point at it for the others.
fn graph<'a>(ui: &mut Ui, name: &str, unit: &str, samples: impl IntoIterator<Item = &'a Sample>, value: impl Fn(&Sample) -> Option<f32>) {
    const HEIGHT: f32 = 48.0;
    let small = FontId::proportional(11.0);
    let (space, response) = ui.allocate_exact_size(vec2(ui.available_width(), HEIGHT + 18.0), Sense::hover());
    let (p, now) = (ui.painter().with_clip_rect(space), Instant::now());
    let plot = egui::Rect::from_min_max(pos2(space.left() + 30.0, space.top() + 18.0), space.max);
    let seen: Vec<(f32, Option<f32>)> = samples.into_iter().map(|s| (now.duration_since(s.at).as_secs_f32(), value(s))).collect();
    let known = || seen.iter().filter_map(|(_, v)| *v);
    let (low, high) = known().fold((f32::MAX, 0.0), |(l, h): (f32, f32), v| (l.min(v), h.max(v)));
    p.text(space.left_top(), Align2::LEFT_TOP, name, FontId::proportional(12.0), look().text);
    let top = top(high);
    for (y, label) in [(plot.top(), format!("{top:.0}")), (plot.bottom() - 1.0, "0".into())] {
        p.hline(plot.x_range(), y, Stroke::new(1.0, look().hairline));
        p.text(pos2(plot.left() - 5.0, y), if y == plot.top() { Align2::RIGHT_CENTER } else { Align2::RIGHT_BOTTOM }, label, small.clone(), look().text_dim);
    }
    let words = |text: String| p.text(space.right_top(), Align2::RIGHT_TOP, text, small.clone(), look().text_dim);
    if known().next().is_none() {
        words("Nothing yet".into());
        return;
    }
    let place = |ago: f32, v: f32| {
        pos2(plot.right() - ago / HISTORY.as_secs_f32() * plot.width(), egui::lerp((plot.bottom() - 1.0)..=(plot.top() + 1.0), v / top))
    };
    // A gap, such as outside of a room, stays a gap.
    for part in seen.split(|(_, v)| v.is_none()) {
        let line: Vec<_> = part.iter().filter_map(|(ago, v)| Some(place(*ago, (*v)?))).collect();
        if line.len() > 1 {
            p.add(Shape::line(line, Stroke::new(2.0, look().voice)));
        }
    }
    let pointed = response.hover_pos().and_then(|at| {
        let distance = |ago: f32| (place(ago, 0.0).x - at.x).abs();
        let near = seen.iter().filter_map(|(ago, v)| Some((*ago, (*v)?))).min_by(|a, b| distance(a.0).total_cmp(&distance(b.0)));
        near.filter(|(ago, _)| distance(*ago) < 12.0)
    });
    if let Some((ago, v)) = pointed {
        let at = place(ago, v);
        p.vline(at.x, plot.y_range(), Stroke::new(1.0, look().text_dim));
        p.circle(at, 4.0, look().voice, Stroke::new(2.0, look().face));
        words(format!("{v:.0}{unit}, {}:{:02} ago", ago as u32 / 60, ago as u32 % 60));
    } else {
        words(format!("lowest {low:.0}{unit}, highest {high:.0}{unit}"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_and_scale() {
        assert_eq!([played(59.0), played(61.0), played(3725.0)], ["0 min", "1 min", "1 h 2 min"]);
        assert_eq!([top(0.0), top(60.0), top(61.0), top(2000.0)], [30.0, 60.0, 100.0, 2000.0]);
    }
}
