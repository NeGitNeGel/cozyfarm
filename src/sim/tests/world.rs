//! The generated map, the village, wild caps, building sites and bounds.

use super::*;
use super::super::terrain::{river_x, STILLWATER, STILL_DOCK, TOBIAS, TWO_PENNY_Y, WHISTLER};

/// Over a full year on two seeds the farmer stays on the map, targets stay on the map and the needs stay finite and in range.
#[test]
fn farmer_and_targets_stay_in_bounds() {
    for seed in [2, 9] {
        let mut w = World::new(seed);
        for i in 0..(DAY * 112.0 / 0.05) as usize {
            w.step(0.05);
            if i % 20 != 0 { continue; }
            let a = &w.agent;
            assert!(a.x >= 0.0 && a.x <= MAP_W as f32 && a.y >= 0.0 && a.y <= MAP_H as f32, "farmer off the map at ({}, {})", a.x, a.y);
            for v in [a.food, a.energy, a.health] { assert!(v.is_finite() && (0.0..=100.0).contains(&v), "need out of range: {v}"); }
            if let Some(t) = &a.task { assert!(t.target.0 < MAP_W && t.target.1 < MAP_H, "target {:?} off the map", t.target); }
        }
    }
}

#[test]
fn rocks_surface_again() {
    let mut w = World::new(7);
    for t in w.map.iter_mut().filter(|t| **t == Tile::Rock) { *t = Tile::Grass; }
    w.agent.task = Some(Task { act: Act::Wander, target: (20, 12), work: 1e9 });
    run_days(&mut w, 3.0);
    assert!(w.count(|t| t == Tile::Rock) > 0, "no rock respawned in 3 days");
}

#[test]
fn planned_sites_never_overlap() {
    let mut seen = std::collections::HashMap::new();
    let mut claim = |p: (usize, usize), what: &str| {
        assert!(p.0 < MAP_W && p.1 < MAP_H, "{what} {p:?} off the map");
        if let Some(prev) = seen.insert(p, what.to_string()) { panic!("{what} and {prev} both want {p:?}"); }
    };
    claim(HOUSE, "house");
    for p in house_tiles() { claim(p, "house"); }
    for b in ALL_BUILDINGS { for p in b.tiles() { claim(p, b.label()); } }
    for i in 0..MAX_BEDS { claim(bed_site(i), "bed"); }
    for i in 0..MAX_TREES { claim(orchard_site(i), "orchard"); }
    for i in 0..PATH_LEN { claim(path_site(i), "path"); }
    for (i, d) in DECOR.iter().enumerate() { claim(decor_site(i), d); }
}

/// Field tiles outside the second field (the wheat field is counted apart).
fn main_field(w: &World) -> usize {
    (0..MAP_H).flat_map(|y| (0..MAP_W).map(move |x| (x, y))).filter(|&(x, y)| !in_field2(x, y) && matches!(w.tile(x, y), Tile::Soil | Tile::Crop { .. })).count()
}

#[test]
fn field_counter_matches_the_map() {
    let mut w = World::new(3);
    for d in 0..30 {
        run_days(&mut w, 1.0);
        assert_eq!(w.field_size(), main_field(&w), "day {d}");
    }
    assert_eq!(World::load(&w.save()).unwrap().field_size(), main_field(&w));
}

#[test]
fn every_building_site_starts_on_open_ground() {
    let w = World::new(1);
    for b in [Building::Chest, Building::Greenhouse, Building::Coop, Building::Fence, Building::Lantern,
              Building::Market, Building::Well, Building::Scarecrow, Building::Windmill, Building::Beehive, Building::Barn] {
        let (x, y) = b.site();
        assert!(x < MAP_W && y < MAP_H, "{b:?} off the map");
        assert!(matches!(w.tile(x, y), Tile::Grass | Tile::Flower), "{b:?} site is {:?}", w.tile(x, y));
    }
}

#[test]
fn pond_is_a_real_lake_next_to_the_dock_and_fishing_needs_water() {
    let mut w = World::new(5);
    let water = w.count(|t| t == Tile::Pond);
    assert!(water >= 30, "lake has {water} tiles");
    assert_eq!(w.tile(DOCK.0 - 1, DOCK.1), Tile::Pond, "dock touches the water");
    assert_eq!(w.tile(DOCK.0, DOCK.1), Tile::Grass);
    w.last_day = w.day(); w.time = DAY * 0.5; w.agent.fish = 0; w.agent.food = 90.0; w.agent.energy = 90.0;
    w.decide();
    let fish = |w: &World| w.agent.scores.iter().find(|s| s.0 == Act::Fish).unwrap().1;
    assert!(fish(&w) > 0.0);
    let k = DOCK.1 * MAP_W + DOCK.0 - 1; w.map[k] = Tile::Grass; // drain the shore
    w.decide();
    assert_eq!(fish(&w), 0.0, "no water, no fishing");
}

