//! Story and speech on screen (render-only), in HUD pixels: cream bubbles and dark name tags over people on the
//! map, the dialogue box above the bar for a scene's lines, letters and notes drawn on paper, and the name marker at
//! the screen edge when a scene is about to start out of view.

use crate::hud::Layout;
use crate::ui::*;
use crate::*;

/// A cream speech bubble whose tail points down at (x, y).
pub(crate) fn draw_bubble(l: &Layout, text: &str, x: f32, y: f32) {
    let lines = wrap(text, BODY, 230.0);
    let w = lines.iter().map(|t| text_w(t, BODY)).fold(0.0, f32::max).ceil() + 18.0;
    let h = lines.len() as f32 * 19.0 + 9.0;
    let (bx, by) = ((x - w / 2.0).clamp(4.0, (l.w - w - 4.0).max(4.0)).round(), (y - h - 8.0).round());
    let edge = Color::new(0.35, 0.27, 0.2, 0.9);
    let tip = x.clamp(bx + 12.0, bx + w - 12.0).round();
    panel(Rect::new(bx, by, w, h), PAPER, edge);
    // the tail, in pixel steps
    for (i, half) in [5.0, 3.0, 1.0].into_iter().enumerate() {
        let ty = by + h - 2.0 + i as f32 * 2.0;
        draw_rectangle(tip - half - 2.0, ty, 2.0 * half + 4.0, 2.0, edge);
        draw_rectangle(tip - half, ty, 2.0 * half, 2.0, PAPER);
    }
    for (i, t) in lines.iter().enumerate() { draw_text(t, bx + 9.0, by + 18.0 + i as f32 * 19.0, BODY, INK); }
}

/// A small dark tag with someone's name, centred under (x, y).
/// In a crowd a tag that would lie over somebody's head or one of those already `drawn` is left out.
pub(crate) fn draw_name_tag(name: &str, x: f32, y: f32, heads: &[Rect], drawn: &mut Vec<Rect>) {
    let w = text_w(name, 13.0).ceil() + 12.0;
    let r = Rect::new((x - w / 2.0).round(), y.round(), w, 17.0);
    if drawn.iter().chain(heads).any(|d| d.overlaps(&r)) { return; }
    drawn.push(r);
    panel(r, Color { a: 0.7, ..PANEL }, Color::new(0.09, 0.08, 0.12, 0.7));
    centred(name, r, 13.0, CREAM);
}

/// The dialogue box: who speaks, their words, Skip and Next. Placed for one line of a scene.
pub(crate) struct Dialogue { pub rect: Rect, face: Option<Rect>, lines: Vec<String>, text: Vec2, pub next: Rect, pub skip: Rect }

impl Dialogue {
    /// A stage direction has no name or face, a voice never seen on the map no face.
    pub fn new(l: &Layout, who: story::Who, text: &str) -> Dialogue {
        let (named, seen) = (who.name().is_some(), pages::face(Person::Named(who)).is_some());
        let w = (l.w - 16.0).min(620.0);
        let (bw, pad) = (72.0, 12.0);
        let face_w = if seen { 56.0 } else { 0.0 };
        // on a narrow screen the buttons get a row of their own, else they stand to the right of the words
        let beside = if l.narrow { 0.0 } else { 2.0 * bw + 8.0 + pad };
        let lines = wrap(text, 18.0, w - 2.0 * pad - face_w - beside);
        let head = if named { 24.0 } else { 0.0 };
        let words = (head + lines.len() as f32 * 21.0).max(if seen { 48.0 } else { 0.0 });
        let h = if l.narrow { words + TOUCH + 8.0 } else { words.max(TOUCH) } + 2.0 * pad;
        let rect = Rect::new(((l.w - w) / 2.0).round(), l.bar.y - 8.0 - h, w, h);
        let next = Rect::new(rect.right() - pad - bw, rect.bottom() - pad - TOUCH, bw, TOUCH);
        Dialogue {
            rect, lines, next, skip: Rect { x: next.x - 8.0 - bw, ..next },
            face: seen.then(|| Rect::new(rect.x + pad, rect.y + pad, 48.0, 48.0)),
            text: vec2(rect.x + pad + face_w, rect.y + pad + head),
        }
    }

    /// `face` draws the speaker's picture into a square.
    pub fn draw(&self, name: Option<&str>, face: &dyn Fn(Rect)) {
        panel(self.rect, Color { a: 0.93, ..PANEL }, EDGE);
        if let Some(r) = self.face {
            panel(r, RAISED, EDGE);
            face(inset(r, 4.0));
        }
        if let Some(n) = name { draw_text(n, self.text.x, self.text.y - 9.0, 18.0, GOLD_TEXT); }
        let c = if name.is_some() { CREAM } else { Color::new(0.82, 0.86, 0.95, 1.0) };
        for (i, t) in self.lines.iter().enumerate() { draw_text(t, self.text.x, self.text.y + 15.0 + i as f32 * 21.0, 18.0, c); }
        button(self.skip, "Skip", false);
        button(self.next, "Next", true);
    }

    #[cfg(test)]
    pub fn fits(&self) -> bool {
        self.lines.iter().enumerate().all(|(i, t)| {
            let (right, bottom) = (self.text.x + text_w(t, 18.0), self.text.y + (i + 1) as f32 * 21.0);
            right <= self.rect.right() - 8.0 && bottom <= self.rect.bottom() && (bottom <= self.skip.y || right <= self.skip.x)
        })
    }
}

