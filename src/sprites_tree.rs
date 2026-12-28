//! Trees made by code: a crown is a heap of leaf clumps, each lit from the top left and dark underneath, on a trunk
//! with roots. Wider than the tile they stand on (their middle is the tile's middle). Same char grids as
//! `sprites_gen.rs`; the season palette turns blossom, leaves and snow.

use crate::sprites_gen::{h, unit, Grid};

/// Tree kinds, in the order of `sim::terrain::tree_kind`: 0 oak, 1 pine, 2 birch, 3 bush.
pub const TREE_KINDS: usize = 4;
/// Variants of each tree kind. The last oak blossoms in spring and turns crimson in autumn.
pub const TREE_VARIANTS: usize = 4;
const W: usize = 32;

/// Leaf colours from the lit side to the shade; the crown's rim is `RIM`.
type Leaves = [u8; 4];
const OAK: Leaves = *b"!EFM";
const BIRCH: Leaves = *b"!+-M";
const BLOSSOM: Leaves = *b"<=>M";
const PINE: Leaves = *b"CCI%"; // the same all year but for snow

/// One leaf clump: a ragged dome, light on top and dark along its lower edge. `lit` is how much light reaches it.
fn clump(g: &mut Grid, (cx, cy): (f32, f32), r: f32, lit: f32, ink: &Leaves, seed: u32) {
    let ry = r * 0.78;
    for y in (cy - ry) as i32 - 1..=(cy + ry) as i32 + 1 {
        for x in (cx - r) as i32 - 1..=(cx + r) as i32 + 1 {
            let (dx, dy) = ((x as f32 + 0.5 - cx) / r, (y as f32 + 0.5 - cy) / ry);
            let d = dx.hypot(dy) + (unit(x as u32 & 63, y as u32 & 63, seed) - 0.5) * 0.22;
            if d > 1.0 || x < 0 || y < 0 { continue; }
            // leaves lie in short flat strokes
            let v = lit - dx * 0.35 - dy * 0.75 + (unit((x as u32 + y as u32 % 2) / 2, y as u32, seed + 1) - 0.5) * 0.4;
            let v = if d > 0.74 && dy > 0.1 { v - 0.6 } else { v };
            g.set(x, y, ink[if v > 0.78 { 0 } else if v > 0.3 { 1 } else if v > -0.32 { 2 } else { 3 }]);
        }
    }
}

/// A crown: a ring of clumps round a full middle, the upper ones behind, so its edge is lobed and dark gaps show
/// between them. `r` is the clumps' size.
fn crown(g: &mut Grid, (cx, cy): (f32, f32), (rx, ry): (f32, f32), r: f32, ink: &Leaves, seed: u32) {
    let (ex, ey) = (rx - r, ry - r * 0.78);
    // the shade inside, seen between the clumps
    for y in 0..g.h as i32 { for x in 0..g.w as i32 {
        if ((x as f32 + 0.5 - cx) / (ex + r * 0.4)).hypot((y as f32 + 0.5 - cy) / (ey + r * 0.3)) < 1.0 { g.set(x, y, ink[3]); }
    } }
    let round = ((ex + ey) * std::f32::consts::PI / (r * 1.25)).round().max(5.0);
    let mut at: Vec<(f32, f32, f32)> = (0..round as u32).map(|k| {
        let a = (k as f32 + unit(k, 1, seed) * 0.5) / round * std::f32::consts::TAU;
        let size = r * (0.82 + unit(k, 2, seed) * 0.36);
        (a.cos() * (rx - size), a.sin() * (ry - size * 0.78), size)
    }).collect();
    let inner = (round * 0.6) as u32;
    at.extend((0..inner).map(|k| {
        let a = (k as f32 + unit(k, 3, seed) * 0.6) / inner as f32 * std::f32::consts::TAU + 0.4;
        (a.cos() * ex * 0.48, a.sin() * ey * 0.5, r * (0.9 + unit(k, 4, seed) * 0.3))
    }));
    at.sort_by(|a, b| a.1.total_cmp(&b.1));
    for (k, (x, y, size)) in at.into_iter().enumerate() {
        clump(g, (cx + x, cy + y), size, -x / rx * 0.35 - y / ry * 0.45 + 0.08, ink, seed + k as u32 * 7);
    }
}

