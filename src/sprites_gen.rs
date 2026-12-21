//! Sprites made by code instead of by hand: ground tiles, trees, rocks and small ground details.
//! They come out as the same char grids as the hand-drawn ones in `sprites.rs` (same palette, '.' is
//! transparent), so the atlas, the season palettes and the sprite tests treat them alike.
//! Deterministic: the same variant number always gives the same picture.

use crate::sprites::TILE;

pub(crate) fn h(a: u32, b: u32, c: u32) -> u32 {
    let mut x = a.wrapping_mul(0x9e37_79b9) ^ b.wrapping_mul(0x85eb_ca6b) ^ c.wrapping_mul(0xc2b2_ae35);
    x ^= x >> 16; x = x.wrapping_mul(0x7feb_352d); x ^= x >> 15; x = x.wrapping_mul(0x846c_a68b); x ^= x >> 16;
    x
}

fn unit(a: u32, b: u32, c: u32) -> f32 { (h(a, b, c) & 0xffff) as f32 / 65535.0 }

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
    pub fn rows(self) -> Vec<String> {
        self.px.chunks(self.w).map(|r| String::from_utf8(r.to_vec()).unwrap()).collect()
    }
}

/// Wind sway frames: how far (px) the top of a crown leans, besides the still picture (0).
pub const SWAYS: [i32; 3] = [-1, 1, 2];

/// A sway frame of a tree-like picture: the crown leans `offset` px at the top and less further down, while the
/// trunk (`m t Z 4 5`) stays where it is; trunk hidden behind the crown shows through where the crown leaned away.
pub fn sway(rows: &[String], offset: i32) -> Vec<String> {
    let still = b"mtZ45";
    let (w, hgt) = (rows[0].len() as i32, rows.len() as i32);
    let mut g = Grid::new(w as usize, hgt as usize, b'.');
    for (y, r) in rows.iter().enumerate() { for (x, c) in r.bytes().enumerate() { g.set(x as i32, y as i32, c); } }
    let trunk = |c: u8| still.contains(&c);
    let crown = |c: u8| c != b'.' && c != b'o' && !trunk(c);
    // the crown bends from its lowest row: that row stays, rows above lean more and more
    let base = (0..hgt).rev().find(|&y| (0..w).any(|x| crown(g.get(x, y)))).unwrap_or(hgt - 1);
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
        let lean = ((base - y) as f32 / 7.0).clamp(0.0, 1.0);
        let mut dx = (offset as f32 * lean).round() as i32;
        // a row never leans past the picture's edge (its outline needs the last column)
        if let (Some(l), Some(r)) = ((0..w).find(|&x| crown(g.get(x, y))), (0..w).rev().find(|&x| crown(g.get(x, y)))) {
            dx = dx.clamp((1 - l).min(0), (w - 2 - r).max(0));
        }
        for x in 0..w { let c = g.get(x, y); if crown(c) { out.set(x + dx, y, c); } }
    }
    out.outline(b'o');
    out.rows()
}

/// Ground kinds, in the order of `sim::terrain::Ground`.
pub const GROUND_KINDS: usize = 5;
/// Variants of each ground tile, picked per map tile by hash.
pub const GROUND_VARIANTS: usize = 3;

