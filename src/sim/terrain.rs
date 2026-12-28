//! The map: a large world generated from the seed around the farm.
//!
//! Everything is placed relative to the house, so when a later update makes the map bigger the same seed
//! still gives the same land around the farm; `save.rs` moves an older, smaller map into the middle of the
//! new one and only the new outer ring is generated fresh.
//!
//! - The home area (the old 48x28 map around the house) keeps its scattered trees, rocks and flowers at the
//!   old density, so the farmer's day is balanced as before, but in groves instead of an even sprinkle.
//! - Outside it: a forest to the north, a rocky hill to the north-east, small lakes in low wet ground,
//!   a river to the east with a bridge, the village road running east, and a forest wall at the map edge.
//!
//! The renderer asks `ground()` and `tree_kind()` for looks only (grass shades, forest floor, gravel,
//! pine or oak); none of that is saved or used by the simulation.

use super::*;

/// The home area: the old map around the house (x, y, w, h). Random events (new flowers, trees and rocks)
/// and wandering stay inside it, so the farmer's day does not stretch over the whole world.
pub const HOME: (usize, usize, usize, usize) = (HOUSE.0 - 22, HOUSE.1 - 12, 48, 28);
/// Where the village road leaves the home area, heading east (the dock row, like the farmer's own path).
pub const ROAD_Y: usize = DOCK.1;
/// The river runs north-south this many tiles east of the house (outside the home area).
const RIVER_DX: f32 = 36.0;

/// The falls: the river drops over a ledge of rock in the hills north of the road. The ledge's top row, how many
/// rows it falls, and how far the ledge reaches to each side of the river's middle (tiles).
pub const FALLS_Y: usize = HOUSE.1 - 27;
pub const FALLS_H: usize = 2;
pub const FALLS_HALF: f32 = 8.0;

/// The village at the end of the road: columns east of the house it spans; houses stand on both sides of the road.
pub const VILLAGE_DX: (usize, usize) = (50, 72);

/// What stands in the village (looks only; the tiles under them are walls): (x, y of the bottom-left tile, kind).
/// Kinds: 0 slate-roofed cottage, 1 wooden cottage (both `HOUSE_WIDE` x 2), 2 well, 3 signpost by the road, 4 the rumor board.
/// Millbrook's shops are cottages too (see `shop`): villagers still live and work in them.
pub fn village_spots(seed: u32) -> Vec<(usize, usize, u8)> {
    // the road's rows at column x (it steps between its own row and the last column's)
    let band = |x0: usize, x1: usize| (x0 - 1..=x1).map(|x| road_y(x, seed)).fold((usize::MAX, 0), |(a, b), y| (a.min(y), b.max(y)));
    let sx = HOUSE.0 + VILLAGE_DX.0;
    let mut v = vec![(sx, band(sx, sx).0 - 1, 3)];
    for (i, dx) in [52usize, 55, 61, 65, 68].into_iter().enumerate() {
        let x = HOUSE.0 + dx;
        let (top, bottom) = band(x, x + HOUSE_WIDE - 1);
        let y = if i % 2 == 0 { top - 2 } else { bottom + 3 };
        v.push((x, y, (tile_hash(x, y, seed) % 2) as u8));
    }
    let wx = HOUSE.0 + 63;
    v.push((wx, band(wx, wx).1 + 2, 2));
    // the rumor board stands by the well, on the square (new kinds go at the end: the list is read by index)
    let rx = HOUSE.0 + 60;
    v.push((rx, band(rx, rx).1 + 2, 4));
    v
}

/// Millbrook's shops: which of `village_spots` they are (by index) and their names on the sign.
pub const SHOPS: [(usize, &str); 4] = [(1, "Post office"), (2, "The Kettle"), (3, "Warm Crust"), (4, "Workshop")];

/// The shop name for a village spot, if it is one.
pub fn shop(i: usize) -> Option<&'static str> { SHOPS.iter().find(|s| s.0 == i).map(|s| s.1) }

