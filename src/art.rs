//! Textures built at startup from the char-grid sprites: one sprite atlas per season (the season palette
//! recolours grass and leaves), and an atlas of edge tiles that round off and blend the borders of water,
//! fields and paths (autotiling). Render-only.

use crate::sprites::{color_of, season_color, TILE, WATER, WATER_B, SOIL};
use crate::sprites_gen;
use macroquad::prelude::*;

/// Sprites per atlas row; each atlas row is 32 px high (the tallest sprites are two tiles).
const PER_ROW: usize = 32;
const ROW_H: usize = 32;

pub struct Art {
    /// Sprite atlas per season (0 spring .. 3 winter), all with the same layout.
    pub atlas: [Texture2D; 4],
    pub rects: Vec<Rect>,
    /// Edge tiles: `EDGE_KINDS` kinds x 256 neighbour masks, 64 per row.
    pub edges: Texture2D,
}

/// Edge tile kinds.
pub const EDGE_WATER: usize = 0; // and 1: the second ripple frame
pub const EDGE_SOIL: usize = 2;
pub const EDGE_PATH: usize = 3;
pub const EDGE_ICE: usize = 4;
const EDGE_KINDS: usize = 5;
const EDGE_COLS: usize = 64;

/// Neighbour mask bits: set when that neighbour is of the same kind.
pub const N: u8 = 1; pub const E: u8 = 2; pub const S: u8 = 4; pub const W: u8 = 8;
pub const NE: u8 = 16; pub const SE: u8 = 32; pub const SW: u8 = 64; pub const NW: u8 = 128;

impl Art {
    pub fn new(sheet: &[Vec<String>]) -> Art {
        let rows = sheet.len().div_ceil(PER_ROW);
        let (w, h) = ((PER_ROW * TILE) as u16, (rows * ROW_H) as u16);
        let mut rects = Vec::new();
        for (i, s) in sheet.iter().enumerate() {
            assert!(s.len() <= ROW_H, "sprite {i} is taller than {ROW_H}");
            rects.push(Rect::new(((i % PER_ROW) * TILE) as f32, ((i / PER_ROW) * ROW_H) as f32, TILE as f32, s.len() as f32));
        }
        let atlas = [0, 1, 2, 3].map(|season| {
            let mut img = Image::gen_image_color(w, h, Color::new(0., 0., 0., 0.));
            for (i, s) in sheet.iter().enumerate() {
                let (ox, oy) = ((i % PER_ROW) * TILE, (i / PER_ROW) * ROW_H);
                for (y, row) in s.iter().enumerate() {
                    assert_eq!(row.len(), TILE, "sprite {i} row {y} is not {TILE} wide");
                    for (x, c) in row.bytes().enumerate() {
                        let [r, g, b, a] = season_color(c, season);
                        img.set_pixel((ox + x) as u32, (oy + y) as u32, Color::from_rgba(r, g, b, a));
                    }
                }
            }
            let tex = Texture2D::from_image(&img);
            tex.set_filter(FilterMode::Nearest);
            tex
        });
        Art { atlas, rects, edges: build_edges() }
    }

    /// Source rect of an edge tile.
    pub fn edge(kind: usize, mask: u8) -> Rect {
        let i = kind * 256 + mask as usize;
        Rect::new(((i % EDGE_COLS) * TILE) as f32, ((i / EDGE_COLS) * TILE) as f32, TILE as f32, TILE as f32)
    }
}

/// How far the border wanders in and out along an edge, 0..1; repeats every 16 px so neighbours line up.
fn wobble(t: f32, k: f32) -> f32 {
    use std::f32::consts::PI;
    0.5 + 0.32 * (t * PI / 4.0 + k).sin() + 0.18 * (t * PI / 2.0 + 2.0 * k).sin()
}

