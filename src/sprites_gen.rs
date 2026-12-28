//! Sprites made by code instead of by hand: rocks and small ground details, and how pictures sway in the wind
//! (trees are in `sprites_tree.rs`, crops in `sprites_crop.rs`).
//! They come out as the same char grids as the hand-drawn ones in `sprites.rs` (same palette, '.' is
//! transparent), so the atlas, the season palettes and the sprite tests treat them alike.
//! Deterministic: the same variant number always gives the same picture.

use crate::sprites::TILE;
use crate::sprites_tree::TRUNK;

pub(crate) fn h(a: u32, b: u32, c: u32) -> u32 {
    let mut x = a.wrapping_mul(0x9e37_79b9) ^ b.wrapping_mul(0x85eb_ca6b) ^ c.wrapping_mul(0xc2b2_ae35);
    x ^= x >> 16; x = x.wrapping_mul(0x7feb_352d); x ^= x >> 15; x = x.wrapping_mul(0x846c_a68b); x ^= x >> 16;
    x
}

pub(crate) fn unit(a: u32, b: u32, c: u32) -> f32 { (h(a, b, c) & 0xffff) as f32 / 65535.0 }

pub(crate) struct Grid { pub w: usize, pub h: usize, pub px: Vec<u8> }

impl Grid {
    pub fn new(w: usize, h: usize, fill: u8) -> Self { Grid { w, h, px: vec![fill; w * h] } }
    pub fn get(&self, x: i32, y: i32) -> u8 {
        if x < 0 || y < 0 || x >= self.w as i32 || y >= self.h as i32 { b'.' } else { self.px[y as usize * self.w + x as usize] }
    }
    pub fn set(&mut self, x: i32, y: i32, c: u8) {
        if x >= 0 && y >= 0 && x < self.w as i32 && y < self.h as i32 { self.px[y as usize * self.w + x as usize] = c; }
    }
    /// Dark outline around everything drawn (4-neighbours of opaque pixels that are still transparent).
    pub fn outline(&mut self, c: u8) {
        let copy = self.px.clone();
        for y in 0..self.h as i32 {
            for x in 0..self.w as i32 {
                if copy[y as usize * self.w + x as usize] != b'.' { continue; }
                let near = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|(dx, dy)| {
                    let (nx, ny) = (x + dx, y + dy);
                    nx >= 0 && ny >= 0 && nx < self.w as i32 && ny < self.h as i32 && copy[ny as usize * self.w + nx as usize] != b'.'
                });
                if near { self.set(x, y, c); }
            }
        }
    }
    /// An outline that is deep leaf green (`*`, for needles `%`) where it goes round leaves and dark elsewhere.
    pub fn outline_leafy(&mut self) {
        let copy = Grid { w: self.w, h: self.h, px: self.px.clone() };
        for y in 0..self.h as i32 {
            for x in 0..self.w as i32 {
                if copy.get(x, y) != b'.' { continue; }
                let near = [(0, 1), (1, 0), (-1, 0), (0, -1)].map(|(dx, dy)| copy.get(x + dx, y + dy));
                if near.iter().any(|c| b"CI%".contains(c)) { self.set(x, y, b'%'); } else if near.iter().any(|c| LEAFY.contains(c)) { self.set(x, y, b'*'); } else if near.iter().any(|c| *c != b'.') { self.set(x, y, b'o'); }
            }
        }
    }
    pub fn rows(self) -> Vec<String> {
        self.px.chunks(self.w).map(|r| String::from_utf8(r.to_vec()).unwrap()).collect()
    }
}

/// The leaf colours of trees with leaves that turn (`sprites_tree.rs`).
const LEAFY: &[u8] = b"!EFMP<=>+-";

/// Wind sway frames: how far (px) the top of a crown leans, besides the still picture (0).
pub const SWAYS: [i32; 3] = [-1, 1, 2];

