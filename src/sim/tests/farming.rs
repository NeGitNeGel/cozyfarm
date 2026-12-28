//! Crops, fields, potatoes, the orchard, garden beds and farm buildings that help growth.

use super::*;

/// The greenhouse no longer warms the whole field: outdoor crops stand still in winter, its own beds grow.
#[test]
fn greenhouse_grows_its_own_beds_not_the_field() {
    let mut w = World::new(1);
    w.time = DAY * (SEASON_DAYS * 3 + 2) as f64 + DAY * 0.5;
    w.last_day = w.day();
    w.agent.wood = 5;
    w.set(Building::Greenhouse.site(), Tile::Greenhouse);
    w.set((0, 0), Tile::Crop { growth: 0.5, kind: CropKind::Carrot });
    w.greenhouse[0] = Tile::Crop { growth: 0.5, kind: CropKind::Carrot };
    w.agent.task = Some(Task { act: Act::Wander, target: (20, 12), work: 999.0 });
    for _ in 0..20 { w.step(0.05); }
    assert!(matches!(w.map[0], Tile::Crop { growth, .. } if growth < 0.55), "{:?}", w.map[0]);
    assert!(matches!(w.greenhouse[0], Tile::Crop { growth, .. } if growth > 0.55), "{:?}", w.greenhouse[0]);
}

#[test]
fn finds_and_grows_potatoes() {
    let mut w = World::new(7);
    run_days(&mut w, (SEASON_DAYS * 4) as f64); // a full year; finding seeds is luck
    println!("potatoes={} potato_seeds={} carrots={}", w.agent.potatoes, w.agent.potato_seeds, w.agent.carrots);
    assert!(w.agent.potatoes > 0, "should find potato seeds and harvest potatoes");
}

#[test]
fn potatoes_grow_slower_but_fill_more() {
    assert!(CropKind::Potato.speed() < CropKind::Carrot.speed());
    assert!(CropKind::Potato.food() > CropKind::Carrot.food());
}

#[test]
fn flower_garden_makes_sleep_more_restful() {
    let rest = |beds: u32| {
        let mut w = World::new(7);
        w.story.on = false;
        w.agent.beds = beds;
        w.agent.energy = 10.0;
        w.agent.x = HOUSE.0 as f32 + 0.5; w.agent.y = HOUSE.1 as f32 + 0.5;
        w.agent.task = Some(Task { act: Act::Sleep, target: HOUSE, work: 1e9 });
        w.time = DAY * 0.9; w.last_day = w.day();
        for _ in 0..100 { w.step(0.1); }
        w.agent.energy
    };
    assert!(rest(MAX_BEDS) > rest(0) * 1.1, "{} vs {}", rest(MAX_BEDS), rest(0));
}

#[test]
fn crops_do_not_grow_in_winter_and_ripe_ones_rot() {
    let mut w = World::new(1);
    w.time = DAY * (SEASON_DAYS * 3) as f64 + DAY * 0.3; // winter
    w.last_day = w.day();
    w.set((0, 0), Tile::Crop { growth: 0.5, kind: CropKind::Carrot });
    w.set((1, 0), Tile::Crop { growth: RIPE + WITHER - 0.0001, kind: CropKind::Carrot });
    w.agent.task = Some(Task { act: Act::Wander, target: (20, 12), work: 999.0 });
    for _ in 0..20 { w.step(0.05); }
    assert_eq!(w.map[0], Tile::Crop { growth: 0.5, kind: CropKind::Carrot }, "winter must freeze growth");
    assert_eq!(w.map[1], Tile::Soil, "over-ripe crop must rot");
    assert_eq!(w.withered, 1);
}