/// A trunk from `y0` to the bottom row but one, `x0..x1` wide, with roots spreading at its foot.
fn trunk(g: &mut Grid, (x0, x1): (i32, i32), y0: i32, birch: bool, seed: u32) {
    let foot = g.h as i32 - 1;
    for y in y0..foot {
        let root = [3, 1, 1][((foot - 1 - y).min(2)) as usize] * i32::from(y >= foot - 3 && !birch) + i32::from(birch && y == foot - 1);
        for x in x0 - root..x1 + root {
            let edge = x >= x1 - 1 || x < x0;
            // in the shade right under the crown
            let c = if !birch && y < y0 + 8 { if edge { b'm' } else if h(x as u32, y as u32 / 3, seed).is_multiple_of(4) { b't' } else { b'm' } } else if birch { if h(x as u32 / 2, y as u32, seed).is_multiple_of(4) { b'm' } else if x == x1 - 1 { b'v' } else { b'Z' } }
                else if edge || h(x as u32, y as u32 / 4, seed).is_multiple_of(3) { b'm' } else { b't' };
            g.set(x, y, c);
        }
    }
}

/// The colours a standing tree's trunk is made of (they stay still in the wind).
pub const TRUNK: &[u8] = b"mtZ45v&";

pub fn tree(kind: usize, variant: u32) -> Vec<String> {
    let s = variant * 31 + kind as u32 * 7 + 5;
    let wob = |k: u32| (unit(k, 9, s) - 0.5) * 2.0;
    let mut g;
    match kind {
        1 => {
            // tiers of drooping branches, each wider than the one above
            g = Grid::new(W, 44, b'.');
            trunk(&mut g, (14, 18), 34, false, s);
            let slim = 1.0 - (variant % 2) as f32 * 0.14;
            for (k, (top, bottom, half)) in [(2, 12, 4.6), (7, 20, 7.2), (14, 29, 9.8), (22, 38, 12.2)].into_iter().enumerate() {
                for y in top..bottom + 2 {
                    let t = (y - top) as f32 / (bottom - top) as f32;
                    for x in 0..W as i32 {
                        let dx = x as f32 + 0.5 - 16.0 - wob(k as u32) * 0.5;
                        let hang = bottom as f32 - (dx / half).powi(2) * 1.5 + (unit(x as u32 / 2, k as u32, s) - 0.5) * 3.5;
                        if dx.abs() > 0.7 + t * half * slim + (unit(y as u32, k as u32 + 4, s) - 0.5) * 1.6 || y as f32 > hang { continue; }
                        // the tip stands in the sun, the lowest branches in the shade of the wood
                        let v = 0.75 - t * 0.6 - k as f32 * 0.17 - dx / half * 0.4 + (unit(x as u32, y as u32 / 2, s) - 0.5) * 0.7;
                        g.set(x, y, PINE[if y as f32 > hang - 1.6 { 3 } else if v > 0.42 { 0 } else if v > -0.25 { 2 } else { 3 }]);
                    }
                }
            }
        }
        3 => {
            g = Grid::new(W, 20, b'.');
            crown(&mut g, (16.0, 12.0), (9.5 + wob(1), 6.8), 3.6, &OAK, s);
            for i in 0..if variant == 1 { 8 } else { 0 } {
                let (x, y) = (9 + (h(i, 4, s) % 14) as i32, 8 + (h(i, 5, s) % 9) as i32);
                if g.get(x, y) != b'.' { g.set(x, y, b'b'); g.set(x, y - 1, b'c'); }
            }
        }
        2 => {
            g = Grid::new(W, 44, b'.');
            trunk(&mut g, (15, 18), 24, true, s);
            crown(&mut g, (16.0 + wob(1), 16.5), (9.0 + wob(3) * 0.8, 14.0 + wob(2)), 4.1, &BIRCH, s);
        }
        _ => {
            g = Grid::new(W, 40, b'.');
            trunk(&mut g, (14, 18 + (variant % 2) as i32), 24, false, s);
            let ink = if variant as usize == TREE_VARIANTS - 1 { &BLOSSOM } else { &OAK };
            let (rx, ry, cy) = [(12.9, 12.0, 16.0), (12.2, 13.4, 14.8), (11.4, 11.4, 17.0), (12.9, 11.6, 15.6)][variant as usize % 4];
            crown(&mut g, (16.0, cy), (rx, ry), 5.0, ink, s);
        }
    }
    g.outline_leafy();
    g.rows()
}

