//! Textures built at startup from the char-grid sprites: one sprite atlas per season (the season palette
//! recolours grass and leaves), and which way their pixels face. Render-only.

use crate::sprites::{color_of, season_color, TILE};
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
    /// Each sprite's empty rows above its highest drawn one (faces in the panels start there).
    pub top: Vec<f32>,
    /// A white disc in every atlas, for the contact shadows: drawn from the same texture as the sprites, they share a batch.
    pub disc: Rect,
}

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
        Art { atlas, disc, rects, relief, foot: sheet.iter().map(|s| foot(s)).collect(), top: sheet.iter().map(|s| top(s)).collect() }
    }
}

/// Height of a sprite down to its lowest drawn row.
fn foot(s: &[String]) -> f32 {
    s.iter().rposition(|row| row.bytes().any(|c| color_of(c)[3] > 0)).map_or(s.len(), |y| y + 1) as f32
}

fn top(s: &[String]) -> f32 { s.iter().position(|row| row.bytes().any(|c| color_of(c)[3] > 0)).unwrap_or(0) as f32 }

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn relief_is_round_and_the_foot_is_the_lowest_row() {
        let s: Vec<String> = ["................", "....qqqqqqqq....", "....qqqqqqqq....", "................"].map(String::from).to_vec();
        assert_eq!((top(&s), foot(&s)), (1.0, 3.0));
        let r = relief(&s);
        assert!(r[0].iter().all(Option::is_none) && r[1][3].is_none());
        let (left, right) = (r[1][4].expect("drawn"), r[1][11].expect("drawn"));
        assert!(left.0 < -0.4 && right.0 > 0.4, "the sides face outwards");
        assert!(left.1 < 0.0 && r[2][4].expect("drawn").1 > left.1, "the top faces up");
        for s in crate::sprites::sheet() { assert!(relief(&s).iter().flatten().flatten().all(|n| n.0.abs() <= 1.0 && n.1.abs() <= 1.0)); }
    }
}
