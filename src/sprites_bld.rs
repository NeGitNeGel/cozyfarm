//! Buildings drawn by code at their full size: the house (one picture per level), barn, greenhouse, coop,
//! windmill tower, market stall, well and lantern. Each is wider than a tile and stands on its footprint
//! (`sim::Building::footprint`); the bottom row of the picture is the bottom of the footprint. Roof shingles use
//! the season colours `i j ( )`, so roofs lie under snow in winter. Render-only.

use crate::sprites_gen::Grid;

/// Pictures in sheet order (the house levels first).
pub const HOUSE_LEVELS: usize = 4;
pub const BARN: usize = HOUSE_LEVELS;
pub const GREENHOUSE: usize = BARN + 1;
pub const COOP: usize = GREENHOUSE + 1;
pub const WINDMILL: usize = COOP + 1;
pub const MARKET: usize = WINDMILL + 1;
pub const WELL: usize = MARKET + 1;
pub const LANTERN: usize = WELL + 1;
pub const COUNT: usize = LANTERN + 1;

/// Where the sails' hub sits on the windmill picture (px from its top-left).
pub const MILL_HUB: (f32, f32) = (16.0, 13.0);
/// Window panes per picture as (x, y, w, h) in px, for the lit windows at night.
pub fn windows(i: usize) -> &'static [(u8, u8, u8, u8)] {
    match i {
        0 | 1 => &[(9, 31, 6, 6), (33, 31, 6, 6)],
        2 | 3 => &[(9, 31, 6, 6), (33, 31, 6, 6), (22, 12, 4, 4)],
        BARN => &[(21, 13, 6, 5)],
        COOP => &[(6, 18, 4, 3)],
        WINDMILL => &[(14, 33, 4, 5)],
        _ => &[],
    }
}

/// Height in px of each picture, in sheet order.
pub fn all_heights() -> [usize; COUNT] { [48, 48, 48, 48, 48, 40, 32, 56, 32, 24, 28] }

pub fn all() -> Vec<Vec<String>> {
    let mut v: Vec<Vec<String>> = (0..HOUSE_LEVELS).map(house).collect();
    v.extend([barn(), greenhouse(), coop(), windmill(), market(), well(), lantern()]);
    v
}

fn rect(g: &mut Grid, x: i32, y: i32, w: i32, h: i32, c: u8) {
    for j in y..y + h { for i in x..x + w { g.set(i, j, c); } }
}

/// A shingled roof slope row by row: `left(y)`..=`right(y)` filled, a dark line every 4th row, staggered seams.
fn shingles(g: &mut Grid, y0: i32, y1: i32, span: &dyn Fn(i32) -> (i32, i32), light: u8, mid: u8, line: u8) {
    for y in y0..=y1 {
        let (l, r) = span(y);
        let row = (y - y0) % 4;
        for x in l..=r {
            let c = if row == 3 { line } else if row == 0 { light } else if (x + (y - y0) / 4 * 3) % 7 == 0 && row == 2 { line } else { mid };
            g.set(x, y, c);
        }
        g.set(l, y, line);
        g.set(r, y, line);
    }
}

/// A window: dark frame, glass with a highlight, a cross bar; `box_` adds a flower box under it.
fn window(g: &mut Grid, x: i32, y: i32, w: i32, h: i32, box_: bool) {
    rect(g, x - 1, y - 1, w + 2, h + 2, b'n');
    rect(g, x, y, w, h, b'V');
    for k in 0..2 { g.set(x + k, y + 1 - k, b'A'); g.set(x + k + 1, y + 1 - k, b'A'); }
    for j in y..y + h { g.set(x + w / 2, j, b'n'); }
    for i in x..x + w { g.set(i, y + h / 2, b'n'); }
    if box_ {
        rect(g, x - 1, y + h + 1, w + 2, 2, b'w');
        for i in 0..w + 2 { g.set(x - 1 + i, y + h, b"gpGfgp"[(i % 6) as usize]); }
    }
}

