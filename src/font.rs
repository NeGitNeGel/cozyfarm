//! The HUD's pixel font (glyphs in sprites.rs). `draw_text` and `measure_text` here replace
//! macroquad's: they have the Turkish letters, and one small texture never grows
//! (WebGL lost a growing font atlas).

use crate::sprites::{FONT, FONT_BASE, FONT_H, FONT_W};
use macroquad::prelude::*;

thread_local! {
    // per glyph: atlas slot, first lit column, advance in font pixels (proportional; digits keep full width)
    static GLYPHS: (Texture2D, std::collections::HashMap<char, (usize, usize, usize)>) = {
        let (cw, ch) = (FONT_W + 2, FONT_H + 2); // a clear border keeps neighbours out of the filtered edge
        let (w, h) = (cw * 16, ch * FONT.len().div_ceil(16));
        let mut px = vec![0u8; w * h * 4];
        let mut index = std::collections::HashMap::new();
        for (i, (c, g)) in FONT.iter().enumerate() {
            let cols: Vec<usize> = (0..FONT_W).filter(|&x| g.split('/').any(|r| r.as_bytes()[x] == b'#')).collect();
            let (first, last) = match (cols.first(), cols.last()) { (Some(&a), Some(&b)) if !c.is_ascii_digit() => (a, b), _ => (0, FONT_W - 1) };
            let adv = if *c == ' ' { 3 } else { last - first + 2 };
            index.insert(*c, (i, first, adv));
            for (r, row) in g.split('/').enumerate() {
                for (col, _) in row.bytes().enumerate().filter(|(_, b)| *b == b'#') {
                    let (x, y) = ((i % 16) * cw + 1 + col, (i / 16) * ch + 1 + r);
                    px[(y * w + x) * 4..][..4].copy_from_slice(&[255; 4]);
                }
            }
        }
        let tex = Texture2D::from_rgba8(w as u16, h as u16, &px);
        tex.set_filter(FilterMode::Linear);
        (tex, index)
    };
}

/// Pixels per font pixel for a given text size; lines come out about as wide as with the old font.
pub fn font_px(size: f32) -> f32 { size * 0.09 }

/// Same use as macroquad's: `y` is the baseline.
pub fn draw_text(text: impl AsRef<str>, x: f32, y: f32, size: f32, color: Color) -> TextDimensions {
    let s = font_px(size);
    GLYPHS.with(|(tex, index)| {
        let (cw, ch) = ((FONT_W + 2) as f32, (FONT_H + 2) as f32);
        let mut cx = x;
        for c in text.as_ref().chars() {
            let Some(&(i, first, adv)) = index.get(&c).or_else(|| index.get(&'?')) else { continue };
            if c != ' ' {
                let w = (FONT_W - first) as f32;
                let src = Rect::new((i % 16) as f32 * cw + 1.0 + first as f32, (i / 16) as f32 * ch + 1.0, w, FONT_H as f32);
                draw_texture_ex(tex, cx, y - FONT_BASE as f32 * s, color, DrawTextureParams {
                    dest_size: Some(vec2(w * s, FONT_H as f32 * s)), source: Some(src), ..Default::default() });
            }
            cx += adv as f32 * s;
        }
    });
    measure_text(text, None, size as u16, 1.0)
}

pub fn measure_text(text: impl AsRef<str>, _font: Option<&Font>, size: u16, scale: f32) -> TextDimensions {
    let s = font_px(size as f32 * scale);
    let n: usize = GLYPHS.with(|(_, index)| text.as_ref().chars().filter_map(|c| index.get(&c).or_else(|| index.get(&'?'))).map(|g| g.2).sum());
    let cap = (FONT_BASE - 2) as f32 * s;
    TextDimensions { width: n.saturating_sub(1) as f32 * s, height: cap, offset_y: cap }
}
