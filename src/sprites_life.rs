//! Tools in hand, village houses and signpost, Wren's umbrella and the small HUD icons (people: sprites_folk.rs,
//! animals: sprites_animal.rs). Same char grids and palette as the rest; render-only.

use crate::sprites_gen::Grid;

fn grid(rows: &[&str]) -> Vec<String> { rows.iter().map(|r| r.to_string()).collect() }

/// Swaps palette chars (`from[i]` -> `to[i]`) in a picture.
fn recolor(rows: &[String], from: &[u8], to: &[u8]) -> Vec<String> {
    rows.iter().map(|r| r.bytes().map(|c| from.iter().position(|f| *f == c).map_or(c, |i| to[i]) as char).collect()).collect()
}

// ---- tools: drawn turning round the grip, which sits at (3, 13) ----

/// Tools in sheet order.
pub const HOE: usize = 0;
pub const AXE: usize = 1;
pub const PICK: usize = 2;
pub const ROD: usize = 3;
pub const SEEDS: usize = 4;
pub const BASKET: usize = 5;
pub const HAMMER: usize = 6;
pub const CAN: usize = 7;
pub const TOOLS: usize = 8;
/// Where the hand holds each tool, px from the picture's top-left.
pub const GRIP: (f32, f32) = (3.0, 13.0);

pub fn tool(i: usize) -> Vec<String> {
    let rows: [&str; 16] = match i {
        HOE => [
            "................", "................", "........oooooo..", "........oxxxxzo.",
            "........ooooxzo.", "..........oxo...", ".........ono....", "........ono.....",
            ".......ono......", "......ono.......", ".....ono........", "....ono.........",
            "...ono..........", "..ono...........", "..oo............", "................",
        ],
        AXE => [
            "................", "..........ooo...", ".........oxxzo..", "........oxxxzzo.",
            "........oxxnzzo.", "........ooonzo..", "..........ono...", ".........ono....",
            "........ono.....", ".......ono......", "......ono.......", ".....ono........",
            "....ono.........", "...ono..........", "..oo............", "................",
        ],
        PICK => [
            "................", "......oooo......", "....ooxxxxoo....", "...oxzooooxxo...",
            "..oxzo.ono.oxo..", "..ozo..ono..ozo.", "...o..ono....o..", "......ono.......",
            ".....ono........", ".....ono........", "....ono.........", "....ono.........",
            "...ono..........", "...ono..........", "..oo............", "................",
        ],
        ROD => [
            ".............oo.", "............ono.", "...........ono..", "..........ono...",
            ".........ono....", "........ono.....", ".......ono......", "......ono.......",
            ".....ono........", "....ono.........", "...owwo.........", "...owwo.........",
            "...owwo.........", "..onno..........", "..oo............", "................",
        ],
        SEEDS => [
            "................", "................", "................", "................",
            "................", "......ooo.......", ".....oHHHo......", "....oHnnnHo.....",
            "...oHHHHHHHo....", "...oHHhHHhHo....", "...oHhHHhHHo....", "...oHHHhHHHo....",
            "...ohHHHHHho....", "....ohhhhho.....", ".....ooooo......", "................",
        ],
        BASKET => [
            "................", "................", "................", "................",
            ".....oooooo.....", "....on....no....", "...on......no...", "..oOLODOgOLOo...",
            "..owtwtwtwtwo...", "..otwtwtwtwto...", "...owtwtwtwo....", "...otwtwtwto....",
            "....oooooooo....", "................", "................", "................",
        ],
        HAMMER => [
            "................", "................", "................", "........oooooo..",
            ".......oxxxxxzo.", ".......ozzzzzzo.", "........oonoo...", ".........ono....",
            "........ono.....", ".......ono......", "......ono.......", ".....ono........",
            "....ono.........", "...ono..........", "..oo............", "................",
        ],
        _ => [
            "................", "................", "................", "................",
            "................", "......ooooo.....", ".....oBBBBBo.ooo", "..oo.oBBBBBooBo.",
            ".oBBooBNBBBBBo..", "..ooBBBNBBBBBo..", ".....oBBBBBBo...", ".....oBBBBBBo...",
            ".....oNNNNNNo...", "......oooooo....", "................", "................",
        ],
    };
    grid(&rows)
}

