//! Buildings drawn by code at their full size: the house (one picture per level), barn, greenhouse, coop,
//! windmill tower, market stall, well and lantern. Each is wider than a tile and stands on its footprint
//! (`sim::Building::footprint`); the bottom row of the picture is the bottom of the footprint. Roof shingles use
//! the season colours `i j ( )`, so roofs lie under snow in winter. Render-only.

use crate::sprites_gen::{h, Grid};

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
        0 | 1 => &[(9, 36, 6, 10), (33, 36, 6, 10)],
        2 | 3 => &[(9, 36, 6, 10), (33, 36, 6, 10), (22, 12, 4, 4)],
        BARN => &[(21, 13, 6, 5)],
        COOP => &[(6, 18, 4, 3)],
        WINDMILL => &[(14, 19, 4, 5)],
        _ => &[],
    }
}

/// The opening of each door as (x, y, w, h) in px, for whoever goes through it: people must fit (cows and hens at theirs).
/// The renderer opens the house's (every cottage has the same one).
pub fn door(i: usize) -> Option<(i32, i32, i32, i32)> {
    match i {
        0..HOUSE_LEVELS => Some((19, 32, 10, 24)),
        BARN => Some((15, 23, 18, 23)),
        GREENHOUSE => Some((20, 16, 8, 24)),
        COOP => Some((14, 19, 6, 10)),
        WINDMILL => Some((12, 32, 8, 24)),
        _ => None,
    }
}

/// How many rows of a picture are its roof, for buildings whose ridge runs left to right: seen from the side they have
/// a gable, and so has their shadow (render/light.rs). 0 for the rest.
pub fn ridge(i: usize) -> f32 {
    if i < HOUSE_LEVELS { 22.0 } else if i == GREENHOUSE { 14.0 } else if i == COOP { 13.0 } else { 0.0 }
}

/// Height of the house and cottage pictures.
pub const HOUSE_H: usize = 60;
/// Height in px of each picture, in sheet order.
pub fn all_heights() -> [usize; COUNT] { [HOUSE_H, HOUSE_H, HOUSE_H, HOUSE_H, 48, 40, 32, 56, 32, 24, 28] }

pub fn all() -> Vec<Vec<String>> {
    let mut v: Vec<Vec<String>> = (0..HOUSE_LEVELS).map(house).collect();
    v.extend([barn(), greenhouse(), coop(), windmill(), market(), well(), lantern()]);
    v
}

fn rect(g: &mut Grid, x: i32, y: i32, w: i32, h: i32, c: u8) {
    for j in y..y + h { for i in x..x + w { g.set(i, j, c); } }
}

/// A roof slope row by row: `left(y)`..=`right(y)` filled with rows of tiles, each tile its own shade with a lit
/// foot, darker towards the right edge; `lit` is the sunlit tile, `line` the seams.
fn shingles(g: &mut Grid, y0: i32, y1: i32, span: &dyn Fn(i32) -> (i32, i32), [lit, light, mid, line]: [u8; 4]) {
    for y in y0..=y1 {
        let (l, r) = span(y);
        let (course, row) = ((y - y0) / 4, (y - y0) % 4);
        for x in l..=r {
            let along = x + course * 3 + 60;
            let shade = h((along / 6) as u32, course as u32, 41) % 8 + if x > r - 5 { 3 } else { 0 };
            let c = if row == 3 { line } else if along % 6 == 5 { if row == 0 { mid } else { line } }
                else if shade > 7 { mid } else if row == 2 && shade < 5 || shade == 0 { lit } else if shade < 6 { light } else { mid };
            g.set(x, y, c);
        }
        g.set(l, y, line);
        g.set(r, y, line);
    }
}
const RED: [u8; 4] = *b"_ijK";
const WOOD: [u8; 4] = *b"}()n";