// Windmere's places outside Millbrook, fixed around the house so every seed has them where the story says.
/// The homes story farms have beyond the village's own five cottages (bottom-left tiles): the woodcutter's by the woods
/// west of Millbrook, the one at the road's east end, and Nell's cabin above Stillwater.
pub fn new_homes(seed: u32) -> [(usize, usize); 3] {
    let row = |dx: usize| (HOUSE.0 + dx - 1..=HOUSE.0 + dx + HOUSE_WIDE).map(|x| road_y(x, seed));
    [(HOUSE.0 + 44, row(44).chain(row(47)).min().unwrap_or(ROAD_Y) - 4), (HOUSE.0 + 73, row(73).max().unwrap_or(ROAD_Y) + 3), (HOUSE.0 + 2, STILLWATER.1 - 2)]
}

/// The gardener's flower beds, on the plot east of the fifth cottage (x, y, w, h).
pub fn beds(seed: u32) -> (usize, usize, usize, usize) {
    let (x, y, _) = village_spots(seed)[5];
    (x + HOUSE_WIDE + 1, y - 1, 3, 2)
}

/// The woodcutter's stack of logs and the chopping block, beside the door (tiles).
pub fn woodyard(seed: u32) -> ((usize, usize), (usize, usize)) {
    let (x, y) = new_homes(seed)[0];
    ((x + HOUSE_WIDE, y), (x + 4, y + 2))
}

/// Tobias's cottage next door, to the west (bottom-left tile; as big as a village cottage).
pub const TOBIAS: (usize, usize) = (HOUSE.0 - 31, HOUSE.1 + 1);
/// Tobias's field beside his cottage (x, y, w, h): fenced rows, not Wren's to work.
pub const TOBIAS_FIELD: (usize, usize, usize, usize) = (HOUSE.0 - 38, HOUSE.1 - 1, 6, 3);
/// The Whistler, the valley's old mill, locked up on the hill north of Millbrook (site = bottom-left; 3x2 like the windmill).
pub const WHISTLER: (usize, usize) = (HOUSE.0 + 46, HOUSE.1 - 19);
/// Stillwater, the quiet lake south of the farm (x, y, w, h of its box), with a little dock on the north shore.
pub const STILLWATER: (usize, usize, usize, usize) = (HOUSE.0 + 4, HOUSE.1 + 19, 14, 8);
pub const STILL_DOCK: (usize, usize) = (STILLWATER.0 + 6, STILLWATER.1 + 1);
/// The reeds on Stillwater's north shore, east of the dock: an overturned boat and a rusty washing line.
pub const NORTH_SHORE: (usize, usize) = (STILLWATER.0 + 10, STILLWATER.1 - 1);
/// Mira's old well, at the end of her morning walk behind the farm (the first gear is buried by it).
pub const OLD_WELL: (usize, usize) = (HOUSE.0 - 3, HOUSE.1 - 15);
/// The row where the broken Two-Penny Bridge once crossed the river to the Thorne side.
pub const TWO_PENNY_Y: usize = HOUSE.1 + 23;
/// The Thorne side: across the river south of this row, under fog until the story lifts it.
pub const THORNE_Y: usize = HOUSE.1 + 17;

fn in_stillwater(x: usize, y: usize) -> bool {
    let (cx, cy) = (STILLWATER.0 as f32 + STILLWATER.2 as f32 / 2.0, STILLWATER.1 as f32 + STILLWATER.3 as f32 / 2.0);
    let (dx, dy) = ((x as f32 + 0.5 - cx) / (STILLWATER.2 as f32 / 2.0), (y as f32 + 0.5 - cy) / (STILLWATER.3 as f32 / 2.0));
    dx * dx + dy * dy < 1.0
}

/// Ground kept clear around a story place (no trees, rocks or wild lakes on it).
fn windmere_clear(x: usize, y: usize) -> bool {
    let near = |(px, py): (usize, usize), r: usize| x.abs_diff(px) <= r && y.abs_diff(py) <= r;
    (x + 1 >= TOBIAS_FIELD.0 && x <= TOBIAS.0 + HOUSE_WIDE + 1 && y + 3 >= HOUSE.1 && y <= TOBIAS.1 + 3)
        || near((WHISTLER.0 + 1, WHISTLER.1), 3)
        || near(OLD_WELL, 2)
        || (x + 2 >= STILLWATER.0 && x <= STILLWATER.0 + STILLWATER.2 + 1 && y + 2 >= STILLWATER.1 && y <= STILLWATER.1 + STILLWATER.3 + 1)
}

