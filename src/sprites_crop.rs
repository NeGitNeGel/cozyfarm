//! Crops made by code, one picture per kind and stage of growth, standing in the soil without a black outline: the
//! deep leaf `%` holds them together. Wheat is taller than its tile and its rows close into one field.

use crate::sprites_gen::{h, Grid, SWAYS};

/// Pictures per kind (in `sim::CropKind` order): young, grown, ripe, left standing too long.
pub const STAGES: usize = 4;
pub const YOUNG: usize = 0;
pub const GROWN: usize = 1;
pub const RIPE: usize = 2;
pub const WILTED: usize = 3;
const KINDS: usize = 4;
/// After the stages: seeds just sown, sprouts, then grown and ripe wheat leaning in the wind (`SWAYS` each).
pub const SEEDS: usize = KINDS * STAGES;
pub const SPROUTS: usize = SEEDS + 1;
pub const WHEAT_SWAY: usize = SPROUTS + 1;
pub const COUNT: usize = WHEAT_SWAY + 2 * SWAYS.len();

pub fn all() -> Vec<Vec<String>> {
    let mut v = Vec::with_capacity(COUNT);
    for stage in 0..STAGES { v.push(carrots(stage)); }
    for stage in 0..STAGES { v.push(potatoes(stage)); }
    for stage in 0..STAGES { v.push(wheat(stage)); }
    for stage in 0..STAGES { v.push(pumpkin(stage)); }
    v.push(seeds());
    v.push(sprouts());
    for stage in [GROWN, RIPE] { let w = wheat(stage); for lean in SWAYS { v.push(bend(&w, lean)); } }
    v
}

/// Stalks bent `lean` px at the top, the foot still; what leaves one side of the tile is the neighbour's to draw, so the
/// field stays closed.
fn bend(rows: &[String], lean: i32) -> Vec<String> {
    let n = rows.len() as f32;
    rows.iter().enumerate().map(|(y, r)| {
        let by = (lean as f32 * (1.0 - y as f32 / n * 1.3).max(0.0)).round() as i32;
        let b = r.as_bytes();
        (0..16).map(|x| b[(x - by).rem_euclid(16) as usize] as char).collect()
    }).collect()
}

/// Lays small pictures (rows of palette chars) at places on a tile.
fn stamp(g: &mut Grid, x: i32, y: i32, rows: &[&str]) {
    for (j, r) in rows.iter().enumerate() { for (i, c) in r.bytes().enumerate() { if c != b'.' { g.set(x + i as i32, y + j as i32, c); } } }
}

/// Swaps palette chars (`from[i]` -> `to[i]`).
fn dye(g: &mut Grid, from: &[u8], to: &[u8]) {
    for c in g.px.iter_mut() { if let Some(i) = from.iter().position(|f| f == c) { *c = to[i]; } }
}

fn seeds() -> Vec<String> {
    let mut g = Grid::new(16, 16, b'.');
    for (x, y) in [(1, 3), (9, 3), (4, 10), (11, 11)] { stamp(&mut g, x, y, &[".666.", "6H46h", "m555m"]); }
    g.rows()
}

fn sprouts() -> Vec<String> {
    let mut g = Grid::new(16, 16, b'.');
    for (x, y) in [(1, 2), (9, 3), (3, 10), (11, 10)] { stamp(&mut g, x, y, &["l..l", "gllg", ".gg.", "mmmm"]); }
    g.rows()
}

fn carrots(stage: usize) -> Vec<String> {
    let mut g = Grid::new(16, 16, b'.');
    let plant: &[&str] = match stage {
        YOUNG => &["l.l.l", ".gll.", "..g..", ".mmm."],
        GROWN => &["l.l..l", ".lgl.l", "l.glgg", ".gGgG.", "..GG..", ".mmmm."],
        _ => &["l..l.l", ".lgl.l", "llgglg", ".gGgG.", ".%LO%.", ".mODm."],
    };
    let drop = 6 - plant.len() as i32;
    for (x, y) in [(1, 1), (9, 2), (1, 9), (9, 10)] { stamp(&mut g, x, y + drop, plant); }
    if stage == WILTED { dye(&mut g, b"lgG%LO", b"YThRhD"); }
    g.rows()
}