/// A sway frame of a tree-like picture: the crown leans `offset` px at the top and less further down, while the
/// trunk (`sprites_tree::TRUNK`) stays where it is; trunk hidden behind the crown shows through where the crown leaned away.
pub fn sway(rows: &[String], offset: i32) -> Vec<String> {
    let (w, hgt) = (rows[0].len() as i32, rows.len() as i32);
    let mut g = Grid::new(w as usize, hgt as usize, b'.');
    for (y, r) in rows.iter().enumerate() { for (x, c) in r.bytes().enumerate() { g.set(x as i32, y as i32, c); } }
    let trunk = |c: u8| TRUNK.contains(&c);
    let crown = |c: u8| c != b'.' && c != b'o' && c != b'*' && !trunk(c);
    // the crown bends from its lowest row: that row stays, rows above lean more and more
    let base = (0..hgt).rev().find(|&y| (0..w).any(|x| crown(g.get(x, y)))).unwrap_or(hgt - 1);
    let bend = (base as f32 * 0.6).max(7.0);
    let mut out = Grid::new(w as usize, hgt as usize, b'.');
    for y in 0..hgt { for x in 0..w { let c = g.get(x, y); if trunk(c) { out.set(x, y, c); } } }
    // trunk columns grow up under where the crown was, so no hole opens above the trunk
    for x in 0..w {
        if let Some(top) = (0..hgt).find(|&y| trunk(g.get(x, y))) {
            let c = g.get(x, top);
            let mut y = top - 1;
            while y >= 0 && crown(g.get(x, y)) && y > base - 6 { out.set(x, y, c); y -= 1; }
        }
    }
    for y in 0..hgt {
        let lean = ((base - y) as f32 / bend).clamp(0.0, 1.0);
        let mut dx = (offset as f32 * lean).round() as i32;
        // a row never leans past the picture's edge (its outline needs the last column)
        if let (Some(l), Some(r)) = ((0..w).find(|&x| crown(g.get(x, y))), (0..w).rev().find(|&x| crown(g.get(x, y)))) {
            dx = dx.clamp((1 - l).min(0), (w - 2 - r).max(0));
        }
        for x in 0..w { let c = g.get(x, y); if crown(c) { out.set(x + dx, y, c); } }
    }
    out.outline_leafy();
    out.rows()
}

/// Small things lying on the grass, drawn over a ground tile now and then (transparent background).
/// 0 a tuft of tall grass, 1 pebbles, 2 clover, 3 fallen twigs, 4 a mushroom, 5 tiny daisies.
pub const DETAILS: usize = 6;
pub fn detail(i: usize) -> Vec<String> {
    let mut g = Grid::new(TILE, TILE, b'.');
    match i {
        0 => {
            for (k, x) in [5, 7, 8, 10, 12].iter().enumerate() {
                let tall = 3 + (k % 3) as i32;
                for d in 0..tall { g.set(*x - (d / 3) * if k % 2 == 0 { 1 } else { -1 }, 13 - d, if d == tall - 1 { b'9' } else if d == 0 { b'0' } else { b'8' }); }
            }
        }
        1 => {
            for (x, y) in [(4, 11), (9, 12), (11, 9)] {
                g.set(x, y, b'x'); g.set(x + 1, y, b'X'); g.set(x, y + 1, b'X'); g.set(x + 1, y + 1, b'z');
            }
        }
        2 => {
            for (x, y) in [(5, 6), (10, 10), (7, 12)] {
                for (dx, dy) in [(0, -1), (-1, 0), (1, 0), (0, 0)] { g.set(x + dx, y + dy, b'E'); }
                g.set(x, y + 1, b'0');
            }
        }
        3 => {
            for d in 0..6 { g.set(4 + d, 11 - d / 3, b'w'); }
            for d in 0..3 { g.set(7 + d, 9 - d, b'n'); }
        }
        4 => {
            g.set(8, 12, b'q'); g.set(8, 11, b'q');
            for x in 6..11 { g.set(x, 10, if x == 8 { b'q' } else { b'b' }); }
            for x in 7..10 { g.set(x, 9, b'b'); }
        }
        _ => {
            for (x, y) in [(4, 8), (9, 5), (12, 11), (6, 13)] {
                for (dx, dy) in [(0, -1), (-1, 0), (1, 0), (0, 1)] { g.set(x + dx, y + dy, b'q'); }
                g.set(x, y, b'y');
            }
        }
    }
    g.rows()
}

/// A flower tile (transparent background): a few flowers with stems and leaves.
pub fn flowers(variant: u32) -> Vec<String> {
    let mut g = Grid::new(TILE, TILE, b'.');
    let cols = *b"pfqbr";
    for i in 0..4u32 {
        let (x, y) = (2 + (h(i, 1, variant) % 12) as i32, 4 + (h(i, 2, variant) % 9) as i32);
        let c = cols[(h(i, 3, variant) % cols.len() as u32) as usize];
        g.set(x, y + 1, b'8'); g.set(x, y + 2, b'8'); g.set(x + 1, y + 2, b'9');
        for (dx, dy) in [(0, -1), (-1, 0), (1, 0), (0, 1)] { g.set(x + dx, y + dy, c); }
        g.set(x, y, b'y');
    }
    g.rows()
}

