//! Save/load, old-save migration and determinism.

use super::*;

#[test]
fn save_load_roundtrip() {
    let mut w = World::new(7);
    run_days(&mut w, 9.0);
    let bytes = w.save();
    println!("save size = {} bytes", bytes.len());
    let mut l = World::load(&bytes).expect("valid save must load");
    assert_eq!(l.map, w.map);
    assert_eq!(l.time, w.time);
    assert_eq!((l.agent.carrots, l.agent.seeds, l.agent.wood, l.agent.hoe, l.chickens),
               (w.agent.carrots, w.agent.seeds, w.agent.wood, w.agent.hoe, w.chickens));
    assert_eq!(l.save(), bytes, "re-saving a loaded world must be identical");
    assert_eq!(l.diary, w.diary, "the diary must survive a save");
    assert_eq!(l.agent.fish, w.agent.fish);
    assert!(!l.diary.is_empty());
    // the loaded world keeps running
    run_days(&mut l, 1.0);
    assert!(World::load(b"nope").is_none());
    assert!(World::load(&bytes[..bytes.len() - 1]).is_none(), "truncated save must be rejected");
}

#[test]
fn late_game_save_keeps_every_extension_field() {
    let mut w = World::new(7);
    run_days(&mut w, 60.0);
    let a = &w.agent;
    assert!(a.beds > 0 && a.trees > 0 && a.house_lvl > 0, "late run should have reached the long goals: beds={} trees={} house={}", a.beds, a.trees, a.house_lvl);
    let mut l = World::load(&w.save()).expect("valid save must load");
    let (b, c) = (&w.agent, &l.agent);
    assert_eq!((b.coins, b.house_lvl, b.steel, b.honey, b.beds, b.trees, b.apples, b.memory.crow_lessons),
               (c.coins, c.house_lvl, c.steel, c.honey, c.beds, c.trees, c.apples, c.memory.crow_lessons));
    assert_eq!(b.fish_xp as u32, c.fish_xp as u32);
    // the current task is not saved, so the paths may differ, but the loaded world keeps thriving
    run_days(&mut l, 3.0);
    assert_eq!(l.agent.faints, 0);
    assert!(l.agent.beds >= w.agent.beds);
}

#[test]
fn old_saves_without_the_extension_still_load() {
    let mut w = World::new(7);
    w.story.on = false; // a Classic farm: no story scene interrupts
    run_days(&mut w, 3.0);
    w.agent.fish = 3;
    let bytes = w.save();
    let old = &bytes[..bytes.len() - (1 + (36 + GH_PLOTS) * 4)]; // drop the extension block
    let l = World::load(old).expect("pre-extension save must load");
    assert_eq!((l.agent.fish, l.agent.coins, l.agent.house_lvl), (0, 0, 0));
    assert_eq!(World::load(&bytes).unwrap().agent.fish, 3);
}

#[test]
fn truncated_or_corrupt_saves_never_panic() {
    let mut w = World::new(3);
    run_days(&mut w, 4.0);
    let bytes = w.save();
    for n in (0..bytes.len()).step_by(7) { let _ = World::load(&bytes[..n]); }
    let mut bad = bytes.clone();
    for i in (0..bad.len()).step_by(11) { bad[i] = bad[i].wrapping_mul(31).wrapping_add(7); }
    let _ = World::load(&bad);
    assert!(World::load(&bytes).is_some());
}

#[test]
fn same_seed_gives_the_same_world() {
    let run = || { let mut w = World::new(5); run_days(&mut w, 12.0); w.save() };
    assert_eq!(run(), run(), "simulation must be deterministic");
}

#[test]
fn different_seeds_differ_and_zero_dt_is_a_no_op() {
    let mut a = World::new(1);
    let b = World::new(2);
    assert_ne!(a.save(), b.save(), "the seed must shape the world");
    run_days(&mut a, 2.0);
    let before = a.save();
    for _ in 0..50 { a.step(0.0); }
    assert_eq!(before, a.save(), "a zero time step must change nothing");
}

