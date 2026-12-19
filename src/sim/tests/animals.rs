//! Fishing, chickens, bees, crows, foxes, the barn cow and foraging.

use super::*;

#[test]
fn builds_a_barn_in_year_two_and_the_cow_makes_cheese() {
    let mut w = World::new(7);
    run_days(&mut w, 40.0);
    assert!(w.has(Building::Barn), "barn by day 40");
    assert!(World::load(&w.save()).unwrap().has(Building::Barn));
    // every other day outside winter the cow adds a cheese
    let mut v = World::new(7);
    v.set(Building::Barn.site(), Tile::Barn);
    v.time = DAY * 2.0 - 0.05; // the end of day 2; day 3 starts next
    v.last_day = 2;
    let m = v.agent.meals;
    v.time = DAY * 3.0; v.step(0.05); // day 4 dawns: even
    assert_eq!(v.agent.meals, m + 1);
}

#[test]
fn keeps_chickens_and_collects_eggs() {
    let mut w = World::new(7);
    run_days(&mut w, 21.0);
    println!("coop={} fence={} chickens={} eggs={}", w.has(Building::Coop), w.has(Building::Fence), w.chickens, w.agent.eggs);
    assert!(w.has(Building::Coop), "should build a coop within 3 weeks");
    assert!(w.chickens > 0, "flock should survive");
}

#[test]
fn fence_stops_foxes() {
    let mut w = World::new(3);
    w.set(Building::Coop.site(), Tile::Coop);
    w.set(Building::Fence.site(), Tile::Fence);
    w.chickens = 4;
    w.agent.seeds = 1000;
    for _ in 0..30 { w.last_day = 0; w.tend_chickens(); }
    assert!(w.chickens >= 4, "fenced chickens must never be taken");
    w.set(Building::Fence.site(), Tile::Grass);
    w.chickens = 4;
    w.agent.seeds = 0; // no breeding
    for _ in 0..30 { w.tend_chickens(); }
    assert!(w.chickens < 4, "without a fence a fox should strike within 30 nights");
}

#[test]
fn fishes_in_spare_time_and_eats_fish() {
    let mut w = World::new(7);
    assert_eq!(w.tile(POND.0, POND.1), Tile::Pond);
    assert_eq!(w.tile(DOCK.0, DOCK.1), Tile::Grass);
    run_days(&mut w, 6.0);
    assert!(w.act_time.iter().sum::<f32>() > 0.0);
    let mut w = World::new(7);
    let mut caught = 0u32;
    for _ in 0..(DAY * 8.0 / 0.05) as usize {
        w.step(0.05);
        caught = caught.max(w.agent.fish);
    }
    assert!(caught > 0, "never caught a fish");
    // fish are eaten like eggs and spoil overnight
    w.agent.fish = 9; w.agent.food = 50.0; w.agent.task = None;
    let before = w.agent.food;
    w.perform(Task { act: Act::Eat, target: (20, 12), work: 0.0 });
    assert!(w.agent.fish == 8 && w.agent.food > before);
}

#[test]
fn crows_raid_until_the_scarecrow_stands() {
    let raid = |scarecrow: bool| {
        let mut w = World::new(9);
        w.time = DAY * 12.0; // summer-ish day 13
        for x in 0..10 { w.set((x, 3), Tile::Crop { growth: 0.5, kind: CropKind::Carrot }); }
        if scarecrow { w.set(Building::Scarecrow.site(), Tile::Scarecrow); }
        for _ in 0..30 { w.raid_crows(); }
        (w.crow_losses, field(&w), w.field_size())
    };
    let (lost, f, counter) = raid(false);
    assert!(lost >= 5 && f == counter, "lost={lost}");
    let (lost, _, _) = raid(true);
    assert_eq!(lost, 0);
}

#[test]
fn bees_make_honey_that_sells() {
    let mut w = World::new(5);
    w.set(Building::Beehive.site(), Tile::Beehive);
    w.time = DAY * 13.0; // mid-spring
    run_days(&mut w, 3.0);
    assert!(w.agent.honey >= 2, "bees should make honey in spring: {}", w.agent.honey);
    w.agent.honey = 3;
    w.agent.carrots = 0; w.agent.potatoes = 0;
    assert_eq!(w.surplus().4, 3);
    w.time = (w.day() as f64 / 5.0).floor() * 5.0 * DAY + 2.0 * DAY + 1.0; // not a trader day
    assert!(!w.trader_today());
    let before = w.agent.coins;
    let (mx, my) = Building::Market.site();
    w.perform(Task { act: Act::Sell, target: (mx, my), work: 0.0 });
    assert_eq!(w.agent.coins, before + 3 * HONEY_PRICE);
    assert_eq!(w.agent.honey, 0);
    let loaded = World::load(&w.save()).unwrap();
    assert!(loaded.has(Building::Beehive));
}