/// A letter or note on paper, above the bar, always whole: long letters on low screens get smaller writing.
pub(crate) struct Letter { pub rect: Rect, pub size: f32, lines: Vec<String>, pub close: Rect }

impl Letter {
    pub fn new(l: &Layout, text: &str) -> Letter {
        let w = (l.w - 24.0).min(if l.narrow { 480.0 } else { 640.0 });
        let room = l.bar.y - 16.0;
        let foot = TOUCH + 14.0;
        let mut size = 20.0;
        loop {
            let lines = wrap(text, size, w - 40.0);
            let h = lines.len() as f32 * size * 1.15 + 24.0 + foot;
            if h <= room || size <= 11.0 {
                let rect = Rect::new(((l.w - w) / 2.0).round(), (8.0 + (room - h) / 2.0).round().max(8.0), w, h);
                return Letter { rect, size, lines, close: Rect::new(rect.right() - 16.0 - 96.0, rect.bottom() - 14.0 - TOUCH, 96.0, TOUCH) };
            }
            size -= 1.0;
        }
    }

    pub fn draw(&self, l: &Layout) {
        let r = self.rect;
        draw_rectangle(0.0, 0.0, l.w, l.h, Color::new(0.0, 0.0, 0.0, 0.35));
        panel(r, Color::new(0.97, 0.92, 0.79, 1.0), Color::new(0.45, 0.33, 0.22, 1.0));
        let b = inset(r, 6.0);
        draw_rectangle_lines(b.x, b.y, b.w, b.h, 2.0, Color::new(0.6, 0.48, 0.32, 0.5));
        for (i, t) in self.lines.iter().enumerate() {
            draw_text(t, r.x + 20.0, r.y + 16.0 + (i as f32 + 0.8) * self.size * 1.15, self.size, Color::new(0.18, 0.2, 0.42, 1.0));
        }
        button(self.close, "Close", true);
    }
}

/// A scene is about to start out of view: the speaker's name on a tag inside `area`'s edge, with an arrow toward
/// (tx, ty), the spot where it happens. Returns the tag's rect for taps.
pub(crate) fn draw_edge_marker(name: &str, tx: f32, ty: f32, area: Rect, vt: f32) -> Rect {
    let (w, h, m) = (text_w(name, 18.0) + 24.0, TOUCH, 16.0);
    let c = area.center();
    // walk from the middle toward the spot until the tag would leave the area
    let (dx, dy) = (tx - c.x, ty - c.y);
    let reach = |half: f32, d: f32| if d.abs() > 1e-3 { (half / d.abs()).max(0.0) } else { f32::MAX };
    let k = reach((area.w - w) / 2.0 - m, dx).min(reach((area.h - h) / 2.0 - m, dy)).min(1.0);
    let (px, py) = (c.x + dx * k, c.y + dy * k);
    let r = Rect::new(px - w / 2.0, py - h / 2.0, w, h);
    panel(r, Color { a: 0.85 + 0.1 * (vt * 4.0).sin(), ..PANEL }, GOLD_TEXT);
    centred(name, r, 18.0, GOLD_TEXT);
    // the arrow sits on the tag's side that faces the spot
    let u = vec2(dx, dy) / dx.hypot(dy).max(1.0);
    let edge = (w / 2.0 / u.x.abs().max(1e-3)).min(h / 2.0 / u.y.abs().max(1e-3)) + 2.0;
    let (base, side) = (vec2(px, py) + u * edge, vec2(-u.y, u.x) * 7.0);
    draw_triangle(base + u * 11.0, base + side, base - side, GOLD_TEXT);
    r
}

/// A gust where the viewer tapped: three pale curls that spin out and fade over two seconds, with a short note
/// on what came of it ("" when Wren went to look: walking there says it).
pub(crate) fn draw_gust_swirl(x: f32, y: f32, age: f32, note: &str) {
    if age >= 2.0 { return; }
    let fade = (1.0 - age / 2.0).clamp(0.0, 1.0);
    for k in 0..3 {
        let turn = k as f32 * std::f32::consts::TAU / 3.0 + age * 3.0;
        // each curl is a short spiral of dots that drifts outward
        for i in 0..7 {
            let t = i as f32 / 6.0;
            let r = 12.0 + 30.0 * age + 18.0 * t;
            let a = turn + t * 1.8;
            let s = 5.0 - t * 2.5;
            let (px, py) = (x + a.cos() * r - s / 2.0, y + a.sin() * r * 0.6 - s / 2.0);
            // a faint shadow keeps the pale curls readable on snow and bright grass
            draw_rectangle(px + 1.0, py + 1.0, s, s, Color::new(0.1, 0.15, 0.25, 0.35 * fade));
            draw_rectangle(px, py, s, s, Color::new(0.95, 0.98, 1.0, fade * (1.0 - t * 0.4)));
        }
    }
    if !note.is_empty() {
        let size = 18.0;
        let tw = measure_text(note, None, size as u16, 1.0).width;
        panel(Rect::new(x - tw / 2.0 - 8.0, y + 28.0, tw + 16.0, size + 10.0), Color { a: 0.8 * fade, ..PANEL }, Color { a: 0.8 * fade, ..EDGE });
        draw_text(note, x - tw / 2.0, y + 30.0 + size * 0.95, size, Color::new(1.0, 0.95, 0.8, fade));
    }
}