/// An orchard tree: rounder and lower than a wild one, blossoming in spring; `ripe` hangs it full of apples.
pub fn apple(ripe: bool) -> Vec<String> {
    let mut g = Grid::new(W, 32, b'.');
    trunk(&mut g, (14, 18), 20, false, 3);
    crown(&mut g, (16.0, 12.5), (12.0, 10.3), 4.6, if ripe { &OAK } else { &BLOSSOM }, 77);
    if ripe {
        for (x, y) in [(9, 8), (15, 5), (21, 8), (12, 13), (19, 13), (7, 15), (24, 14), (15, 18), (21, 18), (10, 19)] {
            for (dx, dy, c) in [(0, 0, b'c'), (1, 0, b'b'), (0, 1, b'b'), (1, 1, b'b'), (0, -1, b'P')] { g.set(x + dx, y + dy, c); }
        }
    }
    g.outline_leafy();
    g.rows()
}

/// A young orchard tree on its stake.
pub fn sapling() -> Vec<String> {
    let mut g = Grid::new(16, 20, b'.');
    for y in 9..19 { g.set(8, y, b't'); }
    for y in 11..19 { g.set(5, y, b'h'); }
    for x in 5..9 { g.set(x, 13, b'H'); }
    crown(&mut g, (8.5, 6.5), (4.8, 4.8), 2.4, &OAK, 5);
    g.outline_leafy();
    g.rows()
}

/// The same tree in winter: a forked skeleton with snow lying along its limbs (bark colour while there is no snow).
/// Pines keep their needles.
pub fn bare_tree(kind: usize, variant: u32) -> Vec<String> {
    let s = variant * 31 + kind as u32 * 7 + 5;
    match kind {
        1 => tree(kind, variant),
        3 => {
            let mut g = Grid::new(W, 20, b'.');
            for i in 0..5 { limb(&mut g, (15.0 + i as f32 * 0.5, 18.0), -2.7 + i as f32 * 0.56, 7.5, 0, 1, s + i * 11); }
            snowed(g)
        }
        2 => skeleton(44, (15, 18), 21, 9.0, true, s),
        _ => skeleton(40, (14, 18 + (variant % 2) as i32), 21, 9.5, false, s),
    }
}

/// The great oak of the Echo Woods, five tiles wide, in leaf or `bare`.
pub fn great_oak(bare: bool) -> Vec<String> {
    let mut g = Grid::new(80, 80, b'.');
    trunk(&mut g, (33, 47), 46, false, 9);
    for (x, y, w) in [(28, 77, 5), (25, 78, 8), (47, 77, 6), (47, 78, 9)] { for i in 0..w { g.set(x + i, y, if i % 3 == 0 { b't' } else { b'm' }); } }
    if bare {
        for (i, a) in [-2.85f32, -2.25, -1.6, -0.95, -0.3].into_iter().enumerate() { limb(&mut g, (35.0 + i as f32 * 2.0, 50.0), a, 21.0, 3, 3, 40 + i as u32 * 5); }
        return snowed(g);
    }
    crown(&mut g, (40.0, 28.0), (36.0, 26.5), 10.0, &OAK, 23);
    g.outline_leafy();
    g.rows()
}