#[test]
fn moist_soil_speeds_growth() {
    let grow = |water: f32| {
        let mut w = World::new(1);
        w.time = DAY * 9.5; // a summer noon
        w.last_day = w.day();
        w.soil_water = water;
        w.set((0, 0), Tile::Crop { growth: 0.0, kind: CropKind::Carrot });
        w.agent.task = Some(Task { act: Act::Wander, target: (20, 12), work: 999.0 });
        for _ in 0..10 { w.step(0.05); }
        match w.map[0] { Tile::Crop { growth, .. } => growth, _ => panic!() }
    };
    assert!(grow(0.8) > grow(0.0) * 1.4);
}

#[test]
fn storms_flatten_a_crop() {
    let mut w = World::new(3);
    w.set((10, 10), Tile::Crop { growth: 0.5, kind: CropKind::Carrot });
    w.storm_damage();
    assert_eq!(w.tile(10, 10), Tile::Soil);
    assert_eq!(w.storm_losses, 1);
    w.storm_damage(); // no crops left: nothing happens
    assert_eq!(w.storm_losses, 1);
}

#[test]
fn well_speeds_growth() {
    let grow = |well: bool| {
        let mut w = World::new(1);
        w.time = DAY * 9.5; // a dry summer noon
        w.last_day = w.day();
        w.weather = Weather::Sunny;
        w.soil_water = 0.0;
        if well { w.set(Building::Well.site(), Tile::Well); }
        w.set((0, 0), Tile::Crop { growth: 0.0, kind: CropKind::Carrot });
        w.agent.task = Some(Task { act: Act::Wander, target: (20, 12), work: 999.0 });
        for _ in 0..40 { w.step(0.05); }
        match w.map[0] { Tile::Crop { growth, .. } => growth, _ => panic!() }
    };
    assert!(grow(true) > grow(false) * 1.2);
}

#[test]
fn windmill_makes_meals_more_filling() {
    let eat = |mill: bool| {
        let mut w = World::new(1);
        if mill { w.set(Building::Windmill.site(), Tile::Windmill); }
        w.agent.food = 10.0; w.agent.carrots = 3; w.agent.eggs = 0; w.agent.potatoes = 0;
        w.perform(Task { act: Act::Eat, target: (0, 0), work: 0.0 });
        w.agent.food
    };
    assert!(eat(true) > eat(false));
}

#[test]
fn lays_out_flower_beds_one_per_day() {
    let mut w = World::new(7);
    w.agent.hoe = true; w.agent.axe = true; w.agent.wood = 50;
    for b in ALL_BUILDINGS { w.set(b.site(), b.tile()); }
    w.time = DAY * 18.5; // day 19: one bed due
    assert!(w.next_bed().is_some());
    let site = w.next_bed().unwrap();
    w.perform(Task { act: Act::Garden, target: site, work: 0.0 });
    assert_eq!((w.agent.beds, w.tile(site.0, site.1), w.agent.wood), (1, Tile::Garden, 49));
    assert!(w.next_bed().is_none(), "only one bed per day");
    w.time += DAY;
    assert!(w.next_bed().is_some_and(|s| s != site));
    assert!(World::load(&w.save()).unwrap().agent.beds == 1);
}

#[test]
fn endgame_idles_less_with_beds() {
    // the bed rhythm of a Classic farm: the story's errands (a walk to the village or the hill) cost a few days
    let mut w = World::new(7);
    w.story.on = false;
    run_days(&mut w, 60.0);
    assert!(w.agent.beds >= 20, "beds={}", w.agent.beds);
    assert_eq!(w.agent.faints, 0);
}

/// A full larder stops the field from growing: more crops than can be eaten only rot.
#[test]
fn field_goal_shrinks_with_a_full_larder() {
    let mut w = World::new(1);
    w.agent.harvested = 200;
    w.agent.carrots = 5;
    assert_eq!(w.field_goal(), 40);
    w.agent.carrots = 25;
    assert_eq!(w.field_goal(), 20);
    w.agent.carrots = 45;
    assert_eq!(w.field_goal(), 12);
}

