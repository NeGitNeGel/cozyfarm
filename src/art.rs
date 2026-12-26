//! Textures built at startup from the char-grid sprites: one sprite atlas per season (the season palette
//! recolours grass and leaves), and an atlas of edge tiles that round off and blend the borders of water,
//! fields and paths (autotiling). Render-only.

use crate::sprites::{color_of, season_color, TILE, WATER, WATER_B, SOIL};
use crate::sprites_gen;
use macroquad::prelude::*;

/// Atlas width in px; sprites are packed left to right in shelves as tall as their tallest sprite.
const ATLAS_W: usize = 1024;
/// Across the white disc, in px.
const DISC: usize = 64;

pub struct Art {
    /// Sprite atlas per season (0 spring .. 3 winter), all with the same layout.
    pub atlas: [Texture2D; 4],
    pub rects: Vec<Rect>,
    /// Same layout as the atlas: which way each pixel faces (red right, green down, 0.5 straight at the viewer), for the
    /// light pass; alpha is the sprite's outline.
    pub relief: Texture2D,
    /// Each sprite's height down to its lowest drawn row: where it touches the ground.
    pub foot: Vec<f32>,
    /// A white disc in every atlas, for the contact shadows: drawn from the same texture as the sprites, they share a batch.
    pub disc: Rect,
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
        // shelf packing: sprites may be any whole number of tiles wide and any height. Each sits in a 1 px frame
        // that repeats its edge pixels, so a sprite drawn at a fractional position (phones scale the canvas) never
        // samples its neighbour in the atlas: that showed as thin lines between ground tiles.
        let mut rects = Vec::new();
        let (mut x, mut y, mut shelf) = (0, 0, 0);
        for s in sheet {
            let w = s[0].len() + 2;
            if x + w > ATLAS_W { x = 0; y += shelf; shelf = 0; }
            rects.push(Rect::new((x + 1) as f32, (y + 1) as f32, (w - 2) as f32, s.len() as f32));
            x += w;
            shelf = shelf.max(s.len() + 2);
        }
        if x + DISC + 2 > ATLAS_W { x = 0; y += shelf; shelf = 0; }
        let disc = Rect::new((x + 1) as f32, (y + 1) as f32, DISC as f32, DISC as f32);
        shelf = shelf.max(DISC + 2);
        let (w, h) = (ATLAS_W as u16, (y + shelf) as u16);
        let atlas = [0, 1, 2, 3].map(|season| {
            let mut img = Image::gen_image_color(w, h, Color::new(0., 0., 0., 0.));
            for (i, s) in sheet.iter().enumerate() {
                let (ox, oy) = (rects[i].x as usize, rects[i].y as usize);
                for (y, row) in s.iter().enumerate() { assert_eq!(row.len(), rects[i].w as usize, "sprite {i} row {y} is ragged"); }
                let (w, h) = (s[0].len() as i32, s.len() as i32);
                for y in -1..=h {
                    for x in -1..=w {
                        let c = s[y.clamp(0, h - 1) as usize].as_bytes()[x.clamp(0, w - 1) as usize];
                        let [r, g, b, a] = season_color(c, season);
                        img.set_pixel((ox as i32 + x) as u32, (oy as i32 + y) as u32, Color::from_rgba(r, g, b, a));
                    }
                }
            }
            let r = DISC as f32 / 2.0;
            for y in 0..DISC {
                for x in 0..DISC {
                    if (x as f32 + 0.5 - r).hypot(y as f32 + 0.5 - r) <= r { img.set_pixel(disc.x as u32 + x as u32, disc.y as u32 + y as u32, WHITE); }
                }
            }
            let tex = Texture2D::from_image(&img);
            tex.set_filter(FilterMode::Nearest);
            tex
        });
        let mut img = Image::gen_image_color(w, h, Color::new(0., 0., 0., 0.));
        for (s, r) in sheet.iter().zip(&rects) {
            for (y, row) in relief(s).iter().enumerate() {
                for (x, n) in row.iter().enumerate() {
                    if let Some((nx, ny)) = n { img.set_pixel(r.x as u32 + x as u32, r.y as u32 + y as u32, Color::new(nx * 0.5 + 0.5, ny * 0.5 + 0.5, 0.0, 1.0)); }
                }
            }
        }
        let relief = Texture2D::from_image(&img);
        relief.set_filter(FilterMode::Nearest);
        Art { atlas, disc, rects, relief, foot: sheet.iter().map(|s| foot(s)).collect(), edges: build_edges() }
    }

    /// Source rect of an edge tile.
    pub fn edge(kind: usize, mask: u8) -> Rect {
        let i = kind * 256 + mask as usize;
        Rect::new(((i % EDGE_COLS) * TILE) as f32, ((i / EDGE_COLS) * TILE) as f32, TILE as f32, TILE as f32)
    }
}