/// Rocks: 0 a big boulder, 1 a mossy one, 2 two small stones.
pub const ROCK_VARIANTS: usize = 3;
pub fn rock(variant: u32) -> Vec<String> {
    let mut g = Grid::new(TILE, TILE, b'.');
    let shapes: &[(f32, f32, f32, f32)] = match variant {
        0 => &[(8.0, 10.5, 6.5, 4.5), (6.5, 8.5, 4.0, 3.5)],
        1 => &[(8.5, 10.5, 6.0, 4.2), (9.5, 8.5, 4.0, 3.0)],
        _ => &[(5.5, 11.5, 3.6, 2.8), (11.0, 12.0, 3.0, 2.4)],
    };
    for y in 0..16 {
        for x in 0..16 {
            let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
            for (cx, cy, rx, ry) in shapes {
                let (nx, ny) = ((px - cx) / rx, (py - cy) / ry);
                if nx * nx + ny * ny < 1.0 - unit(x as u32, y as u32, variant + 50) * 0.12 {
                    let v = -nx * 0.6 - ny * 0.8 + (unit(x as u32 / 2, y as u32 / 2, variant + 51) - 0.5) * 0.5;
                    let c = if variant == 1 && ny < -0.35 && unit(x as u32, y as u32, 77) > 0.3 { if v > 0.3 { b'E' } else { b'F' } }
                        else if v > 0.55 { b'v' } else if v > 0.1 { b'x' } else if v > -0.4 { b'X' } else { b'z' };
                    g.set(x, y, c);
                    break;
                }
            }
        }
    }
    g.outline(b'o');
    g.rows()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sprites_tree::*;

    /// A sway frame keeps the trunk in place and moves the crown's top by the offset.
    #[test]
    fn sway_moves_the_crown_and_keeps_the_trunk() {
        for kind in 0..TREE_KINDS {
            let t = tree(kind, 0);
            for off in SWAYS {
                let s = sway(&t, off);
                assert_eq!((s.len(), s[0].len()), (t.len(), t[0].len()));
                let trunk_px = |v: &[String]| v.iter().enumerate().flat_map(|(y, r)| r.bytes().enumerate().filter(|(_, c)| b"mtZ".contains(c)).map(move |(x, _)| (x, y))).filter(|p| p.1 >= v.len() - 3).collect::<Vec<_>>();
                assert_eq!(trunk_px(&t), trunk_px(&s), "kind {kind}: the roots stay put");
                let left = |v: &[String]| v.iter().find_map(|r| r.bytes().position(|c| c != b'.')).unwrap_or(0) as i32;
                assert_eq!(left(&s) - left(&t), off, "kind {kind}: the top leans {off}");
            }
        }
    }

    #[test]
    fn generated_sprites_are_whole_tiles_wide_and_use_the_palette() {
        let mut all = Vec::new();
        for k in 0..TREE_KINDS { for v in 0..TREE_VARIANTS { all.push(tree(k, v as u32)); } }
        for v in 0..ROCK_VARIANTS { all.push(rock(v as u32)); }
        for i in 0..DETAILS { all.push(detail(i)); }
        all.push(flowers(0)); all.push(flowers(1));
        for s in &all {
            assert!(s.len() >= TILE && s.len() % 4 == 0);
            for row in s {
                assert!(row.len() % TILE == 0 && row.len() == s[0].len());
                for c in row.bytes().filter(|c| *c != b'.') { assert!(crate::sprites::PALETTE.iter().any(|(k, _)| *k == c), "'{}'", c as char); }
            }
        }
        assert!(tree(0, 0)[0].contains('.'));
    }

    /// Writes each tree with its sway frames side by side to /tmp/sway_*.ppm for a look.
    #[test]
    #[ignore]
    fn dump_sway() {
        for kind in 0..TREE_KINDS {
            let t = tree(kind, 0);
            let frames: Vec<Vec<String>> = std::iter::once(t.clone()).chain(SWAYS.iter().map(|o| sway(&t, *o))).collect();
            let (w, h) = (t[0].len() * frames.len(), t.len());
            let mut out = format!("P3 {w} {h} 255\n");
            for y in 0..h { for f in &frames { for c in f[y].bytes() {
                let [r, g, b, a] = crate::sprites::season_color(c, 1);
                let (r, g, b) = if a == 0 { (106, 178, 72) } else { (r, g, b) };
                out += &format!("{r} {g} {b} ");
            } } }
            std::fs::write(format!("/tmp/sway_{kind}.ppm"), out).unwrap();
        }
    }
}