/// A 16x16 ground tile: base colour with blades of grass, specks, leaf litter or pebbles.
/// Kinds: 0 lush, 1 grass, 2 dry, 3 forest floor, 4 gravel.
pub fn ground(kind: usize, variant: u32) -> Vec<String> {
    // Every kind shares the grass base colour, so neighbouring kinds blend instead of making squares;
    // they differ in what lies on it: more or fewer blades, dry tufts, leaf litter, pebbles.
    let mut g = Grid::new(TILE, TILE, b'7');
    let s = variant * 7 + kind as u32 * 101;
    let blotch = |g: &mut Grid, c: u8, cells: u32, keep: u32| {
        for y in 0..TILE as i32 {
            for x in 0..TILE as i32 {
                if h((x / 4) as u32, (y / 4) as u32, s + 3).is_multiple_of(cells) && !h(x as u32, y as u32, s + 4).is_multiple_of(keep) { g.set(x, y, c); }
            }
        }
    };
    let blades = |g: &mut Grid, n: u32, tip: u8, root: u8| {
        for i in 0..n {
            let (x, y) = ((h(i, 5, s) % 16) as i32, (h(i, 6, s) % 15) as i32);
            g.set(x, y, tip);
            g.set(x + (h(i, 7, s) % 3) as i32 - 1, y + 1, root);
        }
    };
    let specks = |g: &mut Grid, n: u32, c: u8, salt: u32| {
        for i in 0..n { g.set((h(i, 9, s + salt) % 16) as i32, (h(i, 10, s + salt) % 16) as i32, c); }
    };
    match kind {
        0 => { blotch(&mut g, b'8', 3, 3); blades(&mut g, 16, b'9', b'0'); specks(&mut g, 6, b'0', 1); }
        1 => { blotch(&mut g, b'8', 6, 3); blades(&mut g, 11, b'9', b'8'); specks(&mut g, 4, b'0', 1); }
        2 => { blotch(&mut g, b'T', 3, 2); blades(&mut g, 8, b'Y', b'T'); specks(&mut g, 5, b'Y', 1); }
        3 => { blotch(&mut g, b'J', 2, 3); specks(&mut g, 14, b'Q', 1); specks(&mut g, 10, b'R', 2); blades(&mut g, 4, b'8', b'J'); }
        _ => {
            blotch(&mut g, b'8', 5, 3);
            for i in 0..7 {
                let (x, y) = ((h(i, 1, s) % 15) as i32, (h(i, 2, s) % 15) as i32);
                g.set(x, y, b'v'); g.set(x + 1, y, b'u'); g.set(x, y + 1, b'u'); g.set(x + 1, y + 1, b'U');
            }
            specks(&mut g, 6, b'U', 3);
        }
    }
    g.rows()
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

/// Tree kinds, in the order of `sim::terrain::tree_kind`.
pub const TREE_KINDS: usize = 4;
/// Variants of each tree kind.
pub const TREE_VARIANTS: usize = 2;

/// Shade one leafy pixel: light from the top-left, leafy clumps from cell noise. Returns a leaf colour.
fn leaf(x: i32, y: i32, cx: f32, cy: f32, r: f32, seed: u32, pine: bool) -> u8 {
    let (nx, ny) = ((x as f32 + 0.5 - cx) / r, (y as f32 + 0.5 - cy) / r);
    let lit = -nx * 0.6 - ny * 0.8;
    let clump = unit((x as u32 + 40) / 3, (y as u32 + 40) / 3, seed) * 0.5 - 0.25;
    let v = lit + clump + unit(x as u32, y as u32, seed + 1) * 0.2;
    if pine { if v > 0.3 { b'C' } else if v > -0.35 { b'I' } else { b'P' } }
    else if v > 0.5 { b'E' } else if v > 0.0 { b'F' } else if v > -0.45 { b'M' } else { b'P' }
}

/// A tree, 16 wide and taller than a tile; its bottom row stands on the tile's bottom edge.
/// Kinds: 0 oak, 1 pine, 2 birch, 3 bush.
pub fn tree(kind: usize, variant: u32) -> Vec<String> {
    let s = variant * 31 + kind as u32 * 7 + 5;
    match kind {
        1 => {
            let mut g = Grid::new(TILE, 32, b'.');
            for y in 26..31 { for x in 7..9 { g.set(x, y, if x == 7 { b't' } else { b'm' }); } }
            // four tiers of branches, each wider than the one above, with a ragged lower rim
            let tiers = [(1, 8, 2.5), (6, 14, 4.5), (11, 20, 6.0), (16, 27, 7.5)];
            for (k, (top, bottom, half)) in tiers.iter().enumerate() {
                for y in *top..*bottom {
                    let t = (y - top) as f32 / (bottom - top) as f32;
                    let w = 0.8 + t * half + if y == bottom - 1 { (unit(y as u32, k as u32, s) - 0.5) * 2.0 } else { 0.0 };
                    for x in 0..16 {
                        let dx = x as f32 + 0.5 - 8.0;
                        if dx.abs() < w { g.set(x, y, leaf(x, y, 8.0 - w * 0.3, (*top as f32 + *bottom as f32) / 2.0, w.max(2.0), s, true)); }
                    }
                }
            }
            g.outline(b'o');
            g.rows()
        }
        3 => {
            let mut g = Grid::new(TILE, 16, b'.');
            let blobs = [(5.0, 10.5, 4.0), (10.5, 10.0, 4.2), (8.0, 7.5, 4.0)];
            fill_canopy(&mut g, &blobs, s, 8.0, 9.0, 6.0);
            if variant == 1 { for i in 0..5 { let (x, y) = (4 + (h(i, 4, s) % 8) as i32, 6 + (h(i, 5, s) % 6) as i32); if g.get(x, y) != b'.' { g.set(x, y, b'b'); } } }
            g.outline(b'o');
            g.rows()
        }
        _ => {
            let birch = kind == 2;
            let mut g = Grid::new(TILE, 28, b'.');
            // trunk with roots; birch bark is white with dark marks
            for y in 15..27 {
                let (x0, x1) = if y >= 25 { (5, 11) } else if birch { (7, 9) } else { (6, 10) };
                for x in x0..x1 {
                    let c = if birch {
                        if h(x as u32, y as u32, s).is_multiple_of(4) || y % 4 == 0 && x == 7 { b'm' } else { b'Z' }
                    } else if x == x0 || x == x1 - 1 || h(x as u32, y as u32, s).is_multiple_of(5) { b'm' } else { b't' };
                    g.set(x, y, c);
                }
            }
            let jitter = |i: u32| (unit(i, 9, s) - 0.5) * 2.0;
            let blobs: Vec<(f32, f32, f32)> = if birch {
                vec![(8.0 + jitter(1), 8.0, 5.0), (5.5, 11.0 + jitter(2), 3.6), (10.5, 10.5, 3.6), (8.0, 4.0, 3.5)]
            } else {
                vec![(8.0 + jitter(1), 9.0, 6.6), (4.5, 12.0 + jitter(2), 4.2), (11.5, 12.0, 4.4), (7.0 + jitter(3), 4.5, 4.4), (11.0, 6.5, 3.8)]
            };
            fill_canopy(&mut g, &blobs, s, 8.0, 9.0, if birch { 6.0 } else { 7.5 });
            g.outline(b'o');
            g.rows()
        }
    }
}

/// The same tree in winter: trunk and branches, a few last leaves (the season atlases turn them to snow when it
/// settles). Pines keep their needles.
pub fn bare_tree(kind: usize, variant: u32) -> Vec<String> {
    if kind == 1 { return tree(kind, variant); }
    let s = variant * 31 + kind as u32 * 7 + 5;
    let (height, fork) = if kind == 3 { (16usize, 15) } else { (28, 18) };
    let (bark, dark) = if kind == 2 { (b'Z', b'm') } else { (b't', b'm') };
    let mut g = Grid::new(TILE, height, b'.');
    for y in fork..height as i32 - 1 {
        let (x0, x1) = if kind == 3 { (7, 9) } else if y >= 25 { (5, 11) } else if kind == 2 { (7, 9) } else { (6, 10) };
        for x in x0..x1 { g.set(x, y, if x == x0 || x == x1 - 1 { dark } else { bark }); }
    }
    let limbs: &[(i32, i32)] = if kind == 3 { &[(3, 9), (6, 7), (11, 8), (13, 11)] } else { &[(2, 11), (4, 5), (8, 2), (12, 6), (13, 13)] };
    for (i, &(tx, ty)) in limbs.iter().enumerate() {
        let tx = tx + (h(i as u32, 3, s) % 3) as i32 - 1;
        let steps = (tx - 8).abs().max(fork - ty);
        for k in 0..=steps {
            let t = k as f32 / steps as f32;
            let (x, y) = ((8.0 + (tx - 8) as f32 * t).round() as i32, (fork as f32 + (ty - fork) as f32 * t).round() as i32);
            g.set(x, y, dark);
            // a twig halfway, and a last leaf or two at the tip
            if k == steps / 2 { let side = if tx < 8 { 1 } else { -1 }; g.set(x + side, y - 1, dark); g.set(x + side, y - 2, dark); }
        }
        g.set(tx, ty - 1, b'M');
        if h(i as u32, 4, s).is_multiple_of(2) { g.set(tx + 1, ty, b'F'); }
    }
    g.outline(b'o');
    g.rows()
}

fn fill_canopy(g: &mut Grid, blobs: &[(f32, f32, f32)], s: u32, cx: f32, cy: f32, r: f32) {
    for y in 0..g.h as i32 {
        for x in 0..g.w as i32 {
            let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
            let inside = blobs.iter().any(|(bx, by, br)| {
                let edge = br - 0.6 + unit(x as u32, y as u32, s + 2) * 0.9;
                (px - bx).powi(2) + (py - by).powi(2) < edge * edge
            });
            if inside { g.set(x, y, leaf(x, y, cx, cy, r, s, false)); }
        }
    }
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

/// A cobbled path tile: irregular stones in a darker grout, tiling seamlessly with itself.
pub fn cobbles() -> Vec<String> {
    let pts: Vec<(f32, f32)> = (0..16).map(|i| ((i % 4) as f32 * 4.0 + 0.8 + unit(i, 1, 99) * 2.4, (i / 4) as f32 * 4.0 + 0.8 + unit(i, 2, 99) * 2.4)).collect();
    let mut g = Grid::new(TILE, TILE, b'U');
    for y in 0..16 {
        for x in 0..16 {
            let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
            let mut best = (f32::MAX, f32::MAX, 0usize);
            for (i, (qx, qy)) in pts.iter().enumerate() {
                for (ox, oy) in [(0.0, 0.0), (16.0, 0.0), (-16.0, 0.0), (0.0, 16.0), (0.0, -16.0)] {
                    let d = ((px - qx - ox).powi(2) + (py - qy - oy).powi(2)).sqrt();
                    if d < best.0 { best = (d, best.0, i); } else if d < best.1 { best.1 = d; }
                }
            }
            let (d1, d2, i) = best;
            if d2 - d1 < 0.9 { continue; } // grout
            let (qx, qy) = pts[i];
            let (dx, dy) = (px - qx, py - qy);
            let lit = -dx * 0.5 - dy * 0.6;
            g.set(x, y, if lit > 0.9 { b'v' } else if lit > -0.8 { b'u' } else { b'X' });
        }
    }
    g.rows()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A sway frame keeps the trunk in place and moves the crown's top by the offset.
    #[test]
    fn sway_moves_the_crown_and_keeps_the_trunk() {
        for kind in 0..TREE_KINDS {
            let t = tree(kind, 0);
            for off in SWAYS {
                let s = sway(&t, off);
                assert_eq!((s.len(), s[0].len()), (t.len(), t[0].len()));
                let trunk_px = |v: &[String]| v.iter().enumerate().flat_map(|(y, r)| r.bytes().enumerate().filter(|(_, c)| b"mt".contains(c)).map(move |(x, _)| (x, y))).filter(|p| p.1 >= v.len() - 3).collect::<Vec<_>>();
                assert_eq!(trunk_px(&t), trunk_px(&s), "kind {kind}: the roots stay put");
                let left = |v: &[String]| v.iter().find_map(|r| r.bytes().position(|c| c != b'.')).unwrap_or(0) as i32;
                assert_eq!(left(&s) - left(&t), off, "kind {kind}: the top leans {off}");
            }
        }
    }

    #[test]
    fn generated_sprites_are_16_wide_and_use_the_palette() {
        let mut all = Vec::new();
        for k in 0..GROUND_KINDS { for v in 0..GROUND_VARIANTS { all.push(ground(k, v as u32)); } }
        for k in 0..TREE_KINDS { for v in 0..TREE_VARIANTS { all.push(tree(k, v as u32)); } }
        for v in 0..ROCK_VARIANTS { all.push(rock(v as u32)); }
        for i in 0..DETAILS { all.push(detail(i)); }
        all.push(flowers(0)); all.push(flowers(1)); all.push(cobbles());
        for s in &all {
            assert!(s.len() >= TILE && s.len() % 4 == 0);
            for row in s {
                assert_eq!(row.len(), TILE);
                for c in row.bytes().filter(|c| *c != b'.') { assert!(crate::sprites::PALETTE.iter().any(|(k, _)| *k == c), "'{}'", c as char); }
            }
        }
        // ground tiles are opaque, trees are not
        assert!((0..GROUND_KINDS).all(|k| ground(k, 0).iter().all(|r| !r.contains('.'))));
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