/// Distance from pixel (cx, cy) into the tile's own region, minus the ragged cut, for a neighbour mask.
/// Negative means the pixel lies outside (it belongs to the neighbour and stays transparent).
fn inside(cx: f32, cy: f32, mask: u8, cut: f32, ragged: f32, round: f32) -> f32 {
    let t = TILE as f32;
    let same = |b: u8| mask & b != 0;
    let mut d = f32::MAX;
    let side = |dist: f32, along: f32, k: f32| dist - cut - ragged * wobble(along, k);
    if !same(N) { d = d.min(side(cy, cx, 0.0)); }
    if !same(S) { d = d.min(side(t - cy, cx, 1.3)); }
    if !same(W) { d = d.min(side(cx, cy, 2.1)); }
    if !same(E) { d = d.min(side(t - cx, cy, 0.7)); }
    // outer corners are rounded off
    for (a, b, ox, oy) in [(N, W, 0.0, 0.0), (N, E, t, 0.0), (S, W, 0.0, t), (S, E, t, t)] {
        if same(a) || same(b) { continue; }
        let (dx, dy) = ((cx - ox).abs(), (cy - oy).abs());
        if dx < round && dy < round {
            let r = ((round - dx).powi(2) + (round - dy).powi(2)).sqrt();
            d = d.min(round - r - cut - ragged * 0.5);
        }
    }
    // inner corners: the neighbours' borders meet here, so the corner pixel area belongs outside too
    for (a, b, diag, ox, oy) in [(N, W, NW, 0.0, 0.0), (N, E, NE, t, 0.0), (S, W, SW, 0.0, t), (S, E, SE, t, t)] {
        if !(same(a) && same(b)) || same(diag) { continue; }
        let (dx, dy) = ((cx - ox).abs(), (cy - oy).abs());
        d = d.min(dx.max(dy) - cut - ragged * 0.5);
    }
    d
}

fn rgba(c: [u8; 4]) -> Color { Color::from_rgba(c[0], c[1], c[2], c[3]) }

fn build_edges() -> Texture2D {
    let rows = (EDGE_KINDS * 256).div_ceil(EDGE_COLS);
    let mut img = Image::gen_image_color((EDGE_COLS * TILE) as u16, (rows * TILE) as u16, Color::new(0., 0., 0., 0.));
    let cobbles = sprites_gen::cobbles();
    for kind in 0..EDGE_KINDS {
        for mask in 0..=255u8 {
            let i = kind * 256 + mask as usize;
            let (ox, oy) = ((i % EDGE_COLS) * TILE, (i / EDGE_COLS) * TILE);
            for y in 0..TILE {
                for x in 0..TILE {
                    let (cx, cy) = (x as f32 + 0.5, y as f32 + 0.5);
                    let col = match kind {
                        0 | 1 | 4 => {
                            let d = inside(cx, cy, mask, 1.6, 1.4, 6.0);
                            let base = if kind == 4 {
                                // ice: pale blue with a few white cracks
                                let crack = (x * 7 + y * 3) % 23 == 0 || (x + 2 * y) % 29 == 0;
                                if crack { [240, 248, 255, 255] } else { [196, 222, 240, 255] }
                            } else { color_of((if kind == 0 { WATER } else { WATER_B })[y].as_bytes()[x]) };
                            if d < -1.0 { None }
                            else if d < 0.0 { Some([92, 74, 50, 210]) } // wet earth of the bank
                            else if d < 1.2 { Some(if kind == 4 { [236, 244, 252, 255] } else { [214, 236, 246, 255] }) } // foam or rime
                            else if d < 3.5 { let [r, g, b, a] = base; Some([r.saturating_add(18), g.saturating_add(22), b.saturating_add(16), a]) } // shallows
                            else { Some(base) }
                        }
                        2 => {
                            let d = inside(cx, cy, mask, 0.4, 1.0, 3.0);
                            if d < 0.0 { None } else if d < 1.0 { Some([92, 58, 38, 255]) } else { Some(color_of(SOIL[y].as_bytes()[x])) }
                        }
                        _ => {
                            let d = inside(cx, cy, mask, 0.5, 1.0, 3.0);
                            if d < 0.0 { None } else if d < 1.0 { Some([96, 90, 84, 255]) } else { Some(color_of(cobbles[y].as_bytes()[x])) }
                        }
                    };
                    if let Some(c) = col { img.set_pixel((ox + x) as u32, (oy + y) as u32, rgba(c)); }
                }
            }
        }
    }
    let tex = Texture2D::from_image(&img);
    tex.set_filter(FilterMode::Nearest);
    tex
}