/// Fishing is a skill too: practice raises the market price of the catch
/// (not the speed: faster fishing just shifted spare time into wandering).
#[test]
fn fishing_skill_grows_and_is_saved() {
    let mut w = World::new(1);
    for _ in 0..90 { w.perform(Task { act: Act::Fish, target: DOCK, work: 0.0 }); }
    assert!(level(w.agent.fish_xp) >= 4, "90 casts should reach level 4, got {}", level(w.agent.fish_xp));
    assert_eq!(World::load(&w.save()).unwrap().agent.fish_xp, 90.0);
    assert!(fish_price(level(w.agent.fish_xp)) > fish_price(1), "a practiced angler sells dearer");
}

/// Saving a loaded save gives the same bytes (no field is lost or reordered), and the file stays tiny.
#[test]
fn save_is_stable_and_small() {
    let mut w = World::new(11);
    for days in [3.0, 20.0, 40.0] {
        run_days(&mut w, days);
        let a = w.save();
        let b = World::load(&a).expect("loads").save();
        assert_eq!(a, b, "day {}", w.day());
        assert!(a.len() < 24000, "save is {} bytes", a.len()); // 60 diary lines of up to 255 chars and the run-length map
    }
}

#[test]
fn the_task_in_hand_survives_a_save() {
    let mut w = World::new(7);
    run_days(&mut w, 2.3);
    if w.agent.task.is_none() { w.step(0.05); }
    let t = w.agent.task.expect("busy at midday");
    let l = World::load(&w.save()).unwrap();
    let u = l.agent.task.expect("task restored");
    assert_eq!((u.act, u.target, u.work), (t.act, t.target, t.work));
    // an idle farmer stays idle
    w.agent.task = None;
    assert!(World::load(&w.save()).unwrap().agent.task.is_none());
}

#[test]
fn the_same_seed_gives_the_same_world_and_seeds_differ() {
    assert!(World::new(5).map == World::new(5).map);
    assert!(World::new(5).map != World::new(6).map);
    let w = World::new(5);
    assert_eq!(w.tile(HOUSE.0, HOUSE.1), Tile::House);
    assert!(in_home(HOUSE.0, HOUSE.1) && in_home(DOCK.0, DOCK.1));
}

/// A save from before the big map (CFS1, 48x28, house at (22, 12)) loads with its farm moved onto today's house:
/// fields, buildings and the farmer keep their places relative to the house; the wild land is the new one.
#[test]
fn old_small_saves_move_into_the_middle_of_the_big_map() {
    let mut b = b"CFS1".to_vec();
    b.extend_from_slice(&(5.5 * DAY).to_le_bytes());
    b.push(0);
    for v in [0u32, 2, 12345, 6] { b.extend_from_slice(&v.to_le_bytes()); }
    for i in 0..48 * 28 {
        let (x, y) = (i % 48, i / 48);
        b.push(match (x, y) { (22, 12) => 4, (28, 16) => 2, (23, 13) => 9, (2, 2) => 5, _ => 0 });
    }
    for v in [24.0f32, 14.0, 80.0, 70.0, 100.0, 5.0, 3.0, 0.0] { b.extend_from_slice(&v.to_le_bytes()); }
    for v in [3u32, 1, 9, 0, 0, 2, 0, 1, 1, 0, 0] { b.extend_from_slice(&v.to_le_bytes()); }
    b.extend_from_slice(&[1, 0, 0]);
    let w = World::load(&b).expect("old save loads");
    let (ox, oy) = (HOUSE.0 - 22, HOUSE.1 - 12);
    assert_eq!(w.tile(HOUSE.0, HOUSE.1), Tile::House);
    assert_eq!(w.tile(28 + ox, 16 + oy), Tile::Soil);
    // the coop stood beside the house; the farmyard layout moves it to its own spot
    assert_eq!(w.tile(23 + ox, 13 + oy), Tile::Grass);
    assert!(w.has(Building::Coop));
    assert!(Building::Coop.tiles().skip(1).all(|(x, y)| w.tile(x, y) == Tile::Wall));
    assert!(house_tiles().all(|(x, y)| w.tile(x, y) == Tile::Wall));
    assert_eq!((w.agent.x, w.agent.y), (24.0 + ox as f32, 14.0 + oy as f32));
    assert_eq!((w.chickens, w.agent.wood, w.day()), (2, 1, 6));
    assert_eq!(w.field_size(), 1);
    // and it saves in today's format and loads again unchanged
    let again = World::load(&w.save()).expect("resaved");
    assert!(again.map == w.map);
}