/// An orchard tree without its leaves.
pub fn bare_apple() -> Vec<String> { skeleton(32, (14, 18), 18, 7.6, false, 3) }

fn skeleton(height: usize, wide: (i32, i32), y0: i32, reach: f32, birch: bool, s: u32) -> Vec<String> {
    let mut g = Grid::new(W, height, b'.');
    trunk(&mut g, wide, y0 + 2, birch, s);
    for (i, a) in [-2.7f32, -2.0, -1.2, -0.45].into_iter().enumerate() {
        let from = y0 as f32 + [3.0, 2.0, 2.0, 4.0][i];
        limb(&mut g, (15.5, from), a + (unit(i as u32, 6, s) - 0.5) * 0.25, reach, 1 + i32::from(!birch && i % 3 == 0), 2, s + i as u32 * 5);
    }
    snowed(g)
}

/// A limb from `at` towards angle `a`, `thick` px wider than one, forking `forks` more times into thinner ones.
fn limb(g: &mut Grid, at: (f32, f32), a: f32, len: f32, thick: i32, forks: u32, s: u32) {
    let (mut x, mut y, mut a) = (at.0, at.1, a);
    for k in 0..len as u32 {
        let (px, py) = (x as i32, y as i32);
        if px < 2 || px > g.w as i32 - 3 || py < 2 { return; }
        for d in 0..=thick { g.set(px + d, py, if d == 0 && thick > 0 { b't' } else { b'm' }); }
        // limbs bend up towards the light
        a += (unit(k, 7, s) - 0.5) * 0.3 + (-std::f32::consts::FRAC_PI_2 - a) * 0.04;
        x += a.cos(); y += a.sin();
    }
    if forks == 0 { return; }
    for (k, turn) in [-0.42f32, 0.5].into_iter().enumerate() { limb(g, (x, y), a + turn, len * 0.7, thick - 1, forks - 1, s * 3 + k as u32 + 1); }
}

/// The trunk gets its outline, thin twigs none; snow lies along the top of every limb: `&` is bark until the winter
/// palette whitens it.
fn snowed(mut g: Grid) -> Vec<String> {
    let copy = Grid { w: g.w, h: g.h, px: g.px.clone() };
    let drawn = |x: i32, y: i32| copy.get(x, y) != b'.';
    for y in 0..g.h as i32 { for x in 0..g.w as i32 {
        if drawn(x, y) { continue; }
        let stout = |dx: i32| drawn(x + dx, y) && drawn(x + 2 * dx, y) && drawn(x + 3 * dx, y);
        if stout(1) || stout(-1) || y == g.h as i32 - 1 && drawn(x, y - 1) { g.set(x, y, b'o'); }
        else if drawn(x, y + 1) && y < g.h as i32 - 5 { g.set(x, y, b'&'); }
    } }
    g.rows()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Trees reach further than their tile, but keep a margin to lean in the wind; no two look alike.
    #[test]
    fn crowns_are_wide_and_leave_room_to_sway() {
        let mut seen: Vec<Vec<String>> = Vec::new();
        for k in 0..TREE_KINDS { for v in 0..TREE_VARIANTS as u32 {
            let t = tree(k, v);
            assert!(t.iter().all(|r| r.len() == W && r.starts_with("..") && r.ends_with("..")), "kind {k} variant {v} touches the edge");
            let wide = t.iter().map(|r| r.trim_matches('.').len()).max().unwrap_or(0);
            assert!(wide >= 17, "kind {k} variant {v} is only {wide} px wide");
            assert!(!seen.contains(&t), "kind {k} variant {v} repeats another");
            seen.push(t);
        } }
        for (a, b) in [(apple(false), bare_apple()), (great_oak(false), great_oak(true)), (tree(0, 0), bare_tree(0, 0))] { assert_eq!((a.len(), a[0].len()), (b.len(), b[0].len()), "bare trees keep their size"); }
    }
}