/// A crow raid teaches the farmer to build the scarecrow before its usual day.
#[test]
fn crow_raid_makes_scarecrow_urgent() {
    let mut w = World::new(1);
    for b in ALL_BUILDINGS {
        if b == Building::Scarecrow { break; }
        w.set(b.site(), b.tile());
    }
    w.time = DAY * 10.5; // crows are out, the scarecrow is not due until day 12
    assert_eq!(w.next_building(), None);
    w.set((30, 20), Tile::Crop { growth: 1.0, kind: CropKind::Carrot });
    for _ in 0..40 { w.raid_crows(); if w.crow_losses > 0 { break; } }
    assert_eq!(w.agent.memory.crow_lessons, 1);
    assert_eq!(w.next_building(), Some(Building::Scarecrow));
    let w2 = World::load(&w.save()).unwrap();
    assert_eq!(w2.agent.memory.crow_lessons, 1, "lesson survives a save");
}

/// A beginner never lands a golden fish; a practiced angler sometimes does, and the count is saved.
#[test]
fn golden_fish_need_skill_and_pay_coins() {
    let mut w = World::new(3);
    for _ in 0..39 { w.perform(Task { act: Act::Fish, target: DOCK, work: 0.0 }); }
    assert_eq!((level(w.agent.fish_xp), w.agent.golden), (GOLDEN_FISH_LEVEL - 1, 0), "a beginner catches none");
    let mut v = World::new(3);
    v.agent.fish_xp = 1000.0;
    for _ in 0..200 { v.perform(Task { act: Act::Fish, target: DOCK, work: 0.0 }); }
    assert!(v.agent.golden >= 3, "200 casts should land a few, got {}", v.agent.golden);
    assert_eq!(v.agent.coins, v.agent.golden * GOLDEN_FISH_COINS);
    assert_eq!(World::load(&v.save()).unwrap().agent.golden, v.agent.golden);
}

#[test]
fn fishing_needs_light_calm_and_room_in_the_basket() {
    let score = |setup: &dyn Fn(&mut World)| {
        let mut w = World::new(1);
        w.last_day = w.day(); w.time = DAY * 0.4; w.agent.food = 90.0; w.agent.energy = 90.0;
        setup(&mut w);
        w.decide();
        w.agent.scores.iter().find(|s| s.0 == Act::Fish).unwrap().1
    };
    assert!(score(&|_| {}) > 0.0, "daytime fishing is on");
    assert_eq!(score(&|w| w.time = DAY * 0.95), 0.0, "no fishing in the dark without a lantern");
    assert!(score(&|w| { w.time = DAY * 0.95; w.set(Building::Lantern.site(), Tile::Lantern); }) > 0.0, "a lantern allows night fishing");
    assert_eq!(score(&|w| w.agent.fish = 6), 0.0, "a full basket stops fishing");
}

/// The flock never outgrows the coop cap and eggs never pile up past 12.
#[test]
fn flock_and_eggs_stay_capped() {
    let mut w = World::new(1);
    for _ in 0..40 {
        w.chickens = MAX_CHICKENS;
        w.agent.seeds = 50;
        w.time += DAY;
        w.start_day();
        w.chickens = w.chickens.max(1);
        assert!(w.chickens <= MAX_CHICKENS);
        assert!(w.agent.eggs <= 12);
    }
}

#[test]
fn autumn_foraging_finds_mushrooms() {
    let eaten = |day: u32| {
        let mut w = World::new(3);
        w.time = (day as f64 - 1.0) * DAY + 1.0;
        let mut gain = 0.0;
        for k in 0..60 {
            w.agent.food = 50.0;
            let target = (10 + k % 20, 10);
            w.map[target.1 * MAP_W + target.0] = Tile::Flower;
            w.perform(Task { act: Act::Forage, target, work: 0.0 });
            gain += w.agent.food - 50.0;
        }
        gain
    };
    assert!(eaten(3 * SEASON_DAYS - 2) > 100.0, "autumn forage yields mushrooms");
    assert_eq!(eaten(2), 0.0);
}

#[test]
fn eating_and_fishing_give_back_energy() {
    let mut w = World::new(7);
    w.agent.carrots = 3; w.agent.food = 30.0; w.agent.energy = 40.0; w.agent.task = None;
    w.perform(Task { act: Act::Eat, target: (20, 12), work: 0.0 });
    assert!(w.agent.energy > 40.0 + 5.0, "a meal should pick the farmer up: {}", w.agent.energy);
    let e = w.agent.energy;
    w.perform(Task { act: Act::Fish, target: DOCK, work: 0.0 });
    assert!((w.agent.energy - (e + FISH_ENERGY)).abs() < 0.01, "fishing should rest the farmer a little");
}