/// A big-map save from before the farmyard layout (no layout field) moves its buildings from beside the house
/// to their new sites, keeps the rest of the farm, and saves with the layout done.
#[test]
fn saves_from_before_the_farmyard_move_their_buildings() {
    let mut w = World::new(9);
    w.story.on = false; // a Classic farm: no story scene interrupts
    // an old-style farm: buildings on their old one-tile spots, no house walls
    for p in house_tiles() { w.set(p, Tile::Grass); }
    for b in ALL_BUILDINGS { for p in b.tiles() { w.set(p, Tile::Grass); } }
    for b in [Building::Chest, Building::Coop, Building::Well] { w.set(b.old_site(), b.tile()); }
    w.set((HOUSE.0 + 5, HOUSE.1 + 5), Tile::Soil);
    let bytes = w.save();
    let cut = &bytes[..bytes.len() - (6 + 4 + GH_PLOTS) * 4]; // drop fields 26.. (the layout, wheat, flour, pumpkins, crafts, climate)
    let mut old = cut.to_vec();
    let count_at = old.len() - 26 * 4 - 1;
    assert_eq!(old[count_at] as usize, 36 + GH_PLOTS);
    old[count_at] = 26;
    let l = World::load(&old).expect("loads");
    for b in [Building::Chest, Building::Coop, Building::Well] {
        assert!(l.has(b), "{} moved", b.label());
        let o = b.old_site();
        let now = if house_tiles().any(|p| p == o) { Tile::Wall } else { Tile::Grass };
        if !b.tiles().any(|p| p == o) { assert_eq!(l.tile(o.0, o.1), now, "{} old spot", b.label()); }
    }
    assert!(!l.has(Building::Barn));
    assert_eq!(l.tile(HOUSE.0 + 5, HOUSE.1 + 5), Tile::Soil);
    assert!(house_tiles().all(|(x, y)| l.tile(x, y) == Tile::Wall));
    let again = World::load(&l.save()).unwrap();
    assert!(again.map == l.map);
}

#[test]
fn an_old_save_full_of_rocks_clears_up_within_weeks() {
    let mut w = World::new(7);
    // a save from before the cap: rocks on most of the wild grass around the farm, flowers everywhere else
    let mut k = 0;
    for y in HOME.1..HOME.1 + HOME.3 {
        for x in HOME.0..HOME.0 + HOME.2 {
            if w.tile(x, y) == Tile::Grass && !reserved(x, y) && dist(HOUSE.0 as f32, HOUSE.1 as f32, (x, y)) > 4.0 {
                k += 1;
                w.set((x, y), if k % 3 == 0 { Tile::Rock } else { Tile::Flower });
            }
        }
    }
    let mut w = World::load(&w.save()).unwrap();
    let before = w.wild_counts();
    assert!(before[0] > 200 && before[2] > 400, "{before:?}");
    run_days(&mut w, 2.0);
    let n = w.wild_counts();
    assert!(n[0] < before[0] && n[0] > WILD_CAP[0], "fades slowly, not all at once: {n:?}");
    run_days(&mut w, 18.0);
    let n = w.wild_counts();
    for (k, c) in WILD_CAP.iter().enumerate() { assert!(n[k] <= *c, "after 20 days: {n:?}"); }
    assert_eq!(w.agent.faints, 0);
}

