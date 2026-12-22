//! The look of everything drawn over the map: colours, rounded pixel panels, small gold section labels, buttons,
//! bars, and pages of rows that wrap, split into columns and scroll. All sizes are HUD pixels (see `hud::scale`).

use crate::font::{draw_text, measure_text};
use macroquad::prelude::*;

pub const PANEL: Color = Color::new(0.09, 0.08, 0.12, 0.86);
pub const EDGE: Color = Color::new(0.47, 0.38, 0.28, 0.85);
pub const RAISED: Color = Color::new(0.24, 0.2, 0.24, 0.95);
pub const INK: Color = Color::new(0.16, 0.11, 0.09, 1.0);
pub const CREAM: Color = Color::new(1.0, 0.95, 0.82, 1.0);
pub const PAPER: Color = Color::new(1.0, 0.97, 0.88, 0.97);
pub const GOLD_TEXT: Color = Color::new(0.95, 0.77, 0.38, 1.0);
pub const MUTED: Color = Color::new(0.75, 0.71, 0.68, 1.0);
pub const GOOD: Color = Color::new(0.6, 0.86, 0.45, 1.0);
pub const FOOD: Color = Color::new(0.95, 0.62, 0.24, 1.0);
pub const ENERGY: Color = Color::new(0.45, 0.72, 0.95, 1.0);
pub const HEALTH: Color = Color::new(0.88, 0.32, 0.34, 1.0);

/// Text sizes: section labels, body text, headings.
pub const LABEL: f32 = 13.0;
pub const BODY: f32 = 17.0;
pub const HEAD: f32 = 22.0;
/// The least height of anything meant for a thumb.
pub const TOUCH: f32 = 44.0;

pub fn text_w(text: &str, size: f32) -> f32 { measure_text(text, None, size as u16, 1.0).width }

pub fn inset(r: Rect, d: f32) -> Rect { Rect::new(r.x + d, r.y + d, r.w - 2.0 * d, r.h - 2.0 * d) }

/// Splits text into lines no wider than `max_w` at this size; `\n` starts a new line.
pub fn wrap(text: &str, size: f32, max_w: f32) -> Vec<String> {
    let mut out = Vec::new();
    for para in text.split('\n') {
        let mut line = String::new();
        for word in para.split(' ') {
            let test = if line.is_empty() { word.to_string() } else { format!("{line} {word}") };
            if !line.is_empty() && text_w(&test, size) > max_w { out.push(std::mem::take(&mut line)); line = word.into(); } else { line = test; }
        }
        out.push(line);
    }
    out
}

/// A panel with stepped pixel corners and a thin edge. No part is painted twice, so it stays evenly see-through.
pub fn panel(r: Rect, bg: Color, edge: Color) {
    let s = 2.0;
    draw_rectangle(r.x + 2.0 * s, r.y + s, r.w - 4.0 * s, s, bg);
    draw_rectangle(r.x + s, r.y + 2.0 * s, r.w - 2.0 * s, r.h - 4.0 * s, bg);
    draw_rectangle(r.x + 2.0 * s, r.bottom() - 2.0 * s, r.w - 4.0 * s, s, bg);
    for y in [r.y, r.bottom() - s] { draw_rectangle(r.x + 2.0 * s, y, r.w - 4.0 * s, s, edge); }
    for x in [r.x, r.right() - s] { draw_rectangle(x, r.y + 2.0 * s, s, r.h - 4.0 * s, edge); }
    for (x, y) in [(r.x + s, r.y + s), (r.right() - 2.0 * s, r.y + s), (r.x + s, r.bottom() - 2.0 * s), (r.right() - 2.0 * s, r.bottom() - 2.0 * s)] {
        draw_rectangle(x, y, s, s, edge);
    }
}

/// Text in the middle of a rect.
pub fn centred(text: &str, r: Rect, size: f32, c: Color) {
    draw_text(text, (r.x + (r.w - text_w(text, size)) / 2.0).round(), (r.y + r.h / 2.0 + size * 0.32).round(), size, c);
}

/// A button: gold when `lit`.
pub fn button(r: Rect, text: &str, lit: bool) {
    panel(r, if lit { GOLD_TEXT } else { RAISED }, EDGE);
    centred(text, r, BODY, if lit { INK } else { CREAM });
}

/// A close button: a cross in the corner of a panel.
pub fn close_button(r: Rect) {
    let c = r.center();
    for (a, b) in [(-6.0, 6.0), (6.0, -6.0)] { draw_line(c.x - 6.0, c.y + a, c.x + 6.0, c.y + b, 3.0, CREAM); }
}

/// The space between the letters of a section label.
const TRACKING: f32 = 2.0;

/// A section label: small gold capitals, spaced out.
pub fn label(text: &str, x: f32, y: f32) {
    let (mut cx, mut buf) = (x, [0u8; 4]);
    for c in text.chars() {
        let s: &str = c.to_ascii_uppercase().encode_utf8(&mut buf);
        draw_text(s, cx, y, LABEL, GOLD_TEXT);
        // the pixel font's own gap between letters comes on top of a lone letter's width
        cx += text_w(s, LABEL) + if c == ' ' { 4.0 } else { TRACKING };
    }
}

/// A level from 0 to 100 as a bar; `warn` makes it pulse when it runs low, so a worrying need is seen at a glance.
pub fn meter(r: Rect, v: f32, col: Color, warn: bool) {
    draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.0, 0.0, 0.0, 0.55));
    draw_rectangle(r.x, r.y, r.w * (v / 100.0).clamp(0.0, 1.0), r.h, col);
    if warn && v < 25.0 {
        let pulse = (get_time() as f32 * 6.0).sin() * 0.5 + 0.5;
        draw_rectangle_lines(r.x - 1.0, r.y - 1.0, r.w + 2.0, r.h + 2.0, 2.0, Color::new(1.0, 0.3 + 0.7 * pulse, 0.3 + 0.7 * pulse, 1.0));
    }
}