/// Planks side by side, each its own shade, with a dark gap between them.
fn planks(g: &mut Grid, x: i32, y: i32, w: i32, hgt: i32, wide: i32, [lit, mid, dark]: [u8; 3]) {
    for j in 0..hgt { for i in 0..w {
        let r = h((i / wide) as u32, 3, 17) % 4;
        g.set(x + i, y + j, if i % wide == wide - 1 { dark } else if r == 0 || r == 1 && h(i as u32, (j / 3) as u32, 5).is_multiple_of(4) { lit } else { mid });
    } }
}

/// Ivy climbing from (x, y1) up to y0, `half` px to each side, a flower here and there.
fn ivy(g: &mut Grid, x: i32, y0: i32, y1: i32, half: i32, seed: u32) {
    for y in y0..=y1 {
        let mid = x + ((y as f32 * 0.45 + seed as f32).sin() * 1.6) as i32;
        let reach = half - i32::from(y < y0 + 3) - i32::from(h(y as u32, 1, seed).is_multiple_of(3));
        for dx in -reach..=reach {
            let r = h((x + dx) as u32, y as u32, seed) % 9;
            if r == 0 && dx.abs() == reach { continue; }
            g.set(mid + dx, y, if r == 1 { b'q' } else if y % 3 == 0 && dx < reach { b'l' } else if y % 3 == 2 { b'%' } else if r < 6 { b'g' } else { b'G' });
        }
    }
}

/// Grass growing up against the foot of a wall, so the building sits in the ground (drawn last, over the outline).
fn tufts(g: &mut Grid, x0: i32, x1: i32, gap: (i32, i32), seed: u32) {
    let foot = g.h as i32 - 1;
    for x in x0..x1 {
        if (gap.0..gap.1).contains(&x) { continue; }
        for d in 0..(h(x as u32, 2, seed) % 7) as i32 - 2 { g.set(x, foot - d, if d == 0 { b'0' } else if d == 1 { b'8' } else { b'9' }); }
    }
}

/// A window: dark frame, panes that mirror the sky, a white cross bar; `box_` adds a flower box under it.
fn window(g: &mut Grid, x: i32, y: i32, w: i32, h: i32, box_: bool) {
    rect(g, x - 1, y - 1, w + 2, h + 2, b'n');
    for j in 0..h { for i in 0..w { g.set(x + i, y + j, if j == 0 { b'N' } else if (i + j) % 5 == 3 { b'A' } else if i + j > 7 { b'a' } else { b'B' }); } }
    for j in y..y + h { g.set(x + w / 2, j, b'W'); }
    for i in x..x + w { g.set(i, y + h / 2, b'W'); }
    if box_ {
        for i in 0..w + 2 { g.set(x - 1 + i, y + h - 1, b"gGlggGl"[(i % 7) as usize]); g.set(x - 1 + i, y + h, b"gpqgpgfq"[(i % 8) as usize]); }
        rect(g, x - 1, y + h + 1, w + 2, 1, b'(');
        rect(g, x - 1, y + h + 2, w + 2, 1, b'w');
    }
}

/// Brick or stone courses: `a` with `b` mortar lines, staggered every other course; the odd stone catches the light.
fn masonry(g: &mut Grid, x: i32, y: i32, w: i32, hgt: i32, (a, b): (u8, u8), (course, brick): (i32, i32)) {
    let lit = match a { b'x' => b'v', b'X' => b'x', b'k' => b'i', _ => a };
    for j in 0..hgt {
        for i in 0..w {
            let row = j / course;
            let at = i + row % 2 * brick / 2;
            let c = if j % course == course - 1 || at % brick == 0 { b } else if j % course == 0 && h((at / brick) as u32, row as u32, 29).is_multiple_of(3) { lit } else { a };
            g.set(x + i, y + j, c);
        }
    }
}

