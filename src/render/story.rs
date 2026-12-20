//! Story text on screen (render-only): speech bubbles with the speaker's name over whoever talks on the map, the
//! caption bar for voices not on the map and stage directions, letters or notes drawn on paper, the Next / Skip /
//! Close buttons, and the name marker at the screen edge when a scene is about to start out of view.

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

/// A speech bubble whose tail points down at (x, y), with the speaker's name on a tab above it.
pub(crate) fn draw_bubble(name: &str, text: &str, x: f32, y: f32, ui: f32) {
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
    let ns = 15.0 * ui;
    let nw = measure_text(name, None, ns as u16, 1.0).width + 10.0 * ui;
    draw_rectangle(bx, by - ns - 4.0 * ui, nw, ns + 4.0 * ui, NAME_BG);
    draw_text(name, bx + 5.0 * ui, by - 4.0 * ui, ns, Color::new(1.0, 0.95, 0.8, 1.0));
}

const NAME_BG: Color = Color::new(0.42, 0.25, 0.16, 0.95);

/// Height of the story buttons' row at the bottom of the screen.
fn btn_h(ui: f32) -> f32 { 34.0 * ui }

/// The buttons for the line on screen, bottom right: Next and Skip for talk, Close for a letter or note.
/// Returns each button's rect and what it does (0 next, 1 skip).
pub(crate) fn story_buttons(card: bool, ui: f32) -> Vec<(Rect, u8)> {
    let (w, h, gap) = (92.0 * ui, btn_h(ui), 8.0 * ui);
    // above the footer line at the very bottom
    let y = screen_height() - h - 26.0 * ui;
    let right = screen_width() - 8.0 * ui;
    if card { vec![(Rect::new(right - w, y, w, h), 0)] }
    else { vec![(Rect::new(right - w, y, w, h), 0), (Rect::new(right - 2.0 * w - gap, y, w, h), 1)] }
}

pub(crate) fn draw_story_buttons(btns: &[(Rect, u8)], card: bool, ui: f32) {
    let size = 18.0 * ui;
    for &(r, what) in btns {
        let label = match (what, card) { (0, true) => "Close", (0, false) => "Next >", _ => "Skip" };
        draw_rectangle(r.x, r.y, r.w, r.h, if what == 0 { NAME_BG } else { Color::new(0.08, 0.07, 0.1, 0.78) });
        draw_rectangle_lines(r.x, r.y, r.w, r.h, 2.0 * ui, Color::new(1.0, 0.95, 0.8, 0.8));
        let tw = measure_text(label, None, size as u16, 1.0).width;
        draw_text(label, r.x + (r.w - tw) / 2.0, r.y + r.h / 2.0 + size * 0.3, size, Color::new(1.0, 0.95, 0.8, 1.0));
    }
}