fn potatoes(stage: usize) -> Vec<String> {
    let mut g = Grid::new(16, 16, b'.');
    if stage == YOUNG {
        for (x, y) in [(1, 3), (9, 9)] { stamp(&mut g, x, y, &["..ll..", ".lggl.", "lgGGgg", ".%GG%.", ".mmmm."]); }
    } else {
        stamp(&mut g, 1, 1, &[
            "....lll.......", "..llgglll.ll..", ".lggGllggllgg.", "llgGGggGGlggGl", "lgG%ggllgGGG%g", "%Gg%lggglg%Ggg",
            ".%GgGggGGgGG%.", "..%%G%GG%G%%..", "...m%%mm%%m...",
        ]);
        if stage == GROWN { for (x, y) in [(4, 2), (10, 3), (7, 5)] { stamp(&mut g, x, y, &[".q.", "qyq", ".q."]); } } else {
            for (x, y) in [(0, 10), (5, 11), (10, 10)] { stamp(&mut g, x, y, &[".HH..", "HHHhh", "hHhhn", ".nnn."]); }
        }
    }
    if stage == WILTED { dye(&mut g, b"lgG%", b"YThR"); }
    g.rows()
}

fn wheat(stage: usize) -> Vec<String> {
    let tall = [16, 20, 24, 24][stage];
    let mut g = Grid::new(16, tall, b'.');
    let base = tall as i32 - 1;
    // stalk by stalk from the back row to the front, so ears overlap stalks behind them
    for row in 0..if stage == YOUNG { 2 } else { 4 } {
        for x in 0..16 {
            let r = h(x as u32, row as u32, 21);
            if stage == YOUNG { if (x + row * 2) % 4 == 0 {
                let y = base - 1 - (1 - row) * 6;
                for d in 0..4 { g.set(x, y - d, b"Gggl"[d as usize]); }
                g.set(x + 1, y - 3 - (r % 2) as i32, b'l'); g.set(x + 1, y - 1, b'g'); g.set(x, y + 1, b'm');
            } continue; }
            let (long, low) = if stage == GROWN { (11, 3) } else { (13, 3) };
            let y1 = base - (3 - row) * low;
            let y0 = y1 - long + (r % 4) as i32 + if stage == WILTED { 3 } else { 0 };
            for y in y0..=y1 {
                let d = y - y0;
                let c = if stage == GROWN { if d < 2 { b'l' } else if d < 7 { if (r >> 3).is_multiple_of(3) { b'G' } else { b'g' } } else { b'%' } }
                    else if d < 5 { b"~y~yH"[((d as u32 + r) % 5) as usize] } else if d < 9 { if r.is_multiple_of(3) { b'h' } else { b'H' } } else { b'h' };
                g.set(x, y, c);
            }
        }
    }
    if stage >= RIPE { for i in 0..5 { g.set((h(i, 2, 9) % 16) as i32, 5 + (h(i, 3, 9) % 14) as i32, b'h'); } }
    if stage == WILTED { dye(&mut g, b"~yHh", b"YTR4"); }
    g.rows()
}

fn pumpkin(stage: usize) -> Vec<String> {
    let mut g = Grid::new(16, 16, b'.');
    let leaf: &[&str] = &[".ll.l.", "lgglgg", "gGgGg%", "%gG%%.", ".%%..."];
    match stage {
        YOUNG => { stamp(&mut g, 2, 4, leaf); stamp(&mut g, 8, 8, leaf); }
        GROWN => {
            for (x, y) in [(5, 1), (0, 4), (9, 5), (4, 9)] { stamp(&mut g, x, y, leaf); }
            for (x, y) in [(3, 7), (11, 3)] { stamp(&mut g, x, y, &["y.y", "yOy", ".y."]); }
            stamp(&mut g, 10, 11, &[".ll.", "lggG", "%GG%"]);
        }
        _ => {
            stamp(&mut g, 0, 2, leaf);
            stamp(&mut g, 10, 9, leaf);
            stamp(&mut g, 2, 1, &[
                "......%G....", "......%g....", "...DDOG%DD..", ".DLLOLLOLLD.", "DLLLOLLLOLLD", "DLLOOLLLOOLD", "DLLOOLLLOOOD", "DLOOOLLOOOOD",
                "DOOODOOODOOD", "DOOODOOODODD", ".DODDOODDDD.", "..kkkkkkkk..",
            ]);
            stamp(&mut g, 0, 9, &[".l..", "lggl", "gGg%", ".%%."]);
        }
    }
    if stage == WILTED { dye(&mut g, b"LODlgG%", b"YTRYThR"); }
    g.rows()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_stage_of_every_crop_has_a_picture_of_its_own() {
        let all = all();
        assert_eq!(all.len(), COUNT);
        for (i, a) in all.iter().enumerate() {
            assert!(a.iter().all(|r| r.len() == 16) && a.iter().any(|r| r.bytes().any(|c| c != b'.')), "picture {i}");
            assert!(all[..i].iter().all(|b| b != a), "picture {i} repeats another");
        }
    }
}
