//! The animals: the dog, the hens, the cow and the wild ones, drawn to go with the tall people of `sprites_folk.rs`.
//! All face right (the renderer mirrors them). Looks only.

use crate::sprites_gen::Grid;

/// Biscuit standing.
const DOG: [&str; 12] = [
    ".........oo.....", "..oo....owhoo...", ".oHo...owwhhho..", ".oho...owwhehho.", ".ohhooooowhhhHeo",
    "..ohHHHHHhbboHo.", "..ohhhhhhhhbo...", "..ohhhhhhhHHo...", "..ohhwoowhhHo...", "..ohowo.ohowo...",
    "..ohowo.ohowo...", "..oo.oo.oo.oo...",
];
const DOG_RUN_A: [&str; 12] = [
    ".........oo.....", "..oo....owhoo...", ".oHo...owwhhho..", ".oho...owwhehho.", ".ohhooooowhhhHeo",
    "..ohHHHHHhbboHo.", "..ohhhhhhhhbo...", "..ohhhhhhhHHo...", ".ohhhoo..ohhHo..", "ohwo......ohwho.",
    "ooo........ooo..", "................",
];
const DOG_RUN_B: [&str; 12] = [
    ".........oo.....", "..oo....owhoo...", ".oHo...owwhhho..", ".oho...owwhehho.", ".ohhooooowhhhHeo",
    "..ohHHHHHhbboHo.", "..ohhhhhhhhbo...", "..ohhhhhhhHHo...", "..ohhhoohhhho...", "...ohwoohwo.....",
    "...oohoohoo.....", "................",
];
const DOG_SIT: [&str; 13] = [
    ".........oo.....", "........owhoo...", ".......owwhhho..", ".......owwhehho.", ".......owwhhhHeo",
    "........ohhhoHo.", ".......obbbbho..", "......ohhhHHo...", ".....ohhhhHHo...", "..o.ohhhhhhHo...",
    ".ohoohhwhhhho...", "..ohhhhwohoho...", "...ooooooooo....",
];
const DOG_WAG: [&str; 13] = [
    ".........oo.....", "........owhoo...", ".......owwhhho..", ".......owwhehho.", ".......owwhhhHeo",
    "........ohhhoHo.", ".......obbbbho..", "......ohhhHHo...", "..o..ohhhhHHo...", ".ohoohhhhhhHo...",
    "..ohohhwhhhho...", "..ohhhhwohoho...", "...ooooooooo....",
];
/// A hen, white.
const HEN: [&str; 10] = [
    ".........obo....", "........oqqbo...", ".oo.....oqeqyo..", "oqqo...oqqqbo...", "oqxqoooqqqqo....",
    ".oqqqqqqqqqo....", ".oqqxxxxqqqo....", "..oqqxxqqqo.....", "...ooyooyo......", ".....yy.yy......",
];
const HEN_PECK: [&str; 8] = [
    ".oo.............", "oqqoo...........", "oqxqqoooo.......", ".oqqqqqqqoo.....", ".oqqxxxqqqqoo...",
    "..oqqxxqqooqqbo.", "...ooyooyooqeqo.", ".....yy.yy..yoo.",
];
const RABBIT: [&str; 10] = [
    "........oo.oo...", ".......ovoovo...", ".......ovoovo...", ".......ovvvvo...", "...oooovvvevvo..",
    "..ovvvvvvvvvpo..", ".oZvuvvvvvvvo...", ".oZvvuvvvvvo....", "..ovuuvvouvo....", "..ooooooooo.....",
];
const RABBIT_HOP: [&str; 10] = [
    "........oo.oo...", ".......ovoovo...", ".......ovoovo...", ".......ovvvvo...", "...oooovvvevvo..",
    "..ovvvvvvvvvpo..", ".oZvuvvvvvvvo...", ".oZvvuvvvvvo....", "..ovvo...ovvo...", ".ovoo.....ooo...",
];
const DUCK: [&str; 10] = [
    ".........ooo....", "........oGgGo...", "........oGGeoo..", "........oGGGyyo.", ".oo.....oWWoo...",
    "oqqooooo44qo....", ".oqqqZZqq44qo...", ".oqZZZqqqqqqo...", "..oooooooooo....", "................",
];
const DUCK_B: [&str; 10] = [
    ".........ooo....", "........oGgGo...", "........oGGeoo..", "........oGGGyyo.", ".oo.....oWWoo...",
    "oqqooooo44qo....", ".oqqqZZqq44qo...", ".oqZZZqqqqqqo...", ".aoooooooooo.a..", "..aa......aa....",
];
const FOX: [&str; 10] = [
    "..........oDooDo", "..........oOOOOo", ".oo......oOOeOOo", "oqqoo....oOqqqeo", "oqODDooooOOqqoo.",
    ".oODDOOOOOOOo...", "..ooDOOOOOOqo...", "....oDOOOODqo...", "....omo.oomo....", "....omo..omo....",
];
const FOX_RUN: [&str; 10] = [
    "..........oDooDo", "..........oOOOOo", ".oo......oOOeOOo", "oqqoo....oOqqqeo", "oqODDooooOOqqoo.",
    ".oODDOOOOOOOo...", "..ooDOOOOOOqo...", "...oDDOOOODDo...", "..omo......omo..", "..oo........oo..",
];
/// The cow, 32x24, facing right.
const COW: [&str; 21] = [
    "......................o....o....", "......................oWooWo....", ".....................ooqeeqoo...",
    "....................oeoqeeqoeo..", "...ooooooooooooooooooooqqqqoo...", "..oqqqeeeeqqqqqqeeeqqooqeqeo....",
    ".oqqqeeeeeeqqqqeeeeeqqoqqqqo....", ".oqqqeeeeeeqqqqeeeeeqqorrrro....", ".oqqqqeeeeqqqqqqeeeqqqorrrro....",
    ".oqqqqqqqqqqqqqqqqqqqqqoooo.....", ".oqoqqqqqqeeeqqqqqqqqqqo........", ".oqoqqqqqeeeeeqqqqqqqqo.........",
    ".oeoqqqqqeeeeeqqqqqqqxo.........", "..oxxqqqqqeeeqqqqqqxxo..........", "...oxxxrrrxxxxxxxxxxo...........",
    "...oqqorrroooooooqqqo...........", "...oqqoqqo.....oqqoqqo..........", "...oqqoqqo.....oqqoqqo..........",
    "...oqqoqqo.....oqqoqqo..........", "...oeeoeeo.....oeeoeeo..........", "...ooooooo.....ooooooo..........",
];