/// A scene is about to start out of view: the speaker's name on a tag at the screen edge, with an arrow toward
/// (tx, ty), the spot on screen where it happens. `top` is where the map starts. Returns the tag's rect for taps.
pub(crate) fn draw_edge_marker(name: &str, tx: f32, ty: f32, top: f32, ui: f32, vt: f32) -> Rect {
    let size = 18.0 * ui;
    let label = format!("{name} >");
    let w = measure_text(&label, None, size as u16, 1.0).width + 16.0 * ui;
    let h = size + 12.0 * ui;
    let m = 10.0 * ui;
    let (cx, cy) = (screen_width() / 2.0, (top + screen_height()) / 2.0);
    // walk from the screen's middle toward the spot until the tag would leave the view
    let (dx, dy) = (tx - cx, ty - cy);
    let sx = if dx.abs() > 1e-3 { ((screen_width() / 2.0 - w / 2.0 - m) / dx.abs()).max(0.0) } else { f32::MAX };
    let sy = if dy.abs() > 1e-3 { (((screen_height() - top) / 2.0 - h / 2.0 - m - btn_h(ui) - 18.0 * ui) / dy.abs()).max(0.0) } else { f32::MAX };
    let k = sx.min(sy).min(1.0);
    let (px, py) = (cx + dx * k, cy + dy * k);
    let r = Rect::new(px - w / 2.0, py - h / 2.0, w, h);
    let pulse = 0.85 + 0.15 * (vt * 4.0).sin();
    draw_rectangle(r.x, r.y, r.w, r.h, Color::new(NAME_BG.r, NAME_BG.g, NAME_BG.b, pulse));
    draw_rectangle_lines(r.x, r.y, r.w, r.h, 2.0 * ui, Color::new(1.0, 0.95, 0.8, 0.9));
    // the arrow sits on the tag's side that faces the spot
    let len = (dx * dx + dy * dy).sqrt().max(1.0);
    let (ux, uy) = (dx / len, dy / len);
    let edge = (w / 2.0 / ux.abs().max(1e-3)).min(h / 2.0 / uy.abs().max(1e-3));
    let tip = vec2(px + ux * (edge + 10.0 * ui), py + uy * (edge + 10.0 * ui));
    let base = vec2(px + ux * edge, py + uy * edge);
    let side = vec2(-uy, ux) * 6.0 * ui;
    draw_triangle(tip, base + side, base - side, Color::new(1.0, 0.95, 0.8, 0.95));
    draw_text(&label, r.x + 8.0 * ui, r.y + 6.0 * ui + size * 0.8, size, Color::new(1.0, 0.95, 0.8, 1.0));
    r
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
    let (bx, by) = ((screen_width() - w) / 2.0, screen_height() - h - 34.0 * ui - btn_h(ui));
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

/// The wind button, left of the arrow tab (the camera button is on its right): how many gusts are left today;
/// lit while a gust is armed (the next tap on the map sends it there).
pub(crate) fn gust_button(tab: Rect) -> Rect { Rect::new(tab.x - 8.0 - 96.0, tab.y, 96.0, tab.h) }

pub(crate) fn draw_gust_button(r: Rect, left: u32, armed: bool) {
    let bg = if armed { Color::from_rgba(150, 200, 220, 235) } else if left == 0 { Color::from_rgba(40, 30, 35, 150) } else { Color::from_rgba(40, 30, 35, 220) };
    draw_rectangle(r.x, r.y, r.w, r.h, bg);
    draw_rectangle_lines(r.x, r.y, r.w, r.h, 1.0, Color::from_rgba(150, 120, 110, 255));
    let label = if armed { "Tap map".to_string() } else { format!("Wind {left}") };
    let tw = measure_text(&label, None, 18, 1.0).width;
    let fg = if armed { BLACK } else if left == 0 { Color::from_rgba(200, 190, 185, 255) } else { WHITE };
    draw_text(&label, r.x + (r.w - tw) / 2.0, r.y + r.h / 2.0 + 6.0, 18.0, fg);
}

/// A gust where the viewer tapped: three pale curls that spin out and fade over two seconds, with a short note
/// on what came of it ("" when Wren went to look: walking there says it).
pub(crate) fn draw_gust_swirl(x: f32, y: f32, age: f32, note: &str, ui: f32) {
    if age >= 2.0 { return; }
    let fade = (1.0 - age / 2.0).clamp(0.0, 1.0);
    for k in 0..3 {
        let turn = k as f32 * std::f32::consts::TAU / 3.0 + age * 3.0;
        // each curl is a short spiral of dots that drifts outward
        for i in 0..7 {
            let t = i as f32 / 6.0;
            let r = (12.0 + 30.0 * age + 18.0 * t) * ui;
            let a = turn + t * 1.8;
            let s = (5.0 - t * 2.5) * ui;
            let (px, py) = (x + a.cos() * r - s / 2.0, y + a.sin() * r * 0.6 - s / 2.0);
            // a faint shadow keeps the pale curls readable on snow and bright grass
            draw_rectangle(px + ui, py + ui, s, s, Color::new(0.1, 0.15, 0.25, 0.35 * fade));
            draw_rectangle(px, py, s, s, Color::new(0.95, 0.98, 1.0, fade * (1.0 - t * 0.4)));
        }
    }
    if !note.is_empty() {
        let size = 18.0 * ui;
        let tw = measure_text(note, None, size as u16, 1.0).width;
        draw_rectangle(x - tw / 2.0 - 4.0 * ui, y + 30.0 * ui, tw + 8.0 * ui, size + 6.0 * ui, Color::new(0.08, 0.07, 0.1, 0.7 * fade));
        draw_text(note, x - tw / 2.0, y + 30.0 * ui + size * 0.95, size, Color::new(1.0, 0.95, 0.8, fade));
    }
}