/// The tile the newer homes put at (x, y): walls, and open ground round them (never the road, its bridge or the river).
fn home_tile(x: usize, y: usize, seed: u32) -> Option<Tile> {
    // cheap first: far from all of them on nearly every tile
    let west_or_east = x >= HOUSE.0 + 43 && y.abs_diff(ROAD_Y) < 16;
    if !west_or_east && !(x <= HOUSE.0 + 8 && x + 1 >= HOUSE.0 && y + 6 >= STILLWATER.1 && y <= STILLWATER.1) { return None; }
    let homes = new_homes(seed);
    let on = |(hx, hy): (usize, usize)| x >= hx && x < hx + HOUSE_WIDE && y + 1 >= hy && y <= hy;
    let (b, (logs, block)) = (beds(seed), woodyard(seed));
    if homes.into_iter().any(on) || x >= b.0 && x < b.0 + b.2 && y >= b.1 && y < b.1 + b.3
        || y == logs.1 && (x == logs.0 || x == logs.0 + 1) || (x, y) == block { return Some(Tile::Wall); }
    let round = |(hx, hy): (usize, usize)| x + 1 >= hx && x <= hx + HOUSE_WIDE + 1 && y + 3 >= hy && y <= hy + 3;
    let plot = x + 1 >= b.0 && x <= b.0 + b.2 && y + 1 >= b.1 && y <= b.1 + b.3;
    let (here, before) = (road_y(x, seed), road_y(x.saturating_sub(1), seed));
    let road = y >= here.min(before) && y <= here.max(before);
    ((homes.into_iter().any(round) || plot) && !road && !in_stillwater(x, y) && !is_river(x, y, seed)).then_some(Tile::Grass)
}

/// The tile a story place puts at (x, y), if any.
fn windmere_tile(x: usize, y: usize, seed: u32) -> Option<Tile> {
    if let Some(t) = home_tile(x, y, seed) { return Some(t); }
    let f = TOBIAS_FIELD;
    if x >= f.0 && x < f.0 + f.2 && y >= f.1 && y < f.1 + f.3 { return Some(Tile::Wall); }
    if x >= TOBIAS.0 && x < TOBIAS.0 + HOUSE_WIDE && (y == TOBIAS.1 || y + 1 == TOBIAS.1) { return Some(Tile::Wall); }
    // the lane from Wren's gate to Tobias's door
    if y == TOBIAS.1 + 1 && x >= TOBIAS.0 + HOUSE_WIDE / 2 && x < HOME.0 { return Some(Tile::Path); }
    if x >= WHISTLER.0 && x < WHISTLER.0 + 3 && (y == WHISTLER.1 || y + 1 == WHISTLER.1) { return Some(Tile::Wall); }
    if (x, y) == OLD_WELL { return Some(Tile::Wall); }
    // the dock: planks from the shore out over the water
    if x == STILL_DOCK.0 && y + 1 >= STILL_DOCK.1 && y <= STILL_DOCK.1 + 1 { return Some(Tile::Path); }
    if in_stillwater(x, y) { return Some(Tile::Pond); }
    // the bridge's west end: open bank, so Wren can stand and look across
    let bank = river_x(TWO_PENNY_Y, seed) - 2.5;
    if (x as f32 + 0.5 - bank).abs() < 2.5 && y.abs_diff(TWO_PENNY_Y) <= 2 && !is_river(x, y, seed) { return Some(Tile::Grass); }
    if windmere_clear(x, y) { return Some(Tile::Grass); }
    None
}

/// Lays Windmere's places onto a story farm's saved map (games started before they existed get them on load).
pub fn build_windmere(map: &mut [Tile], seed: u32) {
    for y in 0..MAP_H { for x in 0..MAP_W {
        if !in_home(x, y) && windmere_tile(x, y, seed).is_some() { map[y * MAP_W + x] = tile_at(x, y, seed); }
    } }
}

/// The village's own area (kept clear of woods and water).
pub fn in_village(x: usize, y: usize, seed: u32) -> bool {
    x >= HOUSE.0 + VILLAGE_DX.0 - 2 && x <= HOUSE.0 + VILLAGE_DX.1 && y.abs_diff(road_y(x, seed)) <= 6
}