/// The red umbrella Wren holds up in the rain; its stick comes down in the middle.
fn umbrella() -> Vec<String> {
    grid(&[
        "................", ".......oo.......", ".....oobboo.....", "...oobcbbbboo...",
        "..obccbbbbbbbo..", ".obccbbbbbbbkbo.", ".obcbbbbbbbbkkbo", "obbbbkbbbbkbbbko",
        "okookkooookkooko", ".o..oo.ww.oo..o.", ".......ww.......", ".......ww.......",
        ".......ww.......", ".......ww.......", ".......ww.......", ".......ww.......",
    ])
}

// ---- the village at the end of the road ----

/// A village cottage, as big as the house: house level 0 with a slate (`[`/`]`) or wooden roof and other wall colours.
pub fn village_house(v: usize) -> Vec<String> {
    let base = crate::sprites_bld::house(if v == 0 { 0 } else { 1 });
    match v {
        0 => recolor(&base, b"_ijK{W", b"x[]zuv"),
        _ => recolor(&base, b"_ijK{", b"}()n{"),
    }
}

/// A signpost by the road, 32x32: a post with a board wide enough for the name the renderer writes on it.
pub fn signpost() -> Vec<String> {
    let mut g = Grid::new(32, 32, b'.');
    for y in 10..31 { g.set(15, y, b'n'); g.set(16, y, b't'); }
    for y in 3..12 { for x in 1..31 { g.set(x, y, if y == 3 || y == 11 { b'w' } else { b'H' }); } }
    for x in 2..30 { g.set(x, 10, b'h'); }
    for x in 13..19 { g.set(x, 30, b'R'); }
    g.outline(b'o');
    g.rows()
}

fn rect(g: &mut Grid, x: i32, y: i32, w: i32, h: i32, c: u8) {
    for j in y..y + h { for i in x..x + w { g.set(i, j, c); } }
}

/// What is left of a wild flower (0) or a flower bed (1) in winter, 16x16: bent brown stalks and seed heads.
fn winter_stalks(bed: bool) -> Vec<String> {
    let mut g = Grid::new(16, 16, b'.');
    let at: &[(i32, i32)] = if bed { &[(1, 6), (4, 5), (7, 6), (10, 5), (13, 6), (2, 13), (5, 12), (8, 13), (11, 12), (14, 13)] } else { &[(4, 9), (6, 7), (11, 12)] };
    for &(x, y) in at {
        g.set(x, y, b'n');
        g.set(x, y + 1, b'R');
        g.set(x, y + 2, b'R');
        g.set(x + 1, y, b'5');
    }
    g.rows()
}

/// The travelling trader's covered cart, 32x32: a patched canvas on hoops, a plank body with goods, two spoked wheels, shafts.
fn cart() -> Vec<String> {
    let mut g = Grid::new(32, 32, b'.');
    for y in 5..18 {
        let half = [5, 7, 9, 10, 10, 11, 11, 11, 11, 11, 11, 11, 11][(y - 5) as usize];
        for x in 14 - half..14 + half {
            g.set(x, y, if x > 14 + half - 4 { b'v' } else if (x - 3) % 6 == 0 { b'}' } else if y < 8 { b'q' } else { b'W' });
        }
    }
    rect(&mut g, 16, 10, 4, 4, b'1');
    rect(&mut g, 2, 17, 24, 1, b'n');
    rect(&mut g, 2, 18, 24, 6, b'4');
    for y in [20, 23] { rect(&mut g, 2, y, 24, 1, b'5'); }
    rect(&mut g, 2, 18, 24, 1, b'6');
    // the shafts rest on the grass in front
    for k in 0..6 { g.set(25 + k, 23 + k, b'n'); g.set(25 + k, 22 + k, b'6'); }
    for cx in [7, 20] {
        for y in -5i32..=4 { for x in -5i32..=4 {
            let d = (2 * x + 1).pow(2) + (2 * y + 1).pow(2);
            if d <= 90 { g.set(cx + x + 1, 26 + y, if d > 50 { b'n' } else if d < 6 { b'y' } else if x == 0 || x == -1 || y == 0 || y == -1 { b'6' } else { b'm' }); }
        } }
    }
    g.outline(b'o');
    g.rows()
}