/// scan() must find the tile a brute-force search would, and count field tiles exactly.
#[test]
fn scan_matches_a_brute_force_search() {
    let mut w = World::new(5);
    run_days(&mut w, 6.0);
    let (ax, ay) = (w.agent.x, w.agent.y);
    let sc = w.scan(ax, ay);
    let nearest = |f: &dyn Fn(Tile) -> bool| -> Option<(usize, usize)> {
        let mut best: Option<((usize, usize), f32)> = None;
        for y in 0..MAP_H { for x in 0..MAP_W {
            if f(w.tile(x, y)) {
                let d = dist2(ax, ay, (x, y));
                if best.is_none_or(|b| d < b.1) { best = Some(((x, y), d)); }
            }
        } }
        best.map(|b| b.0)
    };
    assert_eq!(sc.tree, nearest(&|t| t == Tile::Tree));
    assert_eq!(sc.rock, nearest(&|t| t == Tile::Rock));
    assert_eq!(sc.flower, nearest(&|t| t == Tile::Flower));
    assert_eq!(sc.empty_soil, nearest(&|t| t == Tile::Soil));
    assert_eq!(sc.field, field(&w));
    assert_eq!(sc.growing, w.count(|t| matches!(t, Tile::Crop { .. })));
    assert_eq!(sc.soil + sc.growing, sc.field);
}

/// The home area keeps about the old density of trees and rocks (85 and 33 on the old 48x28 map), so the
/// farmer's wood and stone runs take as long as before; only their layout changed (groves, outcrops).
#[test]
fn big_map_keeps_the_old_density_near_home() {
    let (mut trees, mut rocks) = (0, 0);
    for seed in [1u32, 7, 42, 99, 1234] {
        let w = World::new(seed);
        for y in HOME.1..HOME.1 + HOME.3 { for x in HOME.0..HOME.0 + HOME.2 {
            match w.tile(x, y) { Tile::Tree => trees += 1, Tile::Rock => rocks += 1, _ => {} }
        } }
    }
    assert!((60 * 5..110 * 5).contains(&trees), "{} trees per home area", trees / 5);
    assert!((20 * 5..50 * 5).contains(&rocks), "{} rocks per home area", rocks / 5);
}

/// The world around the farm: a forest to the north, a river to the east crossed by the village road on a
/// bridge, and the road runs unbroken from the home area to the map's east edge.
#[test]
fn the_world_has_a_forest_a_river_and_a_road_with_a_bridge() {
    for seed in [7u32, 42] {
        let w = World::new(seed);
        let north: Vec<Tile> = (0..HOME.1).flat_map(|y| (0..MAP_W).map(move |x| (x, y))).map(|(x, y)| w.tile(x, y)).collect();
        let wooded = north.iter().filter(|t| **t == Tile::Tree).count() as f32 / north.len() as f32;
        assert!(wooded > 0.3, "north is {:.0}% trees", wooded * 100.0);
        // the river: water near its course on most rows
        let wet_rows = (0..MAP_H).filter(|&y| {
            let rx = super::terrain::river_x(y, seed) as usize;
            (rx - 2..rx + 2).any(|x| w.tile(x, y) == Tile::Pond)
        }).count();
        assert!(wet_rows > MAP_H * 9 / 10, "river on {wet_rows} rows");
        // the road: walk east along path tiles from the home edge to the map edge
        let (mut x, mut y) = (HOME.0 + HOME.2, super::terrain::road_y(HOME.0 + HOME.2, seed));
        let mut bridge = false;
        assert_eq!(w.tile(x, y), Tile::Path);
        while x < MAP_W - 1 {
            if w.tile(x + 1, y) == Tile::Path { x += 1; }
            else if w.tile(x, y + 1) == Tile::Path { y += 1; }
            else if y > 0 && w.tile(x, y - 1) == Tile::Path { y -= 1; }
            else { panic!("road breaks at ({x}, {y})"); }
            bridge |= y > 0 && w.tile(x, y - 1) == Tile::Pond && w.tile(x, y + 1) == Tile::Pond;
        }
        assert!(bridge, "the road crosses the river on a bridge");
    }
}

/// Crops far from the start still grow: the field's bounding box follows every tilled tile, also after loading.
#[test]
fn crops_grow_anywhere_the_field_reaches() {
    let mut w = World::new(3);
    w.time = DAY * 9.5; // summer
    w.last_day = w.day();
    w.set((HOME.0 + 1, HOME.1 + 1), Tile::Crop { growth: 0.0, kind: CropKind::Carrot });
    w.set((HOME.0 + 40, HOME.1 + 20), Tile::Crop { growth: 0.0, kind: CropKind::Carrot });
    let mut w = World::load(&w.save()).unwrap();
    w.agent.task = Some(Task { act: Act::Wander, target: HOUSE, work: 1e9 });
    for _ in 0..100 { w.step(0.05); }
    for p in [(HOME.0 + 1, HOME.1 + 1), (HOME.0 + 40, HOME.1 + 20)] {
        assert!(matches!(w.tile(p.0, p.1), Tile::Crop { growth, .. } if growth > 0.0), "{p:?}");
    }
}