fn village_wall(x: usize, y: usize, seed: u32) -> bool {
    village_spots(seed).into_iter().any(|(vx, vy, k)| {
        let w = if k < 2 { HOUSE_WIDE } else { 1 };
        let h = if k < 2 { 2 } else { 1 };
        x >= vx && x < vx + w && y + h > vy && y <= vy
    })
}

/// Lays the village onto a map (older saves get it on load): clears its area and walls in what stands there.
pub fn build_village(map: &mut [Tile], seed: u32) {
    for y in 0..MAP_H {
        for x in HOUSE.0 + VILLAGE_DX.0 - 2..=(HOUSE.0 + VILLAGE_DX.1).min(MAP_W - 1) {
            if in_village(x, y, seed) { map[y * MAP_W + x] = tile_at(x, y, seed); }
        }
    }
}

pub fn in_home(x: usize, y: usize) -> bool {
    x >= HOME.0 && x < HOME.0 + HOME.2 && y >= HOME.1 && y < HOME.1 + HOME.3
}

fn mix(a: u32) -> u32 {
    let mut h = a;
    h ^= h >> 16; h = h.wrapping_mul(0x7feb_352d);
    h ^= h >> 15; h = h.wrapping_mul(0x846c_a68b);
    h ^= h >> 16;
    h
}

/// Hash of a lattice point, relative to the house so the world stays put when the map grows.
fn lattice(x: i32, y: i32, seed: u32, layer: u32) -> f32 {
    let h = mix((x as u32).wrapping_mul(0x9e37_79b9) ^ mix((y as u32).wrapping_mul(0x85eb_ca6b) ^ mix(seed ^ layer.wrapping_mul(0xc2b2_ae35))));
    (h & 0xffff) as f32 / 65535.0
}

/// Smooth value noise in 0..1 at a point given in tiles, cells `cell` tiles wide.
fn value(x: f32, y: f32, cell: f32, seed: u32, layer: u32) -> f32 {
    let (fx, fy) = (x / cell, y / cell);
    let (ix, iy) = (fx.floor() as i32, fy.floor() as i32);
    let (tx, ty) = (fx - ix as f32, fy - iy as f32);
    let s = |t: f32| t * t * (3.0 - 2.0 * t);
    let (sx, sy) = (s(tx), s(ty));
    let a = lattice(ix, iy, seed, layer) + (lattice(ix + 1, iy, seed, layer) - lattice(ix, iy, seed, layer)) * sx;
    let b = lattice(ix, iy + 1, seed, layer) + (lattice(ix + 1, iy + 1, seed, layer) - lattice(ix, iy + 1, seed, layer)) * sx;
    a + (b - a) * sy
}

/// Two octaves of value noise, 0..1, at map tile (x, y).
pub fn noise(x: usize, y: usize, cell: f32, seed: u32, layer: u32) -> f32 {
    let (rx, ry) = (x as f32 - HOUSE.0 as f32, y as f32 - HOUSE.1 as f32);
    (value(rx, ry, cell, seed, layer) * 0.65 + value(rx, ry, cell / 2.5, seed, layer + 101) * 0.35).clamp(0.0, 1.0)
}

/// A per-tile random number that does not move when the map grows.
pub fn tile_hash(x: usize, y: usize, seed: u32) -> u32 {
    mix((x as i32 - HOUSE.0 as i32) as u32 ^ mix((y as i32 - HOUSE.1 as i32) as u32 ^ mix(seed.wrapping_add(77))))
}

const FOREST: u32 = 1;
const STONE: u32 = 2;
const WET: u32 = 3;
const RIVER: u32 = 4;
const SHADE: u32 = 5;
/// Noise thresholds that keep the home area at the old density of trees and rocks (tested).
const GROVE: f32 = 0.55;
const OUTCROP: f32 = 0.5;

/// How wooded the land is, 0..1: groves everywhere, thicker to the north, a wall of trees at the map edge.
pub fn forest(x: usize, y: usize, seed: u32) -> f32 {
    let north = ((HOUSE.1 as f32 - 8.0 - y as f32) / 30.0).clamp(0.0, 0.35);
    let edge = x.min(y).min(MAP_W - 1 - x).min(MAP_H - 1 - y) as f32;
    let wall = ((4.0 - edge) / 4.0).clamp(0.0, 1.0);
    (noise(x, y, 14.0, seed, FOREST) + north).max(wall)
}