/// The farmhouse on its 3x2 footprint, 48x60, its door as tall as the people who use it. Level 1 adds shutters and a gabled porch, 2 a dormer and ivy, 3 a stone
/// ground floor and a lamp.
pub fn house(lvl: usize) -> Vec<String> {
    let mut g = Grid::new(48, HOUSE_H, b'.');
    // walls: plaster patched with age between timbers, in the shade of the eaves and of the right side
    for y in 23..57 { for x in 4..44 {
        let old = h(x as u32 / 3, y as u32 / 2, 8).is_multiple_of(7);
        g.set(x, y, if y < 28 || x > 39 || old { b'{' } else { b'W' });
    } }
    if lvl >= 3 { masonry(&mut g, 5, 49, 38, 7, (b'x', b'X'), (3, 6)); }
    for x in [4, 17, 30, 43] { rect(&mut g, x, 23, 1, 34, b'n'); }
    rect(&mut g, 4, 28, 40, 1, b'n');
    if lvl < 3 { rect(&mut g, 4, 54, 40, 1, b'n'); }
    for k in 0..4 { g.set(5 + k, 53 - k, b'w'); g.set(42 - k, 53 - k, b'w'); }
    // stone footing
    masonry(&mut g, 3, 55, 42, 5, (b'X', b'z'), (3, 6));
    // roof: ridge narrow at the top, wide eaves at the bottom, a lit ridge beam and a deep line of shade under it
    shingles(&mut g, 5, 24, &|y| { let half = 13 + (y - 5) * 10 / 19; (24 - half, 23 + half) }, RED);
    rect(&mut g, 10, 4, 28, 1, b'_');
    rect(&mut g, 1, 25, 46, 1, b'(');
    rect(&mut g, 2, 26, 44, 1, b'e');
    // chimney, with a cap and its shade on the tiles
    rect(&mut g, 38, 6, 1, 7, b'K');
    masonry(&mut g, 33, 1, 5, 12, (b'x', b'z'), (3, 4));
    rect(&mut g, 32, 0, 7, 2, b'X');
    rect(&mut g, 32, 0, 7, 1, b'v');
    // dormer (level 2+): a small gable with a window in the roof
    if lvl >= 2 {
        rect(&mut g, 19, 10, 10, 8, b'W');
        rect(&mut g, 28, 10, 1, 8, b'{');
        for y in 5..11 {
            let half = y - 5;
            rect(&mut g, 24 - half, y, 2 * half, 1, b'W');
            for (k, c) in [(0, b'_'), (1, b'i'), (2, b'K')] { g.set(23 - half - k, y, c); g.set(24 + half + k, y, c); }
        }
        window(&mut g, 22, 12, 4, 4, false);
        rect(&mut g, 18, 17, 12, 1, b'(');
        rect(&mut g, 18, 18, 12, 1, b'K');
    }
    // door: planks with iron bands, rounded at the top, a knob, a doorstep
    rect(&mut g, 18, 31, 12, 26, b'n');
    planks(&mut g, 19, 32, 10, 24, 3, *b"4wt");
    for (x, y) in [(19, 32), (28, 32)] { g.set(x, y, b'n'); }
    for y in [36, 51] { rect(&mut g, 19, y, 6, 1, b'z'); }
    rect(&mut g, 27, 44, 1, 2, b'y');
    rect(&mut g, 18, 56, 12, 1, b'v');
    rect(&mut g, 17, 57, 14, 2, b'x');
    rect(&mut g, 17, 59, 14, 1, b'X');
    // windows with flower boxes, shutters from level 1
    for x in [9, 33] {
        window(&mut g, x, 36, 6, 10, true);
        if lvl >= 1 { for sx in [x - 3, x + 7] { for j in 0..12 { rect(&mut g, sx, 35 + j, 2, 1, if j % 3 == 2 { b'N' } else { b'B' }); } } }
    }
    // porch (level 1+): a gable over the door on two posts, planked inside, edged with pale timber
    if lvl >= 1 {
        for y in 20..30 {
            let half = (y - 20) + 1;
            for x in 24 - half..24 + half { g.set(x, y, if (24 - x).abs() % 3 == 0 { b'n' } else { b'w' }); }
            for (k, c) in [(0, b'('), (1, b'('), (2, b'j'), (3, b'K')] { g.set(24 - half - k, y, c); g.set(23 + half + k, y, c); }
        }
        g.set(23, 26, b'y'); g.set(24, 26, b'y');
        rect(&mut g, 14, 30, 20, 1, b'e');
        for x in [15, 32] { rect(&mut g, x, 30, 1, 27, b'6'); rect(&mut g, x + 1, 30, 1, 27, b'n'); }
    }
    if lvl >= 3 {
        // a hanging lamp beside the door
        rect(&mut g, 30, 36, 2, 3, b'y');
        g.set(30, 35, b'z'); g.set(31, 35, b'z');
    }
    if lvl >= 2 { ivy(&mut g, 43, 13, 57, 2, 3); ivy(&mut g, 39, 50, 57, 1, 6); }
    g.outline(b'o');
    tufts(&mut g, 1, 47, (15, 33), 4);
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
        for x in l..=r {
            let r2 = h((x / 4) as u32, 6, 12) % 3;
            let worn = h(x as u32, y as u32 / 4, 13).is_multiple_of(9);
            g.set(x, y, if x % 4 == 3 { b'K' } else if worn || r2 == 0 { b'k' } else if r2 == 1 && y % 9 > 2 { b'c' } else { b'b' });
        }
    }
    // roof band along the top edge (snow lies here), white trim under it
    for y in 2..20 {
        let (l, r) = span(y);
        for k in 0..3 { g.set(l + k, y, if k == 2 { b'q' } else { b'(' }); g.set(r - k, y, if k == 2 { b'q' } else { b'(' }); }
    }
    for x in span(2).0..=span(2).1 { g.set(x, 2, b')'); g.set(x, 3, b'('); g.set(x, 4, b'q'); }
    rect(&mut g, 3, 20, 42, 1, b'q');
    rect(&mut g, 4, 21, 40, 1, b'e');
    for x in [3, 44] { rect(&mut g, x, 20, 1, 26, b'q'); }
    // hay loft with straw peeking out
    rect(&mut g, 20, 11, 8, 8, b'q');
    rect(&mut g, 21, 12, 6, 6, b'e');
    rect(&mut g, 21, 16, 6, 2, b'H');
    g.set(22, 15, b'h'); g.set(25, 15, b'H');
    // double doors with white X braces
    rect(&mut g, 14, 22, 20, 24, b'q');
    for (x0, x1) in [(15, 23), (24, 32)] {
        planks(&mut g, x0, 23, x1 - x0 + 1, 23, 3, *b"cbK");
        for k in 0..23 {
            let f = k * (x1 - x0) / 22;
            g.set(x0 + f, 23 + k, b'q');
            g.set(x1 - f, 23 + k, b'q');
        }
    }
    rect(&mut g, 23, 23, 2, 23, b'q');
    // footing
    masonry(&mut g, 2, 45, 12, 3, (b'X', b'z'), (3, 5));
    masonry(&mut g, 34, 45, 12, 3, (b'X', b'z'), (3, 5));
    rect(&mut g, 14, 46, 20, 2, b'4');
    // a lamp beside the doors, hay by the wall
    rect(&mut g, 9, 26, 2, 3, b'y');
    rect(&mut g, 8, 25, 4, 1, b'z');
    for (y, x0, x1) in [(42, 38, 42), (43, 37, 43), (44, 36, 44), (45, 36, 45), (46, 35, 45), (47, 35, 45)] {
        for x in x0..x1 { g.set(x, y, b"HhHy"[(h(x as u32, y as u32, 3) % 4) as usize]); }
    }
    g.outline(b'o');
    tufts(&mut g, 1, 47, (13, 46), 9);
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
        let top = 24 + (h(i as u32, 3, 11) % 4) as i32;
        for y in top..32 { g.set(x, y, if (x + y) % 3 == 0 { b'G' } else { b'g' }); }
        if h(i as u32, 5, 11).is_multiple_of(5) { g.set(x, top + 1, b'O'); }
        if h(i as u32, 6, 11).is_multiple_of(7) { g.set(x, top, b'l'); }
    }
    for k in 0..6 { g.set(6 + k, 16 + k, b'A'); g.set(30 + k, 16 + k, b'A'); }
    for x in (2..47).step_by(6) { rect(&mut g, x, 15, 1, 17, b'v'); }
    rect(&mut g, 2, 22, 44, 1, b'v');
    // door
    rect(&mut g, 19, 15, 10, 17, b'v');
    rect(&mut g, 20, 16, 8, 16, b'A');
    rect(&mut g, 23, 16, 2, 16, b'v');
    // brick base
    masonry(&mut g, 2, 32, 44, 8, (b'k', b'K'), (2, 4));
    rect(&mut g, 19, 32, 10, 8, b'v');
    rect(&mut g, 20, 32, 8, 8, b'4');
    g.outline(b'o');
    tufts(&mut g, 1, 47, (18, 30), 5);
    g.rows()
}