/// Map overview for eyeballing the generator: `COZY_SEED=7 cargo test --release print_map -- --ignored --nocapture`.
#[test]
#[ignore]
fn print_map() {
    let w = World::new(std::env::var("COZY_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(7));
    for y in 0..MAP_H {
        let row: String = (0..MAP_W).map(|x| match w.tile(x, y) { Tile::Tree => 'T', Tile::Rock => 'o', Tile::Pond => '~', Tile::Path => '=', Tile::Flower => ',', Tile::House => 'H', _ => if in_home(x, y) { '.' } else { ' ' } }).collect();
        println!("{row}");
    }
}

/// Every building covers its whole footprint once built (its own tile at the site, walls on the rest), nothing
/// grows on the farmyard, and buildings never stand on water.
#[test]
fn buildings_cover_their_footprint_and_the_farmyard_stays_clear() {
    for seed in [1, 7, 42] {
        let mut w = World::new(seed);
        assert!(house_tiles().all(|(x, y)| w.tile(x, y) == Tile::Wall));
        for b in ALL_BUILDINGS {
            for (x, y) in b.tiles() {
                assert!(reserved(x, y));
                assert!(!matches!(w.tile(x, y), Tile::Tree | Tile::Rock | Tile::Pond | Tile::Soil | Tile::Path), "seed {seed}: {} site {:?} is {:?}", b.label(), (x, y), w.tile(x, y));
            }
            w.place(b);
            assert!(w.has(b));
            assert!(b.tiles().skip(1).all(|(x, y)| w.tile(x, y) == Tile::Wall));
        }
    }
}

/// The village stands at the end of the road on every seed: its buildings are walls on clear ground, the road
/// runs through it, and saves from before the village get it on load without touching the farm.
#[test]
fn the_village_stands_at_the_end_of_the_road() {
    use super::terrain::{in_village, road_y, village_spots, VILLAGE_DX};
    for seed in [1, 7, 42, 99] {
        let w = World::new(seed);
        let spots = village_spots(seed);
        assert!(spots.len() >= 6);
        for &(x, y, _) in &spots { assert_eq!(w.tile(x, y), Tile::Wall, "seed {seed}: village spot {:?}", (x, y)); assert!(in_village(x, y, seed)); }
        for x in HOUSE.0 + VILLAGE_DX.0..=HOUSE.0 + VILLAGE_DX.1 {
            assert_eq!(w.tile(x, road_y(x, seed)), Tile::Path, "seed {seed}: road at column {x}");
            for y in 0..MAP_H { if in_village(x, y, seed) { assert!(!matches!(w.tile(x, y), Tile::Tree | Tile::Rock | Tile::Pond)); } }
        }
    }
    // an older save (layout 1): the village is laid onto the map on load, the farm stays as it was
    let mut w = World::new(3);
    w.story.on = false;
    let (vx, vy, _) = village_spots(3)[1];
    w.set((vx, vy), Tile::Tree);
    w.set((HOUSE.0 + 5, HOUSE.1 + 5), Tile::Soil);
    w.layout = 1;
    let l = World::load(&w.save()).unwrap();
    assert_eq!(l.tile(vx, vy), Tile::Wall);
    assert_eq!(l.tile(HOUSE.0 + 5, HOUSE.1 + 5), Tile::Soil);
    assert_eq!(l.layout, 2);
}

#[test]
fn a_walk_across_the_farmyard_takes_minutes_not_hours() {
    // 15 tiles (field to pond) must take well under half an in-game hour.
    let tiles = 15.0;
    let game_minutes = tiles / WALK_SPEED / DAY as f32 * 24.0 * 60.0;
    assert!(game_minutes < 20.0, "walk took {game_minutes} game minutes");
    // and a day at 1x lasts several real minutes
    assert!(DAY as f32 / TIME_SCALE >= 360.0);
}

#[test]
fn wild_rocks_trees_and_flowers_stop_at_their_cap() {
    // Before the cap, rocks surfaced every day and filled the farm (about 190 by day 200).
    for seed in [7, 42] {
        let mut w = World::new(seed);
        for _ in 0..4 {
            run_days(&mut w, 35.0);
            let n = w.wild_counts();
            for (k, c) in WILD_CAP.iter().enumerate() { assert!(n[k] <= *c, "seed {seed} day {}: {n:?}", w.day()); }
        }
        // rocks still come back, so stone never runs out for good
        assert!(w.wild_counts()[0] >= 10, "seed {seed}: {:?}", w.wild_counts());
    }
}

#[test]
fn windmere_has_its_story_places_on_every_seed() {
    use super::super::story::Place;
    for seed in [7, 1, 42, 3] {
        let w = World::new(seed);
        assert_eq!(w.tile(TOBIAS.0, TOBIAS.1), Tile::Wall, "seed {seed}: Tobias's cottage");
        assert_eq!(w.tile(WHISTLER.0, WHISTLER.1), Tile::Wall, "seed {seed}: the Whistler");
        assert_eq!(w.tile(STILL_DOCK.0, STILL_DOCK.1), Tile::Path, "seed {seed}: the dock");
        assert_eq!(w.tile(STILLWATER.0 + STILLWATER.2 / 2, STILLWATER.1 + STILLWATER.3 / 2), Tile::Pond, "seed {seed}: Stillwater");
        let x = river_x(TWO_PENNY_Y, seed) as usize;
        assert_eq!(w.tile(x, TWO_PENNY_Y), Tile::Pond, "seed {seed}: the Two-Penny Bridge is broken, the river runs under it");
        // every place is on the map and Wren can stand there
        for p in [Place::PostOffice, Place::Bench, Place::TobiasDoor, Place::Kettle, Place::WarmCrust, Place::RumorBoard,
                  Place::Whistler, Place::StillwaterDock, Place::TwoPenny, Place::GreenhouseRuin] {
            let (x, y) = w.place_xy(p);
            assert!(x < MAP_W && y < MAP_H && !matches!(w.tile(x, y), Tile::Wall | Tile::Pond | Tile::Tree | Tile::Rock),
                "seed {seed}: {p:?} at ({x}, {y}) is {:?}", w.tile(x, y));
        }
        // nothing of it lands in the home area, where the farm's balance lives
        assert!(!in_home(TOBIAS.0 + 2, TOBIAS.1) && !in_home(STILLWATER.0, STILLWATER.1) && !in_home(WHISTLER.0, WHISTLER.1));
    }
}

#[test]
fn story_farms_from_before_windmere_get_it_on_load_classic_farms_do_not() {
    let mut w = World::new(7);
    w.set(TOBIAS, Tile::Tree);
    w.layout = 2;
    let l = World::load(&w.save()).unwrap();
    assert_eq!((l.tile(TOBIAS.0, TOBIAS.1), l.layout), (Tile::Wall, 4));
    w.story.on = false;
    let l = World::load(&w.save()).unwrap();
    assert_eq!((l.tile(TOBIAS.0, TOBIAS.1), l.layout), (Tile::Tree, 2));
}

/// The falls: on every seed the river drops over a ledge of rock into a pool, unbroken from above to below, and a save
/// from before they existed gets the same on load without touching the rest of the map.
#[test]
fn the_falls_are_on_every_map_and_older_saves_get_them() {
    use super::super::terrain::{build_falls, generate, FALLS_H, FALLS_HALF, FALLS_Y};
    for seed in [1, 7, 42, 99, 1234] {
        let map = generate(seed);
        let at = |x: usize, y: usize| map[y * MAP_W + x];
        let cx = river_x(FALLS_Y, seed) as usize;
        for y in FALLS_Y - 3..FALLS_Y + FALLS_H + 8 { assert!((cx - 5..=cx + 5).any(|x| at(x, y) == Tile::Pond && at(x, y + 1) == Tile::Pond), "seed {seed}: the river breaks at row {y}"); }
        for y in FALLS_Y..FALLS_Y + FALLS_H { for x in [cx - 4, cx + 4] { assert_eq!(at(x, y), Tile::Wall, "seed {seed}: rock beside the falls"); } }
        let far = |x: usize, y: usize| x.abs_diff(cx) as f32 > FALLS_HALF + 2.0 || y + 3 < FALLS_Y || y > FALLS_Y + FALLS_H + 5;
        let mut old: Vec<Tile> = map.iter().enumerate().map(|(i, t)| if far(i % MAP_W, i / MAP_W) { *t } else { Tile::Tree }).collect();
        old[5 * MAP_W + 5] = Tile::Chest;
        build_falls(&mut old, seed);
        assert_eq!(old[5 * MAP_W + 5], Tile::Chest, "the rest of the map is left alone");
        for (x, y) in [(cx, FALLS_Y), (cx - 4, FALLS_Y), (cx, FALLS_Y + FALLS_H + 1)] { assert_eq!(old[y * MAP_W + x], at(x, y), "seed {seed} at {x},{y}"); }
        assert!(!super::super::terrain::in_home(cx - 9, FALLS_Y + 5), "outside the farmer's own ground");
    }
}