/// Brick or stone courses: `a` with `b` mortar lines, staggered every other course.
fn masonry(g: &mut Grid, x: i32, y: i32, w: i32, h: i32, (a, b): (u8, u8), (course, brick): (i32, i32)) {
    for j in 0..h {
        for i in 0..w {
            let row = j / course;
            let c = if j % course == course - 1 || (i + row % 2 * brick / 2) % brick == 0 { b } else { a };
            g.set(x + i, y + j, c);
        }
    }
}

/// The farmhouse on its 3x2 footprint, 48x48. Level 1 adds shutters and a porch, 2 a dormer, 3 a stone ground floor.
pub fn house(lvl: usize) -> Vec<String> {
    let mut g = Grid::new(48, 48, b'.');
    // walls: plaster with a timber frame and a band of shade under the eaves
    rect(&mut g, 4, 23, 40, 22, b'W');
    rect(&mut g, 4, 23, 40, 2, b'{');
    rect(&mut g, 36, 25, 8, 20, b'{');
    for x in [4, 43] { rect(&mut g, x, 23, 1, 22, b'n'); }
    if lvl >= 3 { masonry(&mut g, 4, 37, 40, 7, (b'x', b'X'), (3, 6)); }
    // stone footing
    masonry(&mut g, 3, 44, 42, 4, (b'X', b'z'), (2, 5));
    // roof: ridge narrow at the top, wide eaves at the bottom
    shingles(&mut g, 5, 24, &|y| { let half = 13 + (y - 5) * 10 / 19; (24 - half, 23 + half) }, b'i', b'j', b'K');
    rect(&mut g, 11, 4, 26, 1, b'K');
    rect(&mut g, 1, 25, 46, 1, b'n');
    // chimney
    masonry(&mut g, 33, 1, 5, 11, (b'x', b'X'), (3, 4));
    rect(&mut g, 32, 0, 7, 1, b'z');
    // dormer (level 2+): a small gable with a window in the roof
    if lvl >= 2 {
        rect(&mut g, 19, 10, 10, 8, b'W');
        shingles(&mut g, 6, 10, &|y| { let half = (y - 6) + 2; (24 - half - 1, 23 + half + 1) }, b'i', b'j', b'K');
        window(&mut g, 22, 12, 4, 4, false);
        rect(&mut g, 18, 18, 12, 1, b'K');
    }
    // door: planks, a knob, a doorstep
    rect(&mut g, 19, 31, 10, 14, b'n');
    rect(&mut g, 20, 32, 8, 12, b'w');
    for x in [22, 25] { rect(&mut g, x, 32, 1, 12, b't'); }
    g.set(26, 38, b'y');
    rect(&mut g, 18, 45, 12, 1, b'v');
    // windows with flower boxes, shutters from level 1
    for x in [9, 33] {
        window(&mut g, x, 31, 6, 6, true);
        if lvl >= 1 { for sx in [x - 3, x + 7] { rect(&mut g, sx, 30, 2, 8, b'B'); rect(&mut g, sx, 33, 2, 1, b'N'); } }
    }
    // porch (level 1+): a little roof over the door on two posts
    if lvl >= 1 {
        shingles(&mut g, 26, 29, &|y| (16 - (y - 26), 31 + (y - 26)), b'i', b'j', b'K');
        rect(&mut g, 13, 30, 22, 1, b'n');
        for x in [14, 33] { rect(&mut g, x, 31, 1, 14, b'n'); }
    }
    if lvl >= 3 {
        // a hanging lamp beside the door
        rect(&mut g, 30, 33, 2, 3, b'y');
        g.set(30, 32, b'z'); g.set(31, 32, b'z');
    }
    g.outline(b'o');
    g.rows()
}