/// Abe's old boat, keel up in the grass, 32x16.
fn boat() -> Vec<String> {
    let mut g = Grid::new(32, 16, b'.');
    for y in 4..15 {
        let half = [5, 8, 10, 12, 13, 14, 14, 15, 15, 15, 14][(y - 4) as usize];
        for x in 16 - half..16 + half {
            g.set(x, y, if (y - 4) % 3 == 2 { b'm' } else if y < 7 { b'6' } else if x > 16 + half - 5 || y > 11 { b'5' } else { b'4' });
        }
    }
    rect(&mut g, 9, 4, 14, 1, b'(');
    // a plank stove in, moss on the shady side
    rect(&mut g, 20, 8, 4, 2, b'e');
    for (x, y) in [(5, 12), (6, 12), (7, 13), (4, 13), (10, 13)] { g.set(x, y, b'J'); }
    g.outline(b'o');
    g.rows()
}

/// A forgotten washing line, 48x32: two leaning posts, a sagging line, one grey rag.
fn washing() -> Vec<String> {
    let mut g = Grid::new(48, 32, b'.');
    for y in 10..31 { rect(&mut g, 4 - (y - 10) / 12, y, 2, 1, b'4'); rect(&mut g, 42, y, 2, 1, b'5'); }
    rect(&mut g, 2, 10, 5, 1, b'6');
    rect(&mut g, 40, 10, 6, 1, b'6');
    for x in 6..42 { g.set(x, 11 + (x - 6) * (41 - x) / 90, b'}'); }
    for y in 14..23 { rect(&mut g, 20, y, 8 - (y - 14) / 5, 1, if y % 4 == 3 { b'u' } else { b'v' }); }
    g.outline(b'o');
    g.rows()
}

/// Mira's old well, 48x32: a broken ring of mossy stones, a dark mouth, what is left of the frame, brambles either side.
fn old_well() -> Vec<String> {
    let mut g = Grid::new(48, 32, b'.');
    // brambles with a few late berries
    for (cx, cy, r) in [(6, 26, 5), (12, 28, 3), (40, 26, 5), (35, 28, 3)] {
        for y in -r..=r { for x in -r..=r {
            let lump = crate::sprites_gen::h((cx + x) as u32, (cy + y) as u32, 77) % 6;
            if x * x + y * y <= r * r + 1 && cy + y < 31 {
                g.set(cx + x, cy + y, if lump == 0 { b'3' } else if y < 0 && lump < 3 { b'8' } else if y > 1 { b'%' } else { b'G' });
            }
        } }
    }
    // the frame: one post whole, one snapped, the beam hanging
    rect(&mut g, 16, 6, 2, 16, b'5');
    rect(&mut g, 30, 13, 2, 9, b'5');
    g.set(30, 12, b'5');
    for k in 0..12 { rect(&mut g, 15 + k, 6 + k / 4, 1, 2, b'4'); }
    // the ring of stones
    for y in 18..30 {
        let half = if y < 20 { 7 + y - 18 } else { 9 };
        for x in 24 - half..24 + half {
            let row = (y - 18) / 3;
            let seam = (y - 18) % 3 == 2 || (x + row % 2 * 3) % 6 == 0;
            g.set(x, y, if seam { b'z' } else if x > 29 { b'X' } else { b'x' });
        }
    }
    for (y, half) in [(18, 5), (19, 6), (20, 7), (21, 6)] { rect(&mut g, 24 - half, y, 2 * half, 1, b'e'); }
    for (x, y) in [(16, 24), (17, 24), (18, 25), (16, 25), (27, 27), (28, 27), (29, 28), (20, 23)] { g.set(x, y, b'J'); }
    rect(&mut g, 29, 18, 4, 2, b'.');
    g.outline(b'o');
    g.rows()
}

