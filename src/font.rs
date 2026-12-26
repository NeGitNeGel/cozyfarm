//! The HUD's pixel font (glyphs in sprites.rs). `draw_text` and `measure_text` here replace
//! macroquad's: they also have the Turkish letters (old saves), and one small texture never grows
//! (WebGL lost a growing font atlas).

use crate::sprites::{FONT, FONT_BASE, FONT_H, FONT_W};
use macroquad::prelude::*;

/// From now on `draw_text` keeps its words until `flush_signs`.
pub fn hold_signs() { SIGNS.set(Some(Vec::new())); }

/// Draws the held words on the screen, their colours changed by `light`.
pub fn flush_signs(light: impl Fn(Color) -> Color) {
    for (t, x, y, size, c) in SIGNS.take().into_iter().flatten() { draw_str(&t, x, y, size, light(c)); }
}

/// Per glyph: the character, then its atlas slot, first lit column and advance in font pixels (proportional;
/// digits keep full width).
type Glyph = (char, (usize, usize, usize));

/// Words on signs in the world: text, place, size, colour.
type Sign = (String, f32, f32, f32, Color);

thread_local! {
    /// While the world is drawn small for the light pass, letters would be mush: they wait here for `flush_signs`.
    static SIGNS: std::cell::RefCell<Option<Vec<Sign>>> = const { std::cell::RefCell::new(None) };
    /// The letters' sizes: no texture, so text can be measured (and layouts tested) without a window.
    static GLYPHS: Vec<Glyph> = FONT.iter().enumerate().map(|(i, (c, g))| {
        let cols: Vec<usize> = (0..FONT_W).filter(|&x| g.split('/').any(|r| r.as_bytes()[x] == b'#')).collect();
        let (first, last) = match (cols.first(), cols.last()) { (Some(&a), Some(&b)) if !c.is_ascii_digit() => (a, b), _ => (0, FONT_W - 1) };
        (*c, (i, first, if *c == ' ' { 3 } else { last - first + 2 }))
    }).collect();
    /// Where each ASCII character sits in `GLYPHS` (a long diary is measured in one go).
    static ASCII: [Option<u8>; 128] = GLYPHS.with(|g| std::array::from_fn(|c| g.iter().position(|e| e.0 as usize == c).map(|i| i as u8)));
    static ATLAS: Texture2D = {
        let (cw, ch) = (FONT_W + 2, FONT_H + 2); // a clear border keeps neighbours out of the filtered edge
        let (w, h) = (cw * 16, ch * FONT.len().div_ceil(16));
        let mut px = vec![0u8; w * h * 4];
        for (i, (_, g)) in FONT.iter().enumerate() {
            for (r, row) in g.split('/').enumerate() {
                for (col, _) in row.bytes().enumerate().filter(|(_, b)| *b == b'#') {
                    let (x, y) = ((i % 16) * cw + 1 + col, (i / 16) * ch + 1 + r);
                    px[(y * w + x) * 4..][..4].copy_from_slice(&[255; 4]);
                }
            }
        }
        let tex = Texture2D::from_rgba8(w as u16, h as u16, &px);
        tex.set_filter(FilterMode::Linear);
        tex
    };
}

/// A glyph by character; letters the font lacks draw as '?'.
fn glyph(index: &[Glyph], c: char) -> Option<&(usize, usize, usize)> {
    if c.is_ascii() { if let Some(i) = ASCII.with(|a| a[c as usize]) { return index.get(i as usize).map(|g| &g.1); } }
    let find = |c| index.iter().find(|g| g.0 == c).map(|g| &g.1);
    find(c).or_else(|| find('?'))
}

/// Pixels per font pixel for a given text size; lines come out about as wide as with the old font.
pub fn font_px(size: f32) -> f32 { size * 0.09 }

/// Same use as macroquad's: `y` is the baseline.
pub fn draw_text(text: impl AsRef<str>, x: f32, y: f32, size: f32, color: Color) -> TextDimensions {
    let text = text.as_ref();
    let held = SIGNS.with_borrow_mut(|s| s.as_mut().map(|s| s.push((text.into(), x, y, size, color))).is_some());
    if held { measure_str(text, size as u16 as f32) } else { draw_str(text, x, y, size, color) }
}

/// One copy of the drawing code for every kind of text argument (the generic wrappers stay tiny).
fn draw_str(text: &str, x: f32, y: f32, size: f32, color: Color) -> TextDimensions {
    let s = font_px(size);
    ATLAS.with(|tex| GLYPHS.with(|index| {
        let (cw, ch) = ((FONT_W + 2) as f32, (FONT_H + 2) as f32);
        let mut cx = x;
        for c in text.chars() {
            let Some(&(i, first, adv)) = glyph(index, c) else { continue };
            if c != ' ' {
                let w = (FONT_W - first) as f32;
                let src = Rect::new((i % 16) as f32 * cw + 1.0 + first as f32, (i / 16) as f32 * ch + 1.0, w, FONT_H as f32);
                draw_texture_ex(tex, cx, y - FONT_BASE as f32 * s, color, DrawTextureParams {
                    dest_size: Some(vec2(w * s, FONT_H as f32 * s)), source: Some(src), ..Default::default() });
            }
            cx += adv as f32 * s;
        }
    }));
    measure_str(text, size as u16 as f32)
}

pub fn measure_text(text: impl AsRef<str>, _font: Option<&Font>, size: u16, scale: f32) -> TextDimensions {
    measure_str(text.as_ref(), size as f32 * scale)
}

fn measure_str(text: &str, size: f32) -> TextDimensions {
    let s = font_px(size);
    let n: usize = GLYPHS.with(|index| text.chars().filter_map(|c| glyph(index, c)).map(|g| g.2).sum());
    let cap = (FONT_BASE - 2) as f32 * s;
    TextDimensions { width: n.saturating_sub(1) as f32 * s, height: cap, offset_y: cap }
}