/// How stony the land is, 0..1: a rocky hill north-east of the farm.
pub fn stony(x: usize, y: usize, seed: u32) -> f32 {
    let (dx, dy) = (x as f32 - (HOUSE.0 as f32 + 34.0), y as f32 - (HOUSE.1 as f32 - 26.0));
    let hill = (1.0 - (dx * dx + dy * dy).sqrt() / 22.0).clamp(0.0, 1.0);
    noise(x, y, 10.0, seed, STONE) * 0.6 + hill * 0.55
}

/// Centre column of the river on row y.
pub fn river_x(y: usize, seed: u32) -> f32 {
    let ry = y as f32 - HOUSE.1 as f32;
    HOUSE.0 as f32 + RIVER_DX + (ry / 9.0).sin() * 2.5 + (value(0.0, ry, 12.0, seed, RIVER) - 0.5) * 6.0
}

/// The village road's row at column x: it leaves the farm on the dock row and wanders gently east.
pub fn road_y(x: usize, seed: u32) -> usize {
    let rx = x as f32 - (HOME.0 + HOME.2) as f32;
    let wiggle = (value(rx, 0.0, 10.0, seed, 9) - 0.5) * 8.0 * (rx / 12.0).clamp(0.0, 1.0);
    (ROAD_Y as f32 + wiggle).round().clamp(2.0, MAP_H as f32 - 3.0) as usize
}

/// Small lakes in low, wet hollows: smooth blobs of one octave, so no thin ribbons of water.
fn lake(x: usize, y: usize, seed: u32) -> bool {
    let (rx, ry) = (x as f32 - HOUSE.0 as f32, y as f32 - HOUSE.1 as f32);
    value(rx, ry, 10.0, seed, WET) * 0.8 + value(rx, ry, 3.0, seed, WET + 7) * 0.2 > 0.78
}

fn is_river(x: usize, y: usize, seed: u32) -> bool {
    (x as f32 + 0.5 - river_x(y, seed)).abs() < 1.6
}

/// The tile the falls put at (x, y), if any: rock walls each side of the drop, a wide pool below, open ground round it.
fn falls_tile(x: usize, y: usize, seed: u32) -> Option<Tile> {
    if y + 2 < FALLS_Y || y > FALLS_Y + FALLS_H + 4 { return None; }
    let side = (x as f32 + 0.5 - river_x(FALLS_Y, seed)).abs();
    if side > FALLS_HALF + 1.0 { return None; }
    let down = y as i32 - FALLS_Y as i32;
    if (0..FALLS_H as i32).contains(&down) {
        return Some(if side < 1.6 { Tile::Pond } else if side < FALLS_HALF - 0.5 { Tile::Wall } else { Tile::Grass });
    }
    if (FALLS_H as i32..FALLS_H as i32 + 3).contains(&down) && side < 2.6 || is_river(x, y, seed) { return Some(Tile::Pond); }
    Some(Tile::Grass)
}

/// Lays the falls onto a map that has none yet (saves from before they existed).
pub fn build_falls(map: &mut [Tile], seed: u32) {
    let x = (river_x(FALLS_Y, seed) + 3.0) as usize;
    if map[FALLS_Y * MAP_W + x] == Tile::Wall { return; }
    for y in 0..MAP_H { for x in 0..MAP_W {
        if falls_tile(x, y, seed).is_some() { map[y * MAP_W + x] = tile_at(x, y, seed); }
    } }
}

/// How lush the grass is, 0 dry .. 1 (looks only).
pub fn shade(x: usize, y: usize, seed: u32) -> f32 { noise(x, y, 7.0, seed, SHADE) }

/// Look of the ground under a tile, for the renderer only.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ground { Lush, Grass, Dry, Forest, Gravel }

pub fn ground(x: usize, y: usize, seed: u32) -> Ground {
    if stony(x, y, seed) > 0.62 { return Ground::Gravel; }
    if forest(x, y, seed) > 0.62 { return Ground::Forest; }
    let shade = shade(x, y, seed);
    if shade > 0.64 { Ground::Lush } else if shade < 0.34 { Ground::Dry } else { Ground::Grass }
}

