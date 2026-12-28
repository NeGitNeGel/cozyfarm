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

/// A village cottage, 48x48: house level 0 with a slate (`[`/`]`) or wooden roof and other wall colours.
pub fn village_house(v: usize) -> Vec<String> {
    let base = crate::sprites_bld::house(if v == 0 { 0 } else { 1 });
    match v {
        0 => recolor(&base, b"_ijK{W", b"x[]zuv"),
        _ => recolor(&base, b"_ijK{", b"}()n{"),
    }
}

/// A signpost by the road, 16x32: a post with a board (the renderer writes the name on it).
pub fn signpost() -> Vec<String> {
    let mut g = Grid::new(16, 32, b'.');
    for y in 10..31 { g.set(7, y, b'n'); g.set(8, y, b't'); }
    for y in 4..12 { for x in 1..15 { g.set(x, y, if y == 4 || y == 11 { b'w' } else { b'H' }); } }
    for x in 2..14 { g.set(x, 10, b'h'); }
    for x in 5..11 { g.set(x, 30, b'R'); }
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

// ---- sheet ----

/// Offsets of each group in `all()`.
pub const TOOL: usize = 0;
pub const VHOUSE: usize = TOOL + TOOLS;
pub const SIGN: usize = VHOUSE + 2;
pub const ICON: usize = SIGN + 1;
pub const UMBRELLA: usize = ICON + ICONS;
pub const COUNT: usize = UMBRELLA + 1;

pub fn all() -> Vec<Vec<String>> {
    let mut v: Vec<Vec<String>> = (0..TOOLS).map(tool).collect();
    v.push(village_house(0));
    v.push(village_house(1));
    v.push(signpost());
    v.extend((0..ICONS).map(icon));
    v.push(umbrella());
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