/// Wooden hen house on its 2x2 footprint, 32x32: plank walls, shingled roof, a pop hole with a ramp.
pub fn coop() -> Vec<String> {
    let mut g = Grid::new(32, 32, b'.');
    for y in 14..29 { for x in 3..29 {
        let c = h((x + y / 3 * 5) as u32 / 9, (y - 14) as u32 / 3, 31) % 3;
        g.set(x, y, if (y - 14) % 3 == 2 || y < 16 { b'n' } else if c == 0 { b'6' } else if c == 1 { b'4' } else { b'w' });
    } }
    rect(&mut g, 3, 14, 1, 15, b'n'); rect(&mut g, 28, 14, 1, 15, b'n');
    shingles(&mut g, 3, 14, &|y| { let half = 4 + (y - 3) * 12 / 11; (16 - half, 15 + half) }, WOOD);
    rect(&mut g, 12, 2, 8, 1, b'}');
    // round window with straw (the nests)
    rect(&mut g, 6, 18, 4, 3, b'e');
    rect(&mut g, 6, 20, 4, 1, b'H');
    // pop hole, ramp with slats
    rect(&mut g, 13, 18, 8, 11, b'n');
    rect(&mut g, 14, 19, 6, 10, b'e');
    for k in 0..4 { rect(&mut g, 19 + k * 2, 28 + k / 2, 2, 1, b't'); }
    rect(&mut g, 19, 29, 8, 1, b'n');
    // legs
    for x in [4, 27] { rect(&mut g, x, 29, 1, 3, b'n'); }
    g.outline(b'o');
    tufts(&mut g, 2, 30, (18, 28), 7);
    g.rows()
}