/// Which kind of tree stands on a tree tile (looks only): 0 oak, 1 pine, 2 birch, 3 bush.
pub fn tree_kind(x: usize, y: usize, seed: u32) -> u32 {
    let h = tile_hash(x, y, seed);
    if (y as f32) < HOUSE.1 as f32 - 14.0 + (h % 7) as f32 || stony(x, y, seed) > 0.5 { return if h.is_multiple_of(5) { 0 } else { 1 }; }
    if noise(x, y, 9.0, seed, WET) > 0.6 { return if h.is_multiple_of(3) { 3 } else { 2 }; }
    if h.is_multiple_of(6) { 3 } else { 0 }
}

/// The whole map for a seed.
pub fn generate(seed: u32) -> Vec<Tile> {
    (0..MAP_W * MAP_H).map(|i| tile_at(i % MAP_W, i / MAP_W, seed)).collect()
}

/// The generated tile at (x, y). Pure: the same seed and place always give the same tile.
pub fn tile_at(x: usize, y: usize, seed: u32) -> Tile {
    let h = tile_hash(x, y, seed);
    let in_pond = x >= POND.0 && x < POND.0 + POND.2 && y >= POND.1 && y < POND.1 + POND.3;
    if in_pond { return Tile::Pond; }
    if (x, y) == HOUSE { return Tile::House; }
    if !in_home(x, y) {
        if let Some(t) = falls_tile(x, y, seed) { return if t == Tile::Grass && h.is_multiple_of(9) { Tile::Flower } else { t }; }
        if let Some(t) = windmere_tile(x, y, seed) { return if t == Tile::Grass && h.is_multiple_of(9) { Tile::Flower } else { t }; }
    }
    if in_home(x, y) {
        // the pond's rim: a ragged ring of extra water, except on the dock side
        let rim = x + 1 >= POND.0 && x <= POND.0 + POND.2 && y + 1 >= POND.1 && y <= POND.1 + POND.3;
        let corner = (x + 1 == POND.0 || x == POND.0 + POND.2) && (y + 1 == POND.1 || y == POND.1 + POND.3);
        if rim && !corner && x < DOCK.0 - 1 && noise(x, y, 3.0, seed, WET) > 0.45 { return Tile::Pond; }
        if house_tiles().any(|p| p == (x, y)) { return Tile::Wall; }
        if (x, y) == DOCK || reserved(x, y) || (x.abs_diff(HOUSE.0) <= 2 && y.abs_diff(HOUSE.1) <= 2) { return if h.is_multiple_of(11) { Tile::Flower } else { Tile::Grass }; }
        // the old density (a tree in 17, a rock in 31), gathered into groves and outcrops
        let grove = noise(x, y, 4.0, seed, FOREST);
        let r = h % 340;
        if r < 44 && grove > GROVE || r < 8 { return Tile::Tree; }
        if (h >> 12) % 340 < 18 && noise(x, y, 4.0, seed, STONE) > OUTCROP { return Tile::Rock; }
        return if h.is_multiple_of(11) { Tile::Flower } else { Tile::Grass };
    }
    // the village road, with a bridge where it crosses the river
    // (a column steps between its own row and the last column's row, so the road never breaks diagonally)
    let (here, before) = (road_y(x, seed), road_y(x.saturating_sub(1), seed));
    if x >= HOME.0 + HOME.2 && y >= here.min(before) && y <= here.max(before) { return Tile::Path; }
    if in_village(x, y, seed) {
        if village_wall(x, y, seed) { return Tile::Wall; }
        return if h.is_multiple_of(9) { Tile::Flower } else { Tile::Grass };
    }
    if is_river(x, y, seed) { return Tile::Pond; }
    // small lakes in low, wet hollows
    if lake(x, y, seed) && (x as f32 - river_x(y, seed)).abs() > 5.0 { return Tile::Pond; }
    let f = forest(x, y, seed);
    let r = (h % 1000) as f32 / 1000.0;
    if f > 0.64 && r < 0.6 || f > 0.56 && r < 0.15 || r < 0.008 { return Tile::Tree; }
    let s = stony(x, y, seed);
    if s > 0.62 && r > 0.65 || s > 0.52 && r > 0.92 || r > 0.995 { return Tile::Rock; }
    if r > 0.86 && f < 0.5 { return Tile::Flower; }
    Tile::Grass
}