/// Red barn on its 3x2 footprint, 48x48: gambrel front with white trim, hay loft, big braced doors.
pub fn barn() -> Vec<String> {
    let mut g = Grid::new(48, 48, b'.');
    // gambrel outline of the front: steep lower sides, shallow upper roof
    let span = |y: i32| -> (i32, i32) {
        if y < 11 { let half = 9 + (y - 2) * 10 / 9; (24 - half, 23 + half) } else if y < 20 { let half = 19 + (y - 11) * 3 / 9; (24 - half, 23 + half) } else { (3, 44) }
    };
    for y in 2..46 {
        let (l, r) = span(y);
        for x in l..=r { g.set(x, y, if (x - l) % 4 == 3 { b'b' } else { b'c' }); }
    }
    // roof band along the top edge (snow lies here), white trim under it
    for y in 2..20 {
        let (l, r) = span(y);
        for k in 0..3 { g.set(l + k, y, if k == 2 { b'q' } else { b'(' }); g.set(r - k, y, if k == 2 { b'q' } else { b'(' }); }
    }
    for x in span(2).0..=span(2).1 { g.set(x, 2, b')'); g.set(x, 3, b'('); g.set(x, 4, b'q'); }
    rect(&mut g, 3, 20, 42, 1, b'q');
    for x in [3, 44] { rect(&mut g, x, 20, 1, 26, b'q'); }
    // hay loft with straw peeking out
    rect(&mut g, 20, 11, 8, 8, b'q');
    rect(&mut g, 21, 12, 6, 6, b'e');
    rect(&mut g, 21, 16, 6, 2, b'H');
    g.set(22, 15, b'h'); g.set(25, 15, b'H');
    // double doors with white X braces
    rect(&mut g, 14, 28, 20, 18, b'q');
    for (x0, x1) in [(15, 23), (24, 32)] {
        rect(&mut g, x0, 29, x1 - x0 + 1, 17, b'b');
        for k in 0..17 {
            let f = k * (x1 - x0) / 16;
            g.set(x0 + f, 29 + k, b'q');
            g.set(x1 - f, 29 + k, b'q');
        }
    }
    rect(&mut g, 23, 29, 2, 17, b'q');
    // footing
    masonry(&mut g, 2, 46, 44, 2, (b'X', b'z'), (2, 5));
    g.outline(b'o');
    g.rows()
}

/// Glasshouse on its 3x2 footprint, 48x40: brick base, glass walls and roof, green plants inside.
pub fn greenhouse() -> Vec<String> {
    let mut g = Grid::new(48, 40, b'.');
    // glass roof: a low gable of panes
    for y in 2..15 {
        let half = 10 + (y - 2) * 13 / 12;
        for x in 24 - half..24 + half { g.set(x, y, if (x + y) % 9 == 0 { b'A' } else { b'V' }); }
        g.set(24 - half, y, b'v'); g.set(23 + half, y, b'v');
    }
    for x in (5..44).step_by(6) { for y in 2..15 { if g.get(x, y) != b'.' { g.set(x, y, b'v'); } } }
    rect(&mut g, 13, 1, 22, 1, b'v');
    rect(&mut g, 1, 14, 46, 1, b'v');
    // glass walls with plants inside
    rect(&mut g, 2, 15, 44, 17, b'V');
    for i in 0..44 {
        let x = 2 + i;
        let top = 24 + (crate::sprites_gen::h(i as u32, 3, 11) % 4) as i32;
        for y in top..32 { g.set(x, y, if (x + y) % 3 == 0 { b'G' } else { b'g' }); }
        if crate::sprites_gen::h(i as u32, 5, 11).is_multiple_of(5) { g.set(x, top + 1, b'O'); }
        if crate::sprites_gen::h(i as u32, 6, 11).is_multiple_of(7) { g.set(x, top, b'l'); }
    }
    for k in 0..6 { g.set(6 + k, 16 + k, b'A'); g.set(30 + k, 16 + k, b'A'); }
    for x in (2..47).step_by(6) { rect(&mut g, x, 15, 1, 17, b'v'); }
    rect(&mut g, 2, 22, 44, 1, b'v');
    // door
    rect(&mut g, 20, 21, 8, 11, b'v');
    rect(&mut g, 21, 22, 6, 10, b'A');
    rect(&mut g, 23, 22, 2, 10, b'v');
    // brick base
    masonry(&mut g, 2, 32, 44, 8, (b'k', b'K'), (2, 4));
    rect(&mut g, 20, 32, 8, 8, b'v');
    rect(&mut g, 21, 32, 6, 8, b'4');
    g.outline(b'o');
    g.rows()
}