// ---- HUD icons, drawn small next to the counts ----

pub const ICON_SEED: usize = 0;
pub const ICON_CARROT: usize = 1;
pub const ICON_POTATO: usize = 2;
pub const ICON_FISH: usize = 3;
pub const ICON_HONEY: usize = 4;
pub const ICON_MEAL: usize = 5;
pub const ICON_COIN: usize = 6;
pub const ICON_HOUSE: usize = 7;
pub const ICON_BASKET: usize = 8;
pub const ICON_ROT: usize = 9;
pub const ICON_FIELD: usize = 10;
pub const ICON_WOOD: usize = 11;
pub const ICON_STONE: usize = 12;
pub const ICON_WHEAT: usize = 13;
pub const ICON_PUMPKIN: usize = 14;
pub const ICON_CRAFT: usize = 15;
pub const ICONS: usize = 16;

pub fn icon(i: usize) -> Vec<String> {
    let rows: [&str; 16] = match i {
        ICON_SEED => tool_rows(SEEDS),
        ICON_CARROT => [
            "................", "..........oo.oo.", ".........oglogo.", "..........ogGo..",
            ".........oooo...", "........oLOOo...", ".......oLOOOo...", "......oLOODOo...",
            ".....oLOOOOo....", "....oLOODOo.....", "...oOOODOo......", "...oOODDo.......",
            "..oODDOo........", "..oDDoo.........", "..ooo...........", "................",
        ],
        ICON_POTATO => [
            "................", "................", "................", "......oooo......",
            "....oohHHhoo....", "...ohHHHHHHho...", "..ohHHhHHHHHho..", "..ohHHHHHhHHHo..",
            "..ohHhHHHHHHho..", "..ohHHHHHhHHho..", "...ohHHHHHHho...", "....oohhhhoo....",
            "......oooo......", "................", "................", "................",
        ],
        ICON_FISH => [
            "................", "................", "................", "................",
            ".......oooo.....", ".....ooAAAAoo.oo", "...ooAAaAAAAAoAo", "..oAAeAAaAAAAAAo",
            "..oAAAAAaAAAAAo.", "...oaaaaaaaaaoAo", ".....ooaaaaoo.oo", ".......oooo.....",
            "................", "................", "................", "................",
        ],
        ICON_HONEY => [
            "................", "................", ".....oooooo.....", ".....onnnno.....",
            "....oooooooo....", "...oyyyyyyyyo...", "...oyLyyyyyyo...", "...oyLoooooyo...",
            "...oyLoHHHoyo...", "...oyyoooooyo...", "...oyyyyyyyyo...", "...oOyyyyyyOo...",
            "....oOOOOOOo....", ".....oooooo.....", "................", "................",
        ],
        ICON_MEAL => [
            "................", "................", ".....o..o..o....", "......o..o..o...",
            ".....o..o..o....", "................", "...oooooooooo...", "..oOLgOODgOLOo..",
            "..oqqqqqqqqqqo..", "...oqqqqqqqqo...", "....oqqqqqqo....", ".....oooooo.....",
            "................", "................", "................", "................",
        ],
        ICON_COIN => [
            "................", "................", "................", ".....oooooo.....",
            "....oyyyyyyo....", "...oyLLyyyyyo...", "..oyLyyOOyyyyo..", "..oyLyOyyyyyyo..",
            "..oyyyyOOyyyyo..", "..oyyyyyyOyyyo..", "..oyyyyOOyyyyo..", "...oyyyyyyyyo...",
            "....oOyyyyOo....", ".....oooooo.....", "................", "................",
        ],
        ICON_HOUSE => [
            "................", "................", ".......oo.......", "......oiio..oo..",
            ".....oiijjo.oxo.", "....oiijjjjooxo.", "...oiijjjjjjoxo.", "..oiijjjjjjjjoo.",
            ".oKKKKKKKKKKKKo.", "..oWWWWWWWWWWo..", "..oWVVWWnnWVVo..", "..oWVVWWnnWVVo..",
            "..oWWWWWnnWWWo..", "..oooooooooooo..", "................", "................",
        ],
        ICON_BASKET => tool_rows(BASKET),
        ICON_PUMPKIN => [
            "................", "......oo........", ".....oGo..oo....", "...oo.oGooglo...", "..oglooooGgoo...",
            "..ooooLOOoOLoo..", ".oOLOOOLOOOOLOo.", ".oOLOODOLOODOOo.", "oOLOODOLOODOOOOo",
            "oOOOODOOOODOODDo", ".oDOODDOODDODDo.", "..ooDDDDDDDDoo..", "....oooooooo....",
            "................", "................", "................",
        ],
        ICON_CRAFT => [
            "................", "................", "...........oo...", "..........o6o...",
            ".........o6o....", "........o6o.....", ".......o6o......", "..oooooo4oooooo.",
            "..o6666464666o..", "..o4444444444o..", "...o54444445o...", "....o554455o....",
            ".....oooooo.....", "................", "................", "................",
        ],
        ICON_WHEAT => [
            "................", "....o..o..o.....", "...oyooyooyo....", "...oHyoHyoHyo...",
            "....oHooHooHo...", ".....oh.h.ho....", "......ohhho.....", ".....oyyyyyo....",
            "......ohhho.....", ".....oh.h.ho....", "....oh..h..ho...", "....oo..o..oo...",
            "................", "................", "................", "................",
        ],
        ICON_ROT => [
            "................", "................", "........oo......", ".......oRYo.....",
            "....oo.oRRo.oo..", "...oTRooRooTRo..", "....oTRoRoRTo...", ".....ooRRRoo....",
            ".......oRo......", "......o545o.....", ".....o54545o....", "....oooooooo....",
            "................", "................", "................", "................",
        ],
        ICON_FIELD => [
            "................", "................", "................", "...oooooooooo...",
            "..o4444444444o..", "..o5656565656o..", "..o4444444444o..", "..o5656565656o..",
            "..o4444444444o..", "..o5656565656o..", "..o4444444444o..", "...oooooooooo...",
            "................", "................", "................", "................",
        ],
        ICON_WOOD => [
            "................", "................", "................", "................",
            "...oooooooooo...", "..owwwwwwwwwRo..", ".otwwtwwwwwRtRo.", ".owwwwwwtwwRRRo.",
            ".owtwwwwwwwRtRo.", "..ownnnnnnnnRo..", "...oooooooooo...", "................",
            "................", "................", "................", "................",
        ],
        _ => [
            "................", "................", "................", "................",
            "......oooo......", "....ooxxxXoo....", "...oxxxxxXXXo...", "..oxxxXxxXXXzo..",
            "..oxxXXXXXXzzo..", ".oXxXXXXXXzzzzo.", ".oXXXXXzzzzzzzo.", "..oooooooooooo..",
            "................", "................", "................", "................",
        ],
    };
    grid(&rows)
}