#[test]
fn wheat_and_flour_survive_a_save() {
    let mut w = World::new(7);
    w.agent.wheat = 5; w.agent.flour = 4;
    let p = field2_site(0);
    w.set(p, Tile::Crop { growth: 1.0, kind: CropKind::Wheat });
    let l = World::load(&w.save()).unwrap();
    assert_eq!((l.agent.wheat, l.agent.flour), (5, 4));
    assert_eq!(l.tile(p.0, p.1), Tile::Crop { growth: 1.0, kind: CropKind::Wheat });
    assert_eq!(l.field_size(), w.field_size());
}

#[test]
fn pumpkins_survive_a_save() {
    let mut w = World::new(7);
    w.agent.pumpkins = 3; w.agent.pumpkin_seeds = 2;
    let p = field2_site(1);
    w.set(p, Tile::Crop { growth: 0.5, kind: CropKind::Pumpkin });
    let l = World::load(&w.save()).unwrap();
    assert_eq!((l.agent.pumpkins, l.agent.pumpkin_seeds), (3, 2));
    assert_eq!(l.tile(p.0, p.1), Tile::Crop { growth: 0.5, kind: CropKind::Pumpkin });
}

/// A farm saved when the house was three tiles wide gets today's footprints: the chest and barn step aside with what
/// they hold, the walls of yard, village and Windmere are drawn again, nothing else is lost, and loading twice changes nothing.
#[test]
fn saves_from_before_the_wide_house_get_todays_footprints() {
    for (seed, story) in [(7, true), (42, false)] {
        let mut w = World::new(seed);
        w.story.on = story;
        if !story { w.layout = 2; }
        // as it stood then: three tiles of house, the chest right beside it, a barn of three tiles, a slimmer mill
        for p in house_tiles().filter(|p| p.0.abs_diff(HOUSE.0) == 2) { w.set(p, Tile::Grass); }
        w.set((HOUSE.0 + 2, HOUSE.1), Tile::Chest);
        for i in 0..3 { for j in 0..2 { w.set((HOUSE.0 - 8 + i, HOUSE.1 - 2 - j), Tile::Wall); } }
        w.set((HOUSE.0 - 8, HOUSE.1 - 2), Tile::Barn);
        w.set(Building::Windmill.site(), Tile::Windmill);
        let (tx, ty) = super::super::terrain::TOBIAS;
        w.set((tx + 4, ty), Tile::Grass);
        w.set((HOUSE.0 + 3, HOUSE.1 - 1), Tile::Tree);
        w.set((HOUSE.0 + 6, HOUSE.1 + 5), Tile::Soil);
        (w.agent.carrots, w.agent.x, w.agent.y) = (17, HOUSE.0 as f32 - 1.5, HOUSE.1 as f32 + 0.5);
        let l = World::load(&w.save()).expect("loads");
        for b in [Building::Chest, Building::Barn, Building::Windmill] {
            assert!(l.has(b), "seed {seed}: {} stands", b.label());
            assert!(b.tiles().skip(1).all(|(x, y)| l.tile(x, y) == Tile::Wall), "seed {seed}: {} has its walls", b.label());
        }
        assert!(house_tiles().all(|(x, y)| l.tile(x, y) == Tile::Wall));
        assert_eq!(l.map.iter().filter(|t| matches!(t, Tile::Chest | Tile::Barn)).count(), 2, "seed {seed}: one chest, one barn");
        assert_eq!(l.tile(HOUSE.0 + 3, HOUSE.1 - 1), Tile::Grass);
        assert_eq!(l.tile(HOUSE.0 + 6, HOUSE.1 + 5), Tile::Soil);
        assert_eq!(l.tile(tx + 4, ty) == Tile::Wall, story, "only a story farm has Tobias's cottage redrawn");
        assert_eq!(l.agent.carrots, 17);
        assert_ne!(l.tile(l.agent.x as usize, l.agent.y as usize), Tile::Wall, "seed {seed}: Wren is not walled in");
        assert!(World::load(&l.save()).unwrap().map == l.map);
    }
}