/// Orchard: saplings grow into trees, bear fruit only in autumn, and the farmer picks and eats it.
#[test]
fn orchard_grows_bears_fruit_and_feeds() {
    let mut w = World::new(1);
    for b in ALL_BUILDINGS { w.set(b.site(), b.tile()); }
    w.agent.wood = 6;
    w.time = DAY * 29.5; // day 30: due = 8 trees but wood allows 3
    let mut planted = 0;
    while let Some(site) = w.next_sapling() {
        w.perform(Task { act: Act::Orchard, target: site, work: 0.0 });
        planted += 1;
    }
    assert_eq!(planted, 3);
    assert_eq!(w.agent.wood, 0);
    for _ in 0..40 { w.grow_orchard(); }
    assert_eq!(w.count(|t| t == Tile::Sapling), 0, "saplings must mature");
    assert_eq!(w.ripe_apple(), None, "no fruit outside autumn");
    w.time = DAY * (2 * SEASON_DAYS + 5) as f64 + DAY * 0.5; // early autumn
    for _ in 0..40 { w.grow_orchard(); }
    let tree = w.ripe_apple().expect("autumn fruit");
    w.perform(Task { act: Act::Orchard, target: tree, work: 0.0 });
    assert_eq!(w.agent.apples, 2);
    assert_eq!(w.tile(tree.0, tree.1), Tile::Apple { ripe: false });
    assert_eq!(w.agent.stock(), 3, "apples count as food (plus the starting carrot)");
    w.agent.food = 50.0;
    w.perform(Task { act: Act::Eat, target: (0, 0), work: 0.0 });
    assert_eq!((w.agent.apples, w.agent.food), (1, 70.0));
    let w2 = World::load(&w.save()).unwrap();
    assert_eq!((w2.agent.apples, w2.agent.trees), (1, 3));
    assert_eq!(w2.count(|t| matches!(t, Tile::Apple { .. })), 3);
}

#[test]
fn full_larder_caps_the_field_goal() {
    let mut w = World::new(1);
    w.agent.harvested = 200;
    let open = w.field_goal();
    w.agent.carrots = 25;
    let some = w.field_goal();
    w.agent.carrots = 45;
    let full = w.field_goal();
    assert!(open > some && some > full && full == 12, "{open} {some} {full}");
}

/// Stored carrots spoil in the warm months unless a chest keeps them; winter cold preserves them.
#[test]
fn stored_carrots_spoil_unless_chest_or_winter() {
    let spoil = |day: u32, chest: bool| {
        let mut w = World::new(7);
        w.time = (day as f64 - 1.0) * DAY + 1.0;
        w.weather = Weather::Sunny;
        w.agent.carrots = 40;
        if chest { let (x, y) = Building::Chest.site(); w.map[y * MAP_W + x] = Building::Chest.tile(); }
        w.start_day();
        w.agent.carrots
    };
    assert!(spoil(18, false) < 40, "spring carrots spoil");
    assert_eq!(spoil(18, true), 40, "a chest keeps them");
    assert_eq!(spoil(3 * SEASON_DAYS + 4, false), 40, "winter cold preserves them");
}