/// Height of a sprite down to its lowest drawn row.
fn foot(s: &[String]) -> f32 {
    s.iter().rposition(|row| row.bytes().any(|c| color_of(c)[3] > 0)).map_or(s.len(), |y| y + 1) as f32
}

/// Which way each drawn pixel of a sprite faces, guessed from the flat picture: rounded across each row and towards
/// the top like a crown or a body, roughened by the picture's own light and dark. Wide pictures (houses) are
/// flat in the middle and only turn near their edges.
fn relief(s: &[String]) -> Vec<Vec<Option<(f32, f32)>>> {
    let (w, h) = (s[0].len(), s.len());
    let px = |x: i32, y: i32| -> Option<f32> {
        if x < 0 || y < 0 || x as usize >= w || y as usize >= h { return None; }
        let [r, g, b, a] = season_color(s[y as usize].as_bytes()[x as usize], 1);
        (a > 0).then_some((r as f32 * 0.3 + g as f32 * 0.55 + b as f32 * 0.15) / 255.0)
    };
    // first and last drawn pixel of each row, and the first of each column
    let span = |y: usize| (0..w).find(|&x| px(x as i32, y as i32).is_some()).zip((0..w).rfind(|&x| px(x as i32, y as i32).is_some()));
    let top: Vec<Option<usize>> = (0..w).map(|x| (0..h).find(|&y| px(x as i32, y as i32).is_some())).collect();
    (0..h).map(|y| {
        let row = span(y);
        (0..w).map(|x| {
            let here = px(x as i32, y as i32)?;
            let (a, b) = row?;
            let across = ((x as f32 + 0.5) - (a + b + 1) as f32 / 2.0) / ((b - a + 1) as f32 / 2.0);
            let bend = if w > 2 * TILE { across.signum() * across.abs().powi(6) } else { across * across.abs().sqrt() };
            let up = 1.0 - ((y - top[x]?) as f32 / 9.0).min(1.0);
            let slope = |dx: i32, dy: i32| px(x as i32 + dx, y as i32 + dy).unwrap_or(here);
            // a pixel brighter than the one below or beside it sticks out that way
            let (gx, gy) = (slope(-1, 0) - slope(1, 0), slope(0, -1) - slope(0, 1));
            Some(((bend * 0.8 - gx * 0.6).clamp(-1.0, 1.0), (-up * 0.6 - gy * 0.6).clamp(-1.0, 1.0)))
        }).collect()
    }).collect()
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn relief_is_round_and_the_foot_is_the_lowest_row() {
        let s: Vec<String> = ["................", "....11111111....", "....11111111....", "................"].map(String::from).to_vec();
        assert_eq!(foot(&s), 3.0);
        let r = relief(&s);
        assert!(r[0].iter().all(Option::is_none) && r[1][3].is_none());
        let (left, right) = (r[1][4].expect("drawn"), r[1][11].expect("drawn"));
        assert!(left.0 < -0.4 && right.0 > 0.4, "the sides face outwards");
        assert!(left.1 < 0.0 && r[2][4].expect("drawn").1 > left.1, "the top faces up");
        for s in crate::sprites::sheet() { assert!(relief(&s).iter().flatten().flatten().all(|n| n.0.abs() <= 1.0 && n.1.abs() <= 1.0)); }
    }
}