/// A picture standing on the bottom of a tile-high (or `h` rows high) grid.
fn stand(rows: &[&str], h: usize) -> Vec<String> {
    let blank = ".".repeat(rows[0].len());
    (rows.len()..h).map(|_| blank.clone()).chain(rows.iter().map(|r| r.to_string())).collect()
}

/// The same animal in another coat: colours swapped for others.
fn coat(rows: Vec<String>, from: &[u8], to: &[u8]) -> Vec<String> {
    rows.iter().map(|r| r.bytes().map(|c| from.iter().position(|f| *f == c).map_or(c, |i| to[i]) as char).collect()).collect()
}

/// The cow with her head down in the grass: the head slides down and forward, the neck slopes after it.
fn cow_grazing() -> Vec<String> {
    let up = stand(&COW, 24);
    let mut g = Grid::new(32, 24, b'.');
    for (y, r) in up.iter().enumerate() { for (x, c) in r.bytes().enumerate() { if x < 22 && !(y < 7 && x > 19) { g.set(x as i32, y as i32, c); } } }
    for (y, to) in [(8, 23), (9, 24), (10, 25), (11, 26), (12, 26), (13, 26), (14, 25)] { for x in 21..to { g.set(x, y, b'q'); } g.set(to, y, b'o'); }
    g.set(21, 7, b'o'); g.set(22, 7, b'o');
    for (y, r) in up[3..13].iter().enumerate() {
        for (x, c) in r.bytes().enumerate().skip(20) { if c != b'.' { g.set(x as i32 + 2, y as i32 + 12, c); } }
    }
    g.rows()
}