#[test]
fn the_windmill_brings_a_second_field_of_wheat_flour_and_bread() {
    for seed in [7, 42] {
        let mut w = World::new(seed);
        w.story.on = false;
        let (mut flour, mut wheat_seen) = (0, false);
        for _ in 0..60 {
            run_days(&mut w, 1.0);
            flour = flour.max(w.agent.flour);
            wheat_seen |= w.map.iter().any(|t| matches!(t, Tile::Crop { kind: CropKind::Wheat, .. }));
        }
        assert!(w.has(Building::Windmill), "seed {seed}: no windmill");
        assert!(wheat_seen && flour > 0, "seed {seed}: wheat {wheat_seen}, flour {flour}");
        // wheat grows only on the second field, food crops never there; the field count leaves the second field out
        for y in 0..MAP_H { for x in 0..MAP_W {
            if let Tile::Crop { kind, .. } = w.tile(x, y) { assert_eq!(matches!(kind, CropKind::Wheat | CropKind::Pumpkin), in_field2(x, y), "seed {seed}: {kind:?} at {x},{y}"); }
        } }
        let second = (0..FIELD2.2 * FIELD2.3).map(field2_site).filter(|&(x, y)| matches!(w.tile(x, y), Tile::Soil | Tile::Crop { .. })).count();
        assert!(second >= 4, "seed {seed}: second field only {second} tiles"); // dug as the wheat needs it (no digging in frozen ground)
        assert_eq!(w.field_size(), field(&w) - second);
        assert!(w.agent.faints == 0, "seed {seed}: fainted");
        // bread is for winter, when nothing that spoils is left to cook: one flour less, one meal more
        let mut loaves = 0;
        while w.time < 4.0 * SEASON_DAYS as f64 * DAY {
            let had = (w.agent.flour, w.agent.meals);
            w.step(0.05);
            if (w.agent.flour + 1, w.agent.meals) == (had.0, had.1 + 1) { loaves += 1; }
        }
        assert!(loaves > 0, "seed {seed}: no bread all winter");
    }
}

#[test]
fn the_mill_grinds_two_grain_into_flour_and_keeps_seed() {
    let mut w = World::new(7);
    w.place(Building::Windmill);
    w.agent.wheat = 3;
    w.perform(Task { act: Act::Mill, target: Building::Windmill.site(), work: 0.0 });
    assert_eq!((w.agent.wheat, w.agent.flour), (1, 1));
    assert!(!w.can_mill(), "the last grain is kept for sowing");
    // bread is baked when nothing spoils
    w.agent.house_lvl = 1;
    w.perform(Task { act: Act::Cook, target: HOUSE, work: 0.0 });
    assert_eq!((w.agent.flour, w.agent.meals), (0, 1));
}

#[test]
fn pumpkins_sown_in_summer_ripen_by_autumn_keep_and_win_the_contest() {
    let mut w = World::new(7);
    let (mut sown_day, mut picked_day) = (0, 0);
    let mut picked = 0;
    for _ in 0..50 {
        // picks are counted as they happen: a hungry farmer may eat one the same day
        let end = w.time + DAY;
        while w.time < end { let before = w.agent.pumpkins; w.step(0.05); if w.agent.pumpkins > before { picked += 1; } }
        let mut growing = false;
        for y in 0..MAP_H { for x in 0..MAP_W { if let Tile::Crop { kind: CropKind::Pumpkin, .. } = w.tile(x, y) {
            assert!(in_field2(x, y));
            growing = true;
        } } }
        if growing && sown_day == 0 { sown_day = w.day(); }
        if w.agent.pumpkins > 0 && picked_day == 0 { picked_day = w.day(); }
    }
    assert!(sown_day > 0 && season_of(sown_day) == Season::Summer, "sown on day {sown_day}");
    assert!(picked_day >= sown_day + 4, "ripe too fast: sown {sown_day}, picked {picked_day}");
    assert!(picked >= 2, "only {picked} pumpkins picked"); // of three sown (a storm or crow may take one)
    // stored pumpkins do not spoil overnight, and the harvest festival pays for them
    let mut w = World::new(7);
    w.agent.pumpkins = 5; w.agent.harvested = 1;
    w.time = DAY * (FESTIVALS[2].1 - 2) as f64 + DAY * 0.9; // the evening before the harvest festival
    w.last_day = w.day();
    let before = w.agent.coins;
    run_days(&mut w, 0.2);
    assert!(w.festival_today());
    assert_eq!(w.agent.pumpkins, 5);
    assert!(w.agent.coins >= before + 4 + 2 * 5, "contest prize missing: {} -> {}", before, w.agent.coins);
}