/// One entry of a page before it is laid out.
pub enum Row {
    Text(String, Color),
    /// name, level 0..100, colour, what to write after it, pulse when low
    Meter(&'static str, f32, Color, String, bool),
    /// HUD icon, count, name
    Store(usize, String, &'static str),
}

/// A titled group of rows; a section stays together in one column.
pub struct Section { pub title: &'static str, pub rows: Vec<Row> }

pub fn section(title: &'static str, rows: Vec<Row>) -> Section { Section { title, rows } }
pub fn text(s: impl Into<String>) -> Row { Row::Text(s.into(), CREAM) }

/// A laid-out piece of a page.
enum Piece { Title(&'static str), Line(String, Color), Row(Row) }

/// Rows placed in columns: piece, x, y, width, height, all from the page's top left.
#[derive(Default)]
pub struct Page { pieces: Vec<(Piece, Rect)>, pub height: f32 }

const LINE_H: f32 = 20.0;
const COL_GAP: f32 = 20.0;

impl Page {
    /// Lays sections out in `cols` columns over `width`; each goes to the shortest column so far.
    pub fn new(sections: Vec<Section>, width: f32, cols: usize) -> Page {
        let w = (width - COL_GAP * (cols - 1) as f32) / cols as f32;
        let mut ends = vec![0.0f32; cols];
        let mut pieces = Vec::new();
        for s in sections.into_iter().filter(|s| !s.rows.is_empty()) {
            let mut c = 0;
            for i in 1..cols { if ends[i] < ends[c] { c = i; } }
            let (x, mut y) = (c as f32 * (w + COL_GAP), ends[c]);
            let mut put = |p: Piece, x: f32, w: f32, h: f32, y: &mut f32| { pieces.push((p, Rect::new(x, *y, w, h))); *y += h; };
            if !s.title.is_empty() { put(Piece::Title(s.title), x, w, LINE_H, &mut y); }
            let mut left = false; // stores sit two to a line: is the left one taken?
            for r in s.rows {
                if let Row::Store(..) = r {
                    if left { y -= LINE_H + 4.0; }
                    put(Piece::Row(r), if left { x + w * 0.55 } else { x }, w * if left { 0.45 } else { 0.55 }, LINE_H + 4.0, &mut y);
                    left = !left;
                    continue;
                }
                left = false;
                match r {
                    Row::Text(t, c) => for l in wrap(&t, BODY, w) { put(Piece::Line(l, c), x, w, LINE_H, &mut y); },
                    r => put(Piece::Row(r), x, w, LINE_H, &mut y),
                }
            }
            ends[c] = y + 10.0;
        }
        let height = ends.into_iter().fold(0.0, f32::max) - 10.0;
        Page { pieces, height }
    }

    /// How far the page can scroll in a view this high.
    pub fn max_scroll(&self, view_h: f32) -> f32 { (self.height - view_h).max(0.0) }

    /// The widest any single line runs past its column (0 when all fit).
    #[cfg(test)]
    pub fn overflow(&self) -> f32 {
        self.pieces.iter().map(|(p, r)| match p {
            Piece::Title(t) => t.chars().map(|c| text_w(&c.to_string(), LABEL) + 4.0).sum::<f32>() - r.w,
            Piece::Line(l, _) => text_w(l, BODY) - r.w,
            Piece::Row(Row::Meter(n, _, _, note, _)) => (text_w(n, BODY) - METER_NAME + 4.0).max(text_w(note, BODY) - METER_NOTE + 4.0),
            Piece::Row(Row::Store(_, n, name)) => 24.0 + text_w(&format!("{n} {name}"), BODY) - r.w,
            Piece::Row(_) => 0.0,
        }).fold(0.0, f32::max)
    }

    /// Draws the part of the page seen through `view`, whole lines only, with a thin bar when there is more.
    pub fn draw(&self, view: Rect, scroll: f32, icon: &dyn Fn(usize, f32, f32, f32)) {
        for (p, r) in &self.pieces {
            let (x, y) = (view.x + r.x, view.y + r.y - scroll);
            if y < view.y - 1.0 || y + r.h > view.bottom() + 1.0 { continue; }
            match p {
                Piece::Title(t) => label(t, x, y + 13.0),
                Piece::Line(l, c) => { draw_text(l, x, y + 14.0, BODY, *c); }
                Piece::Row(Row::Meter(n, v, c, note, warn)) => {
                    draw_text(n, x, y + 14.0, BODY, CREAM);
                    meter(Rect::new(x + METER_NAME, y + 4.0, r.w - METER_NAME - METER_NOTE, 10.0), *v, *c, *warn);
                    draw_text(note, x + r.w - METER_NOTE + 8.0, y + 14.0, BODY, MUTED);
                }
                Piece::Row(Row::Store(i, n, name)) => {
                    icon(*i, x, y, 18.0);
                    let w = draw_text(n, x + 24.0, y + 14.0, BODY, CREAM).width;
                    draw_text(name, x + 24.0 + w + 6.0, y + 14.0, BODY, MUTED);
                }
                Piece::Row(_) => {}
            }
        }
        let more = self.max_scroll(view.h);
        if more > 0.0 {
            let h = (view.h * view.h / self.height).max(24.0);
            draw_rectangle(view.right() + 4.0, view.y + (view.h - h) * (scroll / more).clamp(0.0, 1.0), 3.0, h, GOLD_TEXT);
        }
    }
}

/// Room for a meter's name on its left and its note on its right.
const METER_NAME: f32 = 124.0;
const METER_NOTE: f32 = 58.0;