/// Windmill tower on its 2x2 footprint, 32x56 (it rises well above). The sails are drawn turning by the renderer.
pub fn windmill() -> Vec<String> {
    let mut g = Grid::new(32, 56, b'.');
    // tapered whitewashed tower, shaded on the right
    for y in 14..54 {
        let half = 7 + (y - 14) * 5 / 40;
        for x in 16 - half..16 + half { {
            let row = (y - 14) / 4;
            let stone = h(((x + row % 2 * 3) / 6) as u32, row as u32, 19) % 5;
            let seam = (y - 14) % 4 == 3 && stone < 3 || (x + row % 2 * 3) % 6 == 0 && stone == 1;
            g.set(x, y, if x >= 16 + half - 2 { b'}' } else if x >= 16 + half - 5 || seam { b'{' } else if stone == 4 { b'v' } else { b'W' });
        } }
    }
    // cap: a rounded wooden roof
    for y in 3..15 {
        let half = [3, 5, 7, 8, 9, 9, 10, 10, 10, 10, 10, 10][(y - 3) as usize];
        for x in 16 - half..16 + half { g.set(x, y, if x > 16 + half - 4 || y % 3 == 2 { b')' } else if x < 16 - half / 3 && y % 3 == 1 { b'}' } else { b'(' }); }
    }
    rect(&mut g, 5, 14, 22, 1, b'n');
    // door and window
    window(&mut g, 14, 19, 4, 5, false);
    masonry(&mut g, 4, 51, 24, 5, (b'X', b'z'), (3, 5));
    rect(&mut g, 11, 31, 10, 25, b'n');
    planks(&mut g, 12, 32, 8, 24, 3, *b"4wt");
    for y in [36, 50] { rect(&mut g, 12, y, 5, 1, b'z'); }
    rect(&mut g, 18, 44, 1, 2, b'y');
    ivy(&mut g, 24, 34, 53, 2, 5);
    g.outline(b'o');
    tufts(&mut g, 3, 29, (10, 22), 6);
    // the hub the sails turn on
    rect(&mut g, 15, 12, 3, 3, b'n');
    g.rows()
}