/// Wooden hen house on its 2x2 footprint, 32x32: plank walls, shingled roof, a pop hole with a ramp.
pub fn coop() -> Vec<String> {
    let mut g = Grid::new(32, 32, b'.');
    for y in 14..29 { for x in 3..29 { g.set(x, y, if (y - 14) % 3 == 2 { b't' } else { b'w' }); } }
    rect(&mut g, 3, 14, 1, 15, b'n'); rect(&mut g, 28, 14, 1, 15, b'n');
    shingles(&mut g, 3, 14, &|y| { let half = 4 + (y - 3) * 12 / 11; (16 - half, 15 + half) }, b'(', b')', b'n');
    rect(&mut g, 13, 2, 6, 1, b'n');
    // round window with straw (the nests)
    rect(&mut g, 6, 18, 4, 3, b'e');
    rect(&mut g, 6, 20, 4, 1, b'H');
    // pop hole, ramp with slats
    rect(&mut g, 14, 21, 6, 8, b'n');
    rect(&mut g, 15, 22, 4, 7, b'e');
    for k in 0..4 { rect(&mut g, 19 + k * 2, 28 + k / 2, 2, 1, b't'); }
    rect(&mut g, 19, 29, 8, 1, b'n');
    // legs
    for x in [4, 27] { rect(&mut g, x, 29, 1, 3, b'n'); }
    g.outline(b'o');
    g.rows()
}

/// Windmill tower on its 2x2 footprint, 32x56 (it rises well above). The sails are drawn turning by the renderer.
pub fn windmill() -> Vec<String> {
    let mut g = Grid::new(32, 56, b'.');
    // tapered whitewashed tower, shaded on the right
    for y in 14..54 {
        let half = 7 + (y - 14) * 5 / 40;
        for x in 16 - half..16 + half { g.set(x, y, if x >= 16 + half - 3 { b'{' } else if (y - 14) % 6 == 5 && (x + y) % 3 == 0 { b'v' } else { b'W' }); }
    }
    // cap: a rounded wooden roof
    for y in 3..15 {
        let half = [3, 5, 7, 8, 9, 9, 10, 10, 10, 10, 10, 10][(y - 3) as usize];
        for x in 16 - half..16 + half { g.set(x, y, if (x + y / 2) % 5 == 0 { b')' } else { b'(' }); }
    }
    rect(&mut g, 5, 14, 22, 1, b'n');
    // door and window
    rect(&mut g, 13, 44, 6, 10, b'n');
    rect(&mut g, 14, 45, 4, 9, b'w');
    window(&mut g, 14, 33, 4, 5, false);
    masonry(&mut g, 7, 52, 18, 4, (b'X', b'z'), (2, 4));
    g.outline(b'o');
    // the hub the sails turn on
    rect(&mut g, 15, 12, 3, 3, b'n');
    g.rows()
}

/// Market stall on its 2x1 footprint, 32x32: striped awning, a counter of crates with produce.
pub fn market() -> Vec<String> {
    let mut g = Grid::new(32, 32, b'.');
    for x in [3, 28] { rect(&mut g, x, 8, 2, 24, b'n'); }
    // awning: red and white stripes, scalloped hem
    for y in 3..12 { for x in 1..31 { g.set(x, y, if (x / 4) % 2 == 0 { b'b' } else { b'q' }); } }
    for x in 1..31 { if (x % 4) < 2 { g.set(x, 12, if (x / 4) % 2 == 0 { b'b' } else { b'q' }); } }
    rect(&mut g, 1, 3, 30, 1, b'c');
    // counter
    rect(&mut g, 2, 21, 28, 9, b'w');
    for y in [23, 26] { rect(&mut g, 2, y, 28, 1, b't'); }
    rect(&mut g, 2, 21, 28, 1, b'n');
    // crates of produce on the counter
    let goods: [(i32, [u8; 2]); 4] = [(4, *b"OD"), (10, *b"hH"), (16, *b"bc"), (22, *b"gl")];
    for (x, [a, b]) in goods {
        rect(&mut g, x, 17, 6, 4, b't');
        for i in 0..6 { g.set(x + i, 16, if i % 2 == 0 { a } else { b }); g.set(x + i, 15, if i % 3 == 1 { a } else { b'.' }); }
    }
    // a little price board
    rect(&mut g, 12, 24, 8, 4, b'H');
    rect(&mut g, 13, 25, 2, 1, b'n'); rect(&mut g, 16, 25, 3, 1, b'n');
    g.outline(b'o');
    g.rows()
}