fn tool_rows(i: usize) -> [&'static str; 16] {
    match i {
        SEEDS => [
            "................", "................", "................", "......ooo.......",
            ".....oHHHo......", "....oHnnnHo.....", "...oHHHHHHHo....", "...oHHhHHhHo....",
            "...oHhHHhHHo....", "...oHHHhHHHo....", "...oHHHHHHHo....", "...ohHHHHHho....",
            "....ohhhhho.....", ".....ooooo......", "................", "................",
        ],
        _ => [
            "................", "................", "................", "................",
            ".....oooooo.....", "....on....no....", "...on......no...", "..oOLODOgOLOo...",
            "..owtwtwtwtwo...", "..otwtwtwtwto...", "...owtwtwtwo....", "...otwtwtwto....",
            "....oooooooo....", "................", "................", "................",
        ],
    }
}

/// Split logs stacked with their cut ends to us: five below, four, then three.
fn logs() -> Vec<String> {
    let mut g = Grid::new(32, 24, b'.');
    for (row, many) in [(0, 5), (1, 4), (2, 3)] {
        for k in 0..many {
            let (cx, cy) = (4 + row * 3 + k * 6, 20 - row * 5);
            for y in -3..=3i32 { for x in -3..=3i32 {
                let d = x * x + y * y;
                if d > 10 { continue; }
                // bark round the rim, darker below; pale wood with a ring or two
                g.set(cx + x, cy + y, if d > 6 { if y > 0 { b'n' } else { b'4' } } else if d == 0 || (row + k) % 3 == 0 && d == 4 { b'6' } else if x + y < 1 { b'H' } else { b'h' });
            } }
        }
    }
    g.outline(b'o');
    g.rows()
}