/// A deer, 32x32: a slim body with a sunlit back, a pale belly and white spots. Standing, grazing, and running (two frames).
fn deer(frame: usize) -> Vec<String> {
    let mut g = Grid::new(32, 32, b'.');
    let mut dot = |x: i32, y: i32, c: u8| g.set(x, y, c);
    let mut thick = |a: (f32, f32), b: (f32, f32), w: i32, c: u8| {
        for k in 0..=24 { let t = k as f32 / 24.0; for i in 0..w { dot((a.0 + (b.0 - a.0) * t).round() as i32 + i, (a.1 + (b.1 - a.1) * t).round() as i32, c); } }
    };
    // legs: the far pair darker
    let feet: [(f32, f32, f32, f32, u8); 4] = match frame {
        2 => [(8.0, 18.0, 3.0, 26.0, b'4'), (20.0, 18.0, 27.0, 25.0, b'4'), (9.0, 18.0, 5.0, 28.0, b'6'), (19.0, 18.0, 25.0, 27.0, b'6')],
        3 => [(8.0, 18.0, 13.0, 27.0, b'4'), (20.0, 18.0, 16.0, 26.0, b'4'), (9.0, 18.0, 11.0, 28.0, b'6'), (19.0, 18.0, 18.0, 28.0, b'6')],
        _ => [(10.0, 18.0, 10.0, 29.0, b'4'), (18.0, 18.0, 18.0, 29.0, b'4'), (8.0, 18.0, 7.0, 30.0, b'6'), (20.0, 18.0, 20.0, 30.0, b'6')],
    };
    for (x0, y0, x1, y1, c) in feet { thick((x0, y0), (x1, y1), 1, c); }
    // body: rump and chest a little deeper than the waist
    for x in 6..23 {
        let u = (x as f32 - 14.0) / 9.0;
        let (top, bottom) = (12 + (u.abs().powi(5) * 3.0) as i32, 20 - (u.abs().powi(4) * 3.0) as i32 - i32::from((x - 14i32).abs() < 3));
        for y in top..bottom { g.set(x, y, if y == top { b'S' } else if y >= bottom - 2 { b'Z' } else { b'6' }); }
    }
    for (x, y) in [(9, 14), (12, 14), (15, 14), (18, 14), (11, 16), (14, 16), (17, 16)] { g.set(x, y, b'Z'); }
    for (x, y, c) in [(5, 13, b'6'), (4, 14, b'Z'), (5, 14, b'Z'), (4, 15, b'Z')] { g.set(x, y, c); } // tail
    // neck, head, ear and antlers; the head goes down to the grass to graze
    let (hx, hy) = if frame == 1 { (24, 23) } else { (23, 6) };
    let neck = if frame == 1 { ((20.0, 14.0), (23.0, 23.0)) } else { ((19.0, 14.0), (22.0, 7.0)) };
    for k in 0..=24 {
        let t = k as f32 / 24.0;
        let (x, y) = ((neck.0.0 + (neck.1.0 - neck.0.0) * t).round() as i32, (neck.0.1 + (neck.1.1 - neck.0.1) * t).round() as i32);
        for i in 0..3 { g.set(x + i, y, if i == 0 { b'S' } else { b'6' }); }
    }
    for (y, r) in ["SSS..", "66666", "666Z4", ".6ZZ."].iter().enumerate() { for (x, c) in r.bytes().enumerate() { if c != b'.' { g.set(hx + x as i32 - 1, hy + y as i32 - 1, c); } } }
    g.set(hx + 1, hy, b'e');
    for (x, y) in [(-2, -1), (-3, -2)] { g.set(hx + x, hy + y, b'S'); }
    g.outline(b'o');
    for (x, y) in [(0, -2), (0, -3), (-1, -4), (-1, -5), (1, -4), (2, -5), (2, -3), (3, -4)] { g.set(hx + x, hy + y, b'w'); }
    g.rows()
}

/// Pictures in sheet order: the dog standing, running (2), sitting and wagging.
pub const DOG_STAND: usize = 0;
pub const DOG_RUNS: usize = 1;
pub const DOG_SITS: usize = 3;
/// Hens by coat (white, tan): walking, pecking.
pub const HENS: usize = 5;
pub const HEN_COATS: usize = 2;
/// The cow, then grazing.
pub const COWS: usize = HENS + 2 * HEN_COATS;
/// Rabbit: sitting, mid-hop.
pub const RABBITS: usize = COWS + 2;
/// Deer: standing, grazing, running (2).
pub const DEER: usize = RABBITS + 2;
pub const DUCKS: usize = DEER + 4;
pub const FOXES: usize = DUCKS + 2;
#[allow(dead_code)] // the sheet tests check it
pub const COUNT: usize = FOXES + 2;

pub fn all() -> Vec<Vec<String>> {
    let mut v: Vec<Vec<String>> = [&DOG[..], &DOG_RUN_A, &DOG_RUN_B, &DOG_SIT, &DOG_WAG, &HEN, &HEN_PECK].map(|r| stand(r, 16)).to_vec();
    for k in 0..2 { v.push(coat(v[HENS + k].clone(), b"qx", b"64")); }
    v.extend([stand(&COW, 24), cow_grazing(), stand(&RABBIT, 16), stand(&RABBIT_HOP, 16)]);
    v.extend((0..4).map(deer));
    v.extend([&DUCK[..], &DUCK_B, &FOX, &FOX_RUN].map(|r| stand(r, 16)));
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn animals_come_in_sheet_order_on_whole_tiles() {
        let all = all();
        assert_eq!(all.len(), COUNT);
        for (i, s) in all.iter().enumerate() {
            let w = if (COWS..RABBITS).contains(&i) || (DEER..DUCKS).contains(&i) { 32 } else { 16 };
            assert!(s.iter().all(|r| r.len() == w), "picture {i}");
        }
        for (a, b) in [(DOG_STAND, DOG_RUNS), (DOG_RUNS, DOG_RUNS + 1), (DOG_SITS, DOG_SITS + 1), (HENS, HENS + 1), (HENS, HENS + 2), (COWS, COWS + 1), (DEER, DEER + 1), (DEER + 2, DEER + 3)] {
            assert!(all[a] != all[b], "pictures {a} and {b} look the same");
        }
    }
}