/// Stone well with a little roof and a bucket, 16x24.
pub fn well() -> Vec<String> {
    let mut g = Grid::new(16, 24, b'.');
    shingles(&mut g, 1, 6, &|y| (7 - (y - 1), 8 + (y - 1)), b'(', b')', b'n');
    for x in [2, 13] { rect(&mut g, x, 7, 1, 8, b'n'); }
    rect(&mut g, 7, 7, 1, 5, b'H');
    rect(&mut g, 6, 11, 3, 3, b'w'); g.set(6, 11, b'n'); g.set(8, 11, b'n');
    // stone ring with dark water inside
    masonry(&mut g, 1, 15, 14, 8, (b'x', b'X'), (3, 4));
    rect(&mut g, 2, 14, 12, 2, b'N');
    rect(&mut g, 1, 15, 14, 1, b'v');
    g.outline(b'o');
    g.rows()
}

/// Post lantern, 16x28: a tall post with a glass box (it glows at night).
pub fn lantern() -> Vec<String> {
    let mut g = Grid::new(16, 28, b'.');
    rect(&mut g, 7, 10, 2, 16, b'n');
    rect(&mut g, 4, 25, 8, 2, b'z');
    rect(&mut g, 4, 3, 8, 1, b'z');
    rect(&mut g, 5, 2, 6, 1, b'z');
    rect(&mut g, 5, 4, 6, 6, b'y');
    rect(&mut g, 7, 5, 2, 3, b'L');
    for x in [4, 11] { rect(&mut g, x, 4, 1, 6, b'z'); }
    rect(&mut g, 4, 10, 8, 1, b'z');
    g.outline(b'o');
    g.rows()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sprites::PALETTE;

    #[test]
    fn buildings_are_whole_tiles_wide_and_use_the_palette() {
        let all = all();
        assert_eq!(all.len(), COUNT);
        for (i, s) in all.iter().enumerate() { assert_eq!(s.len(), all_heights()[i], "height of building {i}"); }
        for (i, s) in all.iter().enumerate() {
            let w = s[0].len();
            assert!(w % 16 == 0, "building {i} is {w} px wide");
            for row in s {
                assert_eq!(row.len(), w, "building {i} has ragged rows");
                for c in row.bytes().filter(|c| *c != b'.') {
                    assert!(PALETTE.iter().any(|(k, _)| *k == c), "building {i}: '{}' is not in the palette", c as char);
                }
            }
        }
    }

    /// Writes every building in all four seasons to /tmp/bld_*.ppm for a look.
    #[test]
    #[ignore]
    fn dump_buildings() {
        for (i, s) in all().iter().enumerate() {
            for season in 0..4 {
                let (w, h) = (s[0].len(), s.len());
                let mut out = format!("P3 {w} {h} 255\n");
                for row in s { for c in row.bytes() {
                    let [r, g, b, a] = crate::sprites::season_color(c, season);
                    let (r, g, b) = if a == 0 { (255, 0, 255) } else { (r, g, b) };
                    out += &format!("{r} {g} {b} ");
                } }
                std::fs::write(format!("/tmp/bld_{i}_{season}.ppm"), out).unwrap();
            }
        }
    }
}