/// The chopping block, a wide stump, with a log stood on it.
fn block() -> Vec<String> {
    let mut g = Grid::new(16, 20, b'.');
    for y in 11..19 { for x in 2..14 { g.set(x, y, if x < 5 { b'4' } else if x > 10 || (x + y / 3) % 4 == 0 { b'n' } else { b'5' }); } }
    for (y, half) in [(10, 5), (11, 6), (12, 5)] { rect(&mut g, 8 - half, y, 2 * half, 1, if y == 12 { b'h' } else { b'H' }); }
    rect(&mut g, 6, 4, 4, 7, b'4');
    rect(&mut g, 9, 4, 1, 7, b'n');
    rect(&mut g, 6, 3, 4, 2, b'H');
    g.outline(b'o');
    g.rows()
}

// ---- sheet ----

/// Offsets of each group in `all()`.
pub const TOOL: usize = 0;
pub const VHOUSE: usize = TOOL + TOOLS;
pub const SIGN: usize = VHOUSE + 2;
pub const ICON: usize = SIGN + 1;
pub const UMBRELLA: usize = ICON + ICONS;
/// The wild flower and the flower bed in winter, then the cart, the boat, the washing line and the old well.
pub const WINTER_FLOWER: usize = UMBRELLA + 1;
pub const WINTER_BED: usize = WINTER_FLOWER + 1;
pub const CART: usize = WINTER_BED + 1;
pub const BOAT: usize = CART + 1;
pub const WASHING: usize = BOAT + 1;
pub const OLD_WELL: usize = WASHING + 1;
/// The woodcutter's stacked logs (two tiles wide) and the chopping block with a log on it.
pub const LOGS: usize = OLD_WELL + 1;
pub const BLOCK: usize = LOGS + 1;
pub const COUNT: usize = BLOCK + 1;

pub fn all() -> Vec<Vec<String>> {
    let mut v: Vec<Vec<String>> = (0..TOOLS).map(tool).collect();
    v.push(village_house(0));
    v.push(village_house(1));
    v.push(signpost());
    v.extend((0..ICONS).map(icon));
    v.push(umbrella());
    v.extend([winter_stalks(false), winter_stalks(true), cart(), boat(), washing(), old_well(), logs(), block()]);
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sprites::PALETTE;

    #[test]
    fn life_pictures_are_whole_tiles_wide_and_use_the_palette() {
        let all = all();
        assert_eq!(all.len(), COUNT);
        for (i, s) in all.iter().enumerate() {
            let w = s[0].len();
            assert!(w % 16 == 0 && !s.is_empty(), "picture {i} is {w} px wide");
            for row in s {
                assert_eq!(row.len(), w, "picture {i} has ragged rows: {row}");
                for c in row.bytes().filter(|c| *c != b'.') {
                    assert!(PALETTE.iter().any(|(k, _)| *k == c), "picture {i}: '{}' is not in the palette", c as char);
                }
            }
        }
    }

    /// Writes every picture to /tmp/life_*.ppm for a look.
    #[test]
    #[ignore]
    fn dump_life() {
        for (i, s) in all().iter().enumerate() {
            let (w, h) = (s[0].len(), s.len());
            let mut out = format!("P3 {w} {h} 255\n");
            for row in s { for c in row.bytes() {
                let [r, g, b, a] = crate::sprites::season_color(c, 1);
                let (r, g, b) = if a == 0 { (255, 0, 255) } else { (r, g, b) };
                out += &format!("{r} {g} {b} ");
            } }
            std::fs::write(format!("/tmp/life_{i}.ppm"), out).unwrap();
        }
    }
}