/// Market stall on its 2x1 footprint, 32x32: striped awning, a counter of crates with produce.
pub fn market() -> Vec<String> {
    let mut g = Grid::new(32, 32, b'.');
    for x in [3, 28] { rect(&mut g, x, 8, 2, 24, b'n'); }
    // awning: red and white stripes, scalloped hem
    for y in 3..12 { for x in 1..31 {
        let red = (x / 4) % 2 == 0;
        g.set(x, y, if y > 9 { if red { b'k' } else { b'v' } } else if red { b'c' } else { b'q' });
    } }
    for x in 1..31 { if (x % 4) < 2 { g.set(x, 12, if (x / 4) % 2 == 0 { b'b' } else { b'q' }); } }
    // the shade under it, a shelf at the back
    rect(&mut g, 5, 13, 23, 8, b'e');
    rect(&mut g, 5, 14, 23, 1, b'n');
    // counter
    planks(&mut g, 2, 21, 28, 10, 5, *b"4wn");
    rect(&mut g, 1, 20, 30, 1, b'H');
    rect(&mut g, 1, 21, 30, 1, b'n');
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
    shingles(&mut g, 1, 6, &|y| (7 - (y - 1), 8 + (y - 1)), WOOD);
    for x in [2, 13] { rect(&mut g, x, 7, 1, 8, b'n'); }
    rect(&mut g, 7, 7, 1, 5, b'H');
    rect(&mut g, 6, 11, 3, 3, b'w'); g.set(6, 11, b'n'); g.set(8, 11, b'n');
    // stone ring with dark water inside
    masonry(&mut g, 1, 15, 14, 8, (b'x', b'X'), (3, 4));
    rect(&mut g, 2, 14, 12, 2, b'N');
    rect(&mut g, 1, 15, 14, 1, b'v');
    g.outline(b'o');
    tufts(&mut g, 0, 16, (0, 0), 8);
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

    /// Doors are made for those who use them: people (about 24 px without a hat), the cow, the hens; the picture is
    /// open there down to the doorstep, not cut off by the frame above.
    #[test]
    fn everyone_fits_through_their_door() {
        let people = crate::render::FOOT as i32;
        for i in (0..HOUSE_LEVELS).chain([GREENHOUSE, WINDMILL]) {
            let (_, y, w, h) = door(i).unwrap();
            assert!(h >= people && w >= 8, "nobody fits through the door of building {i}: {w}x{h}");
            assert!(y + h >= all_heights()[i] as i32 - 4, "the door of building {i} hangs in the air");
        }
        assert!(door(BARN).unwrap().3 >= 19 && door(COOP).unwrap().3 >= 10);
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
