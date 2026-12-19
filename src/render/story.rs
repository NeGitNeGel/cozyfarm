//! Story text on screen (render-only): Wren's speech bubble, the caption bar for voices not on the map yet and
//! stage directions, and letters or notes drawn on paper.

use crate::*;

/// Splits text into lines no wider than `max_w` at this size; `\n` starts a new line.
pub(crate) fn wrap(text: &str, size: f32, max_w: f32) -> Vec<String> {
    let mut out = Vec::new();
    for para in text.split('\n') {
        let mut line = String::new();
        for word in para.split(' ') {
            let test = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
            if !line.is_empty() && measure_text(&test, None, size as u16, 1.0).width > max_w { out.push(std::mem::take(&mut line)); line = word.into(); } else { line = test; }
        }
        out.push(line);
    }
    out
}

/// A speech bubble whose tail points down at (x, y): Wren talking.
pub(crate) fn draw_bubble(text: &str, x: f32, y: f32, ui: f32) {
    let size = 18.0 * ui;
    let lines = wrap(text, size, 240.0 * ui);
    let w = lines.iter().map(|l| measure_text(l, None, size as u16, 1.0).width).fold(0.0, f32::max) + 12.0 * ui;
    let lh = size * 1.05;
    let h = lines.len() as f32 * lh + 8.0 * ui;
    let (bx, by) = ((x - w / 2.0).clamp(4.0, screen_width() - w - 4.0), y - h - 8.0 * ui);
    let paper = Color::new(1.0, 0.99, 0.94, 0.95);
    draw_rectangle(bx, by, w, h, paper);
    draw_rectangle_lines(bx, by, w, h, 2.0 * ui, Color::new(0.35, 0.27, 0.2, 0.9));
    draw_triangle(vec2(x - 5.0 * ui, by + h), vec2(x + 5.0 * ui, by + h), vec2(x, by + h + 7.0 * ui), paper);
    for (i, l) in lines.iter().enumerate() {
        draw_text(l, bx + 6.0 * ui, by + 4.0 * ui + (i as f32 + 0.8) * lh, size, Color::new(0.15, 0.1, 0.08, 1.0));
    }
}

/// The caption bar near the bottom: a named voice ("Ezra: ...") or a stage direction.
pub(crate) fn draw_caption(name: Option<&str>, text: &str, ui: f32) {
    let size = 18.0 * ui;
    let text = match name { Some(n) => format!("{n}: {text}"), None => text.to_string() };
    let max_w = (screen_width() * 0.8).min(720.0 * ui);
    let lines = wrap(&text, size, max_w);
    let lh = size * 1.1;
    let h = lines.len() as f32 * lh + 12.0 * ui;
    let w = lines.iter().map(|l| measure_text(l, None, size as u16, 1.0).width).fold(0.0, f32::max) + 20.0 * ui;
    let (bx, by) = ((screen_width() - w) / 2.0, screen_height() - h - 24.0 * ui);
    draw_rectangle(bx, by, w, h, Color::new(0.08, 0.07, 0.1, 0.78));
    let color = if name.is_some() { Color::new(1.0, 0.95, 0.8, 1.0) } else { Color::new(0.85, 0.88, 0.95, 1.0) };
    for (i, l) in lines.iter().enumerate() {
        draw_text(l, bx + 10.0 * ui, by + 6.0 * ui + (i as f32 + 0.8) * lh, size, color);
    }
}

/// A letter or note on paper in the middle of the screen.
pub(crate) fn draw_card(text: &str, ui: f32) {
    let size = 20.0 * ui;
    let w = (screen_width() * 0.86).min(520.0 * ui);
    let lines = wrap(text, size, w - 36.0 * ui);
    let lh = size * 1.15;
    let h = lines.len() as f32 * lh + 32.0 * ui;
    let (bx, by) = ((screen_width() - w) / 2.0, ((screen_height() - h) / 2.0).max(8.0));
    draw_rectangle(bx + 4.0 * ui, by + 5.0 * ui, w, h, Color::new(0.0, 0.0, 0.0, 0.3));
    draw_rectangle(bx, by, w, h, Color::new(0.96, 0.91, 0.78, 0.97));
    draw_rectangle_lines(bx + 5.0 * ui, by + 5.0 * ui, w - 10.0 * ui, h - 10.0 * ui, 1.5 * ui, Color::new(0.6, 0.48, 0.32, 0.7));
    for (i, l) in lines.iter().enumerate() {
        draw_text(l, bx + 18.0 * ui, by + 16.0 * ui + (i as f32 + 0.8) * lh, size, Color::new(0.18, 0.2, 0.42, 1.0));
    }
}
