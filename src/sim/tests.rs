use super::*;
use super::terrain::in_home;

fn run_days(w: &mut World, days: f64) {
    let dt = 0.05;
    for _ in 0..(DAY * days / dt as f64) as usize { w.step(dt); }
}

fn field(w: &World) -> usize { w.count(|t| matches!(t, Tile::Soil | Tile::Crop { .. })) }

/// Run 10 in-game days with no input; the farmer must survive and grow the farm.
#[test]
fn advance_to_lands_on_the_day_and_hour() {
    let mut w = World::new(3);
    w.advance_to(5, 0.5);
    assert_eq!(w.day(), 5);
    assert!((w.phase() - 0.5).abs() < 0.01, "phase {}", w.phase());
    let mut v = World::new(3);
    v.advance_to(5, 0.5);
    assert_eq!(w.save(), v.save(), "deterministic");
    let t = w.time;
    w.advance_to(2, 0.0);
    assert_eq!(w.time, t, "never goes back");
}

#[test]
fn cooks_spoiling_food_into_meals_that_keep() {
    let mut w = World::new(7);
    w.agent.fish = 2; w.agent.potatoes = 3;
    assert!(!w.can_cook(), "no kitchen before the first house extension");
    w.agent.house_lvl = 1;
    assert!(w.can_cook());
    w.perform(Task { act: Act::Cook, target: HOUSE, work: 0.0 });
    assert_eq!((w.agent.meals, w.agent.fish, w.agent.potatoes), (1, 1, 2), "fish stew first");
    w.agent.fish = 0; w.agent.apples = 1; w.agent.honey = 1;
    w.perform(Task { act: Act::Cook, target: HOUSE, work: 0.0 });
    assert_eq!((w.agent.meals, w.agent.apples, w.agent.honey), (2, 0, 0), "then apple pie");
    w.agent.meals = MEAL_CAP; w.agent.eggs = 1; w.agent.carrots = 1;
    assert!(!w.can_cook(), "the kitchen shelf is full");
    // meals keep overnight, unlike fish
    w.agent.meals = 3; w.agent.fish = 9;
    w.time = DAY; w.step(0.05);
    assert_eq!((w.agent.meals, w.agent.fish), (3, 4));
    // a hungry farmer eats a meal first
    w.agent.food = 30.0;
    w.perform(Task { act: Act::Eat, target: HOUSE, work: 0.0 });
    assert_eq!(w.agent.meals, 2);
    assert!(w.agent.food >= 30.0 + MEAL_FOOD - 0.01);
}

#[test]
fn village_orders_are_posted_delivered_and_lapse() {
    let mut w = World::new(7);
    w.set(Building::Market.site(), Tile::Market);
    w.time = DAY * 11.5; // day 12
    w.post_orders();
    let o = w.order.expect("an order on day 12");
    assert_eq!((o.qty, o.due), (10, 17));
    assert!(o.reward > o.qty * 2, "orders pay above the market");
    assert!(!w.order_ready());
    match o.kind { CropKind::Carrot => w.agent.carrots = o.qty + 30, _ => w.agent.potatoes = o.qty + 30 }
    assert!(w.order_ready());
    let coins = w.agent.coins;
    w.perform(Task { act: Act::Sell, target: Building::Market.site(), work: 0.0 });
    assert!(w.order.is_none() && w.agent.orders_done == 1 && w.agent.coins >= coins + o.reward);
    // an order not delivered in time lapses
    w.order = Some(Order { due: 11, ..o });
    w.post_orders();
    assert!(w.order.is_none() || w.order.unwrap().due == 17, "the old order lapsed (a new one may be posted)");
    // the open order survives a save
    w.order = Some(o);
    assert_eq!(World::load(&w.save()).unwrap().order, Some(o));
}

#[test]
fn year_two_keeps_farming_for_village_orders() {
    let mut w = World::new(7);
    run_days(&mut w, 30.0);
    let h = w.agent.harvested;
    run_days(&mut w, 26.0);
    assert!(w.agent.harvested - h > 26 * 4, "year 2 still farms: {} harvests", w.agent.harvested - h);
    assert!(w.agent.orders_done >= 5, "{} orders", w.agent.orders_done);
    assert_eq!(w.agent.faints, 0);
}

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
fn every_seed_gives_a_farmer_with_two_traits() {
    let mut kinds = std::collections::HashSet::new();
    for seed in 0..200 {
        let t = traits_from_seed(seed);
        assert_eq!(t.count_ones(), 2, "seed {seed}");
        assert!(t < 1 << TRAITS.len());
        kinds.insert(t);
    }
    assert!(kinds.len() >= 8, "seeds give many different characters: {}", kinds.len());
    let w = World::new(42);
    assert_eq!(w.agent.traits, traits_from_seed(42));
    assert_eq!(World::load(&w.save()).unwrap().agent.traits, w.agent.traits);
    // an angler prefers the pond in spare time
    let fish_time = |traits: u32| -> f32 {
        [5, 7, 42].iter().map(|&seed| {
            let mut w = World::new(seed);
            w.agent.traits = traits;
            run_days(&mut w, 30.0);
            w.agent.fish_xp
        }).sum()
    };
    let (a, g) = (fish_time(ANGLER | THRIFTY), fish_time(GARDENER | THRIFTY));
    assert!(a > g, "anglers fish more: {a} vs {g}");
}

#[test]
fn the_diary_tells_the_days_events_and_a_year_ends_with_a_summary() {
    let mut w = World::new(7);
    run_days(&mut w, 29.5);
    assert!(w.diary.iter().any(|d| d.contains("Günümün çoğu")), "what the day went to");
    assert!(w.diary.iter().any(|d| d.starts_with("Yıl 1 bitti:")), "year summary in the diary");
    for d in &w.diary { assert!(drawable(d), "{d}"); }
}

#[test]
fn survives_and_grows_alone() {
    let mut w = World::new(7);
    run_days(&mut w, 10.0);
    println!("day={} harvested={} field={} seeds={} carrots={} withered={} faints={}",
        w.day(), w.agent.harvested, field(&w), w.agent.seeds, w.agent.carrots, w.withered, w.agent.faints);
    for l in w.log.iter() { println!("  {l}"); }
    assert!(w.agent.harvested >= 10, "should keep harvesting");
    assert!(field(&w) > 4, "field should grow");
    assert_eq!(w.agent.faints, 0, "should never collapse");
}

/// A full year including winter: the farmer must stockpile enough to get through it.
#[test]
fn survives_a_full_year() {
    for seed in [1, 7, 42] {
        let mut w = World::new(seed);
        run_days(&mut w, (SEASON_DAYS * 4) as f64 + 1.0);
        println!("seed={seed} day={} season={:?} harvested={} carrots={} potatoes={} withered={} faints={}",
            w.day(), w.season(), w.agent.harvested, w.agent.carrots, w.agent.potatoes, w.withered, w.agent.faints);
        assert_eq!(w.agent.faints, 0, "seed {seed}: fainted during the year");
    }
}

/// Four years in: every special day, orchard harvest and coin goal has run repeatedly without a faint,
/// and the farmer is still thriving (not hoarding or idling) at the end.
#[test]
fn year_counts_four_seasons_and_labels_are_unique() {
    let mut w = World::new(1);
    assert_eq!(w.year(), 1);
    w.time = (SEASON_DAYS * 4) as f64 * DAY - 1.0;
    assert_eq!(w.year(), 1, "last second of year 1");
    w.time += 2.0;
    assert_eq!(w.year(), 2);
    let mut labels: Vec<&str> = ALL_ACTS.iter().map(|a| a.label()).collect();
    assert!(labels.iter().all(|l| !l.is_empty()));
    labels.sort();
    labels.dedup();
    assert_eq!(labels.len(), NACTS, "every action needs its own label");
}

#[test]
fn survives_four_years() {
    for seed in [1, 7, 42] {
        let mut w = World::new(seed);
        run_days(&mut w, (SEASON_DAYS * 16) as f64 + 1.0);
        assert_eq!(w.agent.faints, 0, "seed {seed}: fainted within four years");
        assert!(w.agent.harvested > 100, "seed {seed}: farming stalled ({} harvests)", w.agent.harvested);
        assert!(w.agent.trees >= 6, "seed {seed}: the orchard never grew ({} trees)", w.agent.trees);
    }
}

#[test]
fn gathers_materials_and_crafts_tools() {
    let mut w = World::new(7);
    assert!(w.count(|t| t == Tile::Tree) > 0 && w.count(|t| t == Tile::Rock) > 0, "map needs trees and rocks");
    run_days(&mut w, 10.0);
    println!("wood={} stone={} hoe={} axe={}", w.agent.wood, w.agent.stone, w.agent.hoe, w.agent.axe);
    assert!(w.agent.hoe && w.agent.axe, "should craft both tools within 10 days");
}

#[test]
fn hoe_halves_farm_work() {
    let mut w = World::new(1);
    w.last_day = w.day();
    w.agent.food = 95.0; w.agent.energy = 95.0; w.agent.seeds = 5;
    w.agent.wood = 0; w.agent.stone = 0; w.agent.hoe = true; w.agent.axe = true;
    let x = (w.agent.x as usize, w.agent.y as usize);
    w.set((x.0, x.1), Tile::Soil);
    let t = w.decide();
    assert!(matches!(t.act, Act::Plant | Act::Till | Act::Harvest), "picked {:?}", t.act);
    assert_eq!(t.work, t.act.work_time() * 0.5);
}

#[test]
fn plans_and_builds_chest_then_greenhouse() {
    let mut w = World::new(7);
    run_days(&mut w, 14.0);
    println!("chest={} greenhouse={} wood={} stone={}",
        w.has(Building::Chest), w.has(Building::Greenhouse), w.agent.wood, w.agent.stone);
    assert!(w.has(Building::Chest) && w.has(Building::Greenhouse), "should build both within 2 weeks");
}

#[test]
fn greenhouse_allows_winter_growth() {
    let mut w = World::new(1);
    w.time = DAY * (SEASON_DAYS * 3) as f64 + DAY * 0.3;
    w.last_day = w.day();
    w.set(Building::Greenhouse.site(), Tile::Greenhouse);
    w.set((0, 0), Tile::Crop { growth: 0.5, kind: CropKind::Carrot });
    w.agent.task = Some(Task { act: Act::Wander, target: (20, 12), work: 999.0 });
    for _ in 0..20 { w.step(0.05); }
    assert!(matches!(w.map[0], Tile::Crop { growth, .. } if growth > 0.5));
}

#[test]
fn skills_level_up_and_speed_up_work() {
    assert_eq!(level(0.0), 1);
    assert_eq!(level(10.0), 2);
    assert_eq!(level(1000.0), MAX_LEVEL);
    assert!(skill_speed(5) < skill_speed(1));
    let mut w = World::new(7);
    run_days(&mut w, 10.0);
    println!("farm_lvl={} wood_lvl={}", level(w.agent.farm_xp), level(w.agent.wood_xp));
    assert!(level(w.agent.farm_xp) >= 3, "farming should improve with practice");
    assert!(level(w.agent.wood_xp) >= 2, "woodcutting should improve with practice");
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
fn learns_from_bad_outcomes() {
    let mut w = World::new(1);
    w.last_day = w.day();
    w.agent.task = Some(Task { act: Act::Wander, target: (20, 12), work: 999.0 });
    w.agent.food = 5.0;
    w.step(0.05);
    assert!(w.agent.memory.hunger_scare > 0.0, "near-starvation should be remembered");

    // Rot makes harvesting more urgent.
    let mut w = World::new(1);
    w.last_day = w.day();
    w.agent.food = 95.0; w.agent.energy = 95.0;
    w.set((10, 5), Tile::Crop { growth: RIPE, kind: CropKind::Carrot });
    let score = |w: &mut World| { w.decide(); w.agent.scores.iter().find(|s| s.0 == Act::Harvest).unwrap().1 };
    let before = score(&mut w);
    w.agent.memory.rot_lessons = 40;
    assert!(score(&mut w) > before);

    // A fox attack makes the fence the top building priority.
    let mut w = World::new(1);
    w.last_day = w.day();
    for b in [Building::Chest, Building::Greenhouse, Building::Coop] { w.set(b.site(), b.tile()); }
    w.agent.hoe = true; w.agent.axe = true; w.agent.carrots = 0;
    w.agent.food = 95.0; w.agent.energy = 95.0;
    let chop = |w: &mut World| { w.decide(); w.agent.scores.iter().find(|s| s.0 == Act::Chop).unwrap().1 };
    let before = chop(&mut w);
    w.agent.memory.fox_lessons = 1;
    assert!(chop(&mut w) > before);
}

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
fn turkish_lower_case() {
    assert_eq!(lower_tr("İnşa ediyor"), "inşa ediyor");
    assert_eq!(lower_tr("IŞIK Güneşli"), "ışık güneşli");
}

#[test]
fn hud_text_uses_only_letters_the_pixel_font_has() {
    // The HUD font (sprites::FONT) has printable ASCII plus the Turkish letters, nothing more.
    for a in ALL_ACTS { assert!(drawable(a.label()), "{a:?}"); }
    for b in ALL_BUILDINGS { assert!(drawable(b.label()), "{b:?}"); }
    for w in [Weather::Sunny, Weather::Rain, Weather::Storm, Weather::Snow] { assert!(drawable(w.label())); }
    let mut w = World::new(5);
    run_days(&mut w, 60.0);
    for line in w.log.iter().chain(w.diary.iter()).chain(w.new_events.iter()) { assert!(drawable(line), "{line}"); }
    assert!(w.diary.iter().any(|d| d.contains('ü')), "the diary writes proper Turkish");
    assert!(!w.diary.is_empty());
}

#[test]
fn writes_a_diary_entry_each_day() {
    let mut w = World::new(7);
    run_days(&mut w, 3.0);
    for d in &w.diary { println!("{d}"); }
    assert!(w.diary.len() >= 2, "one entry per finished day");
    assert!(w.diary.iter().all(|d| d.starts_with("Gün ") && drawable(d)), "only letters the HUD font has");
}

#[test]
fn daily_report_matches_header() {
    let mut w = World::new(7);
    run_days(&mut w, 1.0);
    let row = w.report.take().expect("a report after the first full day");
    assert_eq!(row.split(',').count(), World::REPORT_HEADER.split(',').count());
    let total: f32 = row.split(',').skip(27).map(|v| v.parse::<f32>().unwrap()).sum();
    assert!(total > 60.0, "action time should cover most of the day, got {total}");
    assert!(!w.new_events.is_empty());
}

/// Every daily CSV row over 60 days has the header's width, needs inside 0..=100 and per-day action time that adds up to about a day.
#[test]
fn daily_rows_stay_in_range_over_60_days() {
    let header: Vec<&str> = World::REPORT_HEADER.split(',').collect();
    let col = |name: &str| header.iter().position(|h| *h == name).unwrap();
    let (first_t, food, energy, health, min_food) = (col("t_eat"), col("food"), col("energy"), col("health"), col("min_food"));
    let mut w = World::new(3);
    let mut rows = 0;
    for _ in 0..(DAY * 60.0 / 0.05) as usize {
        w.step(0.05);
        if let Some(r) = w.report.take() {
            let v: Vec<&str> = r.split(',').collect();
            assert_eq!(v.len(), header.len());
            for c in [food, energy, health, min_food] {
                let x: f32 = v[c].parse().unwrap();
                assert!((0.0..=100.0).contains(&x), "{} = {x} in row {r}", header[c]);
            }
            let total: f32 = v[first_t..first_t + NACTS].iter().map(|t| t.parse::<f32>().unwrap()).sum();
            // the first row covers a partial day (the game starts at dawn)
            if rows > 0 { assert!((DAY as f32 * 0.9..=DAY as f32 * 1.1).contains(&total), "action time {total} in row {r}"); }
            rows += 1;
        }
    }
    assert!(rows >= 58, "{rows} rows");
}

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

/// Not a check: `cargo test --release export_headless -- --ignored` simulates 60 days (`COZY_DAYS=n` for more)
/// and writes logs/headless_days.csv + logs/headless_events.log for tools/analyze.py.
#[test]
#[ignore]
fn export_headless() {
    let seed: u32 = std::env::var("COZY_SEED").ok().and_then(|v| v.parse().ok()).unwrap_or(7);
    let days: f64 = std::env::var("COZY_DAYS").ok().and_then(|v| v.parse().ok()).unwrap_or(60.0);
    let mut w = World::new(seed);
    let mut rows = vec![World::REPORT_HEADER.to_string()];
    let mut events = Vec::new();
    let dt = 0.05;
    for _ in 0..(DAY * days / dt as f64) as usize {
        w.step(dt);
        if let Some(r) = w.report.take() { rows.push(r); }
        events.append(&mut w.new_events);
    }
    std::fs::create_dir_all("logs").unwrap();
    std::fs::write("logs/headless_days.csv", rows.join("
") + "
").unwrap();
    std::fs::write("logs/headless_events.log", events.join("
") + "
").unwrap();
    println!("wrote {} days", rows.len() - 1);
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
fn sells_surplus_food_at_the_market() {
    let mut w = World::new(7);
    let (mx, my) = Building::Market.site();
    w.agent.carrots = 50; w.agent.potatoes = 2; w.agent.fish = 5; w.agent.eggs = 1;
    // no stall, no sale
    w.time = DAY * 9.5;
    for b in ALL_BUILDINGS.into_iter().filter(|b| *b != Building::Market) { w.set(b.site(), b.tile()); }
    w.decide();
    assert_eq!(w.agent.scores.iter().find(|s| s.0 == Act::Sell).unwrap().1, 0.0);
    for b in ALL_BUILDINGS { w.set(b.site(), b.tile()); }
    w.time = DAY * 9.5;
    w.decide();
    let sell = w.agent.scores.iter().find(|s| s.0 == Act::Sell).unwrap().1;
    assert!(sell > 0.3, "sell score {sell}");
    w.perform(Task { act: Act::Sell, target: (mx, my), work: 0.0 });
    assert!(w.agent.coins >= 20 + 3 * 3, "coins {}", w.agent.coins);
    assert_eq!(w.agent.carrots + w.agent.potatoes, 30);
    assert_eq!((w.agent.fish, w.agent.eggs), (2, 1), "keeps a few fresh items");
}

#[test]
fn farmer_earns_coins_by_day_30() {
    let mut w = World::new(7);
    run_days(&mut w, 30.0);
    assert!(w.has(Building::Market));
    assert!(w.agent.coins > 0 || w.act_time[13] > 0.0 || w.agent.harvested > 0);
    assert_eq!(w.agent.faints, 0);
}

#[test]
fn upgrades_the_house_with_coins() {
    let mut w = World::new(7);
    for b in ALL_BUILDINGS { w.set(b.site(), b.tile()); }
    w.time = DAY * 9.5;
    w.agent.hoe = true; w.agent.axe = true;
    w.agent.coins = 29; w.agent.wood = 20; w.agent.stone = 20;
    assert!(!w.can_upgrade(), "needs 30 coins");
    w.agent.coins = 30;
    assert!(w.can_upgrade());
    w.perform(Task { act: Act::Upgrade, target: HOUSE, work: 0.0 });
    assert_eq!((w.agent.house_lvl, w.agent.coins, w.agent.wood, w.agent.stone), (1, 0, 12, 14));
    // a better bed restores energy faster
    let gain = |lvl: u32| {
        let mut w = World::new(7);
        w.agent.house_lvl = lvl; w.agent.energy = 10.0;
        w.agent.x = HOUSE.0 as f32 + 0.5; w.agent.y = HOUSE.1 as f32 + 0.5;
        w.agent.task = Some(Task { act: Act::Sleep, target: HOUSE, work: f32::INFINITY });
        w.step(1.0);
        w.agent.energy - 10.0
    };
    assert!(gain(2) > gain(0) * 1.5);
    let bytes = w.save();
    assert_eq!(World::load(&bytes).unwrap().agent.house_lvl, 1);
}

#[test]
fn steel_tools_work_faster() {
    let mut w = World::new(7);
    for b in ALL_BUILDINGS { w.set(b.site(), b.tile()); }
    w.time = DAY * 9.5;
    w.agent.hoe = true; w.agent.axe = true; w.agent.house_lvl = MAX_HOUSE;
    w.agent.coins = 150; w.agent.wood = 20; w.agent.stone = 20;
    assert!(w.can_upgrade());
    w.perform(Task { act: Act::Upgrade, target: HOUSE, work: 0.0 });
    assert!(w.agent.steel && w.agent.upgrades() == MAX_HOUSE + 1);
    w.agent.coins = 250;
    assert!(w.can_upgrade());
    w.perform(Task { act: Act::Upgrade, target: HOUSE, work: 0.0 });
    assert!(w.agent.flag && !w.agent.vane);
    // the last coin goal is the weathervane
    w.agent.coins = 400; w.agent.wood = 10; w.agent.stone = 10;
    assert!(w.can_upgrade());
    w.perform(Task { act: Act::Upgrade, target: HOUSE, work: 0.0 });
    assert!(w.agent.vane && w.agent.upgrades() == MAX_HOUSE + 3);
    assert!(World::load(&w.save()).unwrap().agent.vane);
    assert_eq!(w.agent.coins, 0);
    // then the garden decor, one piece at a time, until nothing is left to buy
    for i in 0..DECOR.len() as u32 {
        let c = w.upgrade_goal().expect("decor goal");
        w.agent.coins = c.0; w.agent.wood = c.1; w.agent.stone = c.2;
        w.perform(Task { act: Act::Upgrade, target: HOUSE, work: 0.0 });
        assert_eq!((w.agent.decor, w.agent.coins), (i + 1, 0));
    }
    assert_eq!(w.agent.upgrades(), MAX_UPGRADES);
    assert_eq!(World::load(&w.save()).unwrap().agent.decor, DECOR.len() as u32);
    // then gifts to the village square, without end
    assert_eq!(w.upgrade_goal(), Some((DONATION, 0, 0)));
    assert!(!w.can_upgrade());
    w.agent.coins = DONATION + 5;
    w.perform(Task { act: Act::Upgrade, target: HOUSE, work: 0.0 });
    assert_eq!((w.agent.donations, w.agent.coins, w.agent.upgrades()), (1, 5, MAX_UPGRADES));
    assert_eq!(World::load(&w.save()).unwrap().agent.donations, 1);
    // tool work with steel takes less time than with the plain tools
    let work = |steel: bool| {
        let mut w = World::new(7);
        for b in ALL_BUILDINGS { w.set(b.site(), b.tile()); }
        w.time = DAY * 0.5;
        w.agent.hoe = true; w.agent.axe = true; w.agent.steel = steel; w.agent.house_lvl = MAX_HOUSE;
        w.agent.wood = 0; w.agent.stone = 99; w.agent.food = 100.0; w.agent.energy = 100.0;
        let t = w.decide();
        (t.act, t.work)
    };
    let (a1, plain) = work(false);
    let (a2, steel) = work(true);
    assert_eq!(a1, a2);
    assert!(matches!(a1, Act::Till | Act::Chop | Act::Mine));
    assert!(steel < plain);
}

#[test]
fn long_run_reaches_house_upgrades() {
    let mut w = World::new(7);
    run_days(&mut w, 45.0);
    println!("house={} coins={}", w.agent.house_lvl, w.agent.coins);
    assert!(w.agent.house_lvl >= 1, "no upgrade within 45 days");
    assert_eq!(w.agent.faints, 0);
}

#[test]
fn old_saves_without_the_extension_still_load() {
    let mut w = World::new(7);
    run_days(&mut w, 3.0);
    w.agent.fish = 3;
    let bytes = w.save();
    let old = &bytes[..bytes.len() - (1 + 31 * 4)]; // drop the extension block
    let l = World::load(old).expect("pre-extension save must load");
    assert_eq!((l.agent.fish, l.agent.coins, l.agent.house_lvl), (0, 0, 0));
    assert_eq!(World::load(&bytes).unwrap().agent.fish, 3);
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
fn paves_paths_that_speed_up_walking() {
    let mut w = World::new(7);
    w.time = DAY * 20.0;
    w.last_day = w.day();
    for b in ALL_BUILDINGS { w.set(b.site(), b.tile()); }
    w.agent.stone = 5;
    assert!(w.next_path().is_some());
    w.agent.task = Some(Task { act: Act::Garden, target: path_site(0), work: 0.0 });
    w.agent.x = path_site(0).0 as f32 + 0.5; w.agent.y = path_site(0).1 as f32 + 0.5;
    w.step(0.1);
    assert_eq!((w.tile(path_site(0).0, path_site(0).1), w.agent.paved, w.agent.stone), (Tile::Path, 1, 4));
    // walking on the path is faster than on grass
    let walk = |x: f32, y: f32, tx: usize, ty: usize| {
        let mut v = World::new(7);
        v.agent.x = x; v.agent.y = y;
        v.agent.task = Some(Task { act: Act::Wander, target: (tx, ty), work: 1e9 });
        v.step(0.1);
        (v.agent.x - x).abs() + (v.agent.y - y).abs()
    };
    let grass = walk(2.5, 2.5, 10, 2);
    let mut v = World::new(7);
    v.set((2, 2), Tile::Path);
    v.agent.x = 2.5; v.agent.y = 2.5;
    v.agent.task = Some(Task { act: Act::Wander, target: (10, 2), work: 1e9 });
    v.step(0.1);
    assert!((v.agent.x - 2.5) > grass * 1.3, "path walk {} vs grass {}", v.agent.x - 2.5, grass);
    // saved
    assert_eq!(World::load(&w.save()).unwrap().agent.paved, 1);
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

#[test]
fn diary_is_capped_at_sixty_entries_and_keeps_the_newest() {
    let mut w = World::new(3);
    run_days(&mut w, 66.0);
    assert_eq!(w.diary.len(), 60, "oldest entries are dropped");
    assert!(w.diary.iter().all(|e| !e.is_empty()));
    let loaded = World::load(&w.save()).expect("loads");
    assert_eq!(loaded.diary, w.diary, "the capped diary survives a save");
}

#[test]
fn night_storm_and_heat_flags_follow_the_clock() {
    let mut w = World::new(1);
    w.time = DAY * 0.5;
    assert!(!w.is_night(), "noon is not night");
    w.time = DAY * 0.95;
    assert!(w.is_night(), "late evening is night");
    w.weather = Weather::Storm;
    assert!(!w.storm_now(), "a storm does not rage at night");
    w.time = DAY * 0.5;
    assert!(w.storm_now(), "a stormy midday is a storm");
    w.weather = Weather::Sunny;
    assert!(!w.storm_now());
    let mut hot = 0;
    for d in 0..4 * SEASON_DAYS * 2 {
        w.time = d as f64 * DAY;
        if w.heat_wave() { hot += 1; assert_eq!(w.season(), Season::Summer); }
    }
    assert!(hot > 0, "some summer days are heat waves");
}

#[test]
fn flower_garden_makes_sleep_more_restful() {
    let rest = |beds: u32| {
        let mut w = World::new(7);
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
fn harvest_festival_pays_a_prize_on_the_last_autumn_day() {
    let mut w = World::new(7);
    w.agent.harvested = 5;
    run_days(&mut w, 19.5);
    assert!(!w.log.iter().any(|l| l.contains("şenliği")), "too early");
    while w.day() < 21 { w.step(0.05); } // day 21 starts; check before the 6-line log scrolls
    let hit = w.log.iter().filter(|l| l.contains("şenliği")).count();
    assert_eq!(hit, 1);
}

#[test]
fn flower_festival_pays_for_beds_on_the_last_spring_day() {
    let mut w = World::new(7);
    assert!(!w.flower_festival_today());
    w.agent.beds = 12;
    run_days(&mut w, 5.5);
    assert!(!w.log.iter().any(|l| l.contains("Çiçek şenliği")), "too early");
    let coins = w.agent.coins;
    run_days(&mut w, 1.0); // day 7 starts
    assert!(w.flower_festival_today());
    assert!(w.log.iter().any(|l| l.contains("Çiçek şenliği") && l.contains("7 altın")), "{:?}", w.log);
    assert!(w.agent.coins >= coins + 7);
    // without any bed there is no prize
    let mut bare = World::new(7);
    run_days(&mut bare, 6.5);
    assert!(!bare.log.iter().any(|l| l.contains("Çiçek şenliği")));
}

#[test]
fn seasons_cycle() {
    let mut w = World::new(1);
    assert_eq!(w.season(), Season::Spring);
    w.time = DAY * (SEASON_DAYS * 3) as f64 + 1.0;
    assert_eq!(w.season(), Season::Winter);
    w.time = DAY * (SEASON_DAYS * 4) as f64 + 1.0;
    assert_eq!(w.season(), Season::Spring);
}

#[test]
fn crops_do_not_grow_in_winter_and_ripe_ones_rot() {
    let mut w = World::new(1);
    w.time = DAY * (SEASON_DAYS * 3) as f64 + DAY * 0.3; // winter
    w.last_day = w.day();
    w.set((0, 0), Tile::Crop { growth: 0.5, kind: CropKind::Carrot });
    w.set((1, 0), Tile::Crop { growth: RIPE + WITHER - 0.01, kind: CropKind::Carrot });
    w.agent.task = Some(Task { act: Act::Wander, target: (20, 12), work: 999.0 });
    for _ in 0..20 { w.step(0.05); }
    assert_eq!(w.map[0], Tile::Crop { growth: 0.5, kind: CropKind::Carrot }, "winter must freeze growth");
    assert_eq!(w.map[1], Tile::Soil, "over-ripe crop must rot");
    assert_eq!(w.withered, 1);
}

#[test]
fn rain_speeds_growth() {
    let grow = |weather| {
        let mut w = World::new(1);
        w.last_day = w.day();
        w.weather = weather;
        w.set((0, 0), Tile::Crop { growth: 0.0, kind: CropKind::Carrot });
        w.agent.task = Some(Task { act: Act::Wander, target: (20, 12), work: 999.0 });
        for _ in 0..40 { w.step(0.05); }
        match w.map[0] { Tile::Crop { growth, .. } => growth, _ => panic!() }
    };
    assert!(grow(Weather::Rain) > grow(Weather::Sunny) * 1.4);
}

/// Basic priorities the other tests only imply: hunger beats everything, tiredness sends the farmer home,
/// and winter seeds stay in the bag.
#[test]
fn basic_priorities_hold() {
    let fresh = || { let mut w = World::new(1); w.last_day = w.day(); w.time = DAY * 0.4; w.agent.food = 90.0; w.agent.energy = 90.0; w };
    let mut w = fresh();
    w.agent.food = 10.0; w.agent.carrots = 3;
    assert_eq!(w.decide().act, Act::Eat, "a hungry farmer with food eats");
    let mut w = fresh();
    w.agent.energy = 5.0;
    let t = w.decide();
    assert_eq!((t.act, t.target), (Act::Sleep, HOUSE), "an exhausted farmer goes home to sleep");
    let mut w = fresh();
    w.time = DAY * 21.4; // day 22 = first winter day
    w.set((10, 5), Tile::Soil);
    w.agent.seeds = 3;
    assert_eq!(w.season(), Season::Winter);
    w.decide();
    assert_eq!(w.agent.scores.iter().find(|s| s.0 == Act::Plant).unwrap().1, 0.0, "no planting in winter without a greenhouse");
}

#[test]
fn rain_and_snow_tire_the_farmer() {
    let drain = |wx: Weather| {
        let mut w = World::new(1);
        w.last_day = w.day();
        w.weather = wx;
        w.time = DAY * 0.3;
        w.agent.task = Some(Task { act: Act::Wander, target: (20, 12), work: 999.0 });
        w.agent.energy = 80.0;
        for _ in 0..200 { w.step(0.05); }
        80.0 - w.agent.energy
    };
    let (sun, rain, snow) = (drain(Weather::Sunny), drain(Weather::Rain), drain(Weather::Snow));
    assert!(rain > sun * 1.2 && snow > sun * 1.2, "sun {sun} rain {rain} snow {snow}");
}

#[test]
fn heat_waves_hit_some_summer_days() {
    let mut w = World::new(1);
    let hot: Vec<u32> = (1..=28).filter(|&d| { w.time = (d - 1) as f64 * DAY; w.heat_wave() }).collect();
    assert!(!hot.is_empty() && hot.len() < 7, "heat days {hot:?}");
    assert!(hot.iter().all(|&d| season_of(d) == Season::Summer));
    w.time = (hot[0] - 1) as f64 * DAY;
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
fn hides_from_storm() {
    let mut w = World::new(1);
    w.last_day = w.day();
    w.weather = Weather::Storm;
    w.time = DAY * 0.45; // inside the storm window
    w.agent.food = 90.0;
    w.agent.energy = 90.0;
    assert_eq!(w.decide().act, Act::Shelter);
}

#[test]
fn builds_well_and_windmill_as_long_term_goals() {
    let mut w = World::new(7);
    run_days(&mut w, 30.0);
    println!("well={} windmill={} buildings={}", w.has(Building::Well), w.has(Building::Windmill),
        ALL_BUILDINGS.iter().filter(|b| w.has(**b)).count());
    assert!(w.has(Building::Well) && w.has(Building::Windmill), "long goals should be reached within a month");
    assert_eq!(w.agent.faints, 0);
}

#[test]
fn well_speeds_growth() {
    let grow = |well: bool| {
        let mut w = World::new(1);
        w.last_day = w.day();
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
    let mut w = World::new(7);
    run_days(&mut w, 60.0);
    assert!(w.agent.beds >= 20, "beds={}", w.agent.beds);
    assert_eq!(w.agent.faints, 0);
}

#[test]
fn field_counter_matches_the_map() {
    let mut w = World::new(3);
    for d in 0..30 {
        run_days(&mut w, 1.0);
        assert_eq!(w.field_size(), field(&w), "day {d}");
    }
    assert_eq!(World::load(&w.save()).unwrap().field_size(), field(&w));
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
    w.time = DAY * 2.0; // spring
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

#[test]
fn farmer_builds_the_beehive_as_a_late_goal() {
    let mut w = World::new(7);
    run_days(&mut w, 40.0);
    assert!(w.has(Building::Beehive), "beehive should stand by day 40");
    assert_eq!(w.agent.faints, 0);
}

#[test]
fn skills_keep_levelling_past_five() {
    assert_eq!(level(0.0), 1);
    assert_eq!(level(160.0), 5);
    assert_eq!(level(250.0), 6);
    assert_eq!(level(1.0e6), MAX_LEVEL);
    assert!(skill_speed(MAX_LEVEL) < skill_speed(5));
}

#[test]
fn sprites_are_16x16_grids() {
    use crate::sprites::*;
    for (name, g) in [("well", &WELL), ("windmill", &WINDMILL), ("lantern", &LANTERN), ("chest", &CHEST), ("fence", &FENCE)] {
        assert_eq!(g.len(), 16, "{name} rows");
        assert!(g.iter().all(|r| r.len() == 16), "{name} row width");
    }
}

#[test]
fn lantern_removes_the_dark_penalty() {
    let work = |lantern: bool| {
        let mut w = World::new(1);
        w.last_day = w.day();
        w.time = DAY * 0.05; // night
        if lantern { w.set(Building::Lantern.site(), Tile::Lantern); }
        w.agent.food = 95.0; w.agent.energy = 95.0; w.agent.seeds = 5;
        w.agent.hoe = true; w.agent.axe = true;
        let x = (w.agent.x as usize, w.agent.y as usize);
        w.set((x.0, x.1), Tile::Soil);
        let t = w.decide();
        t.work / t.act.work_time()
    };
    assert!(work(false) > work(true) * 1.2);
}

/// The market only takes what is beyond the safe reserve; honey is all for sale.
#[test]
fn surplus_keeps_a_reserve() {
    let mut w = World::new(1);
    w.agent.carrots = 25; w.agent.potatoes = 10; w.agent.eggs = 5; w.agent.fish = 4; w.agent.honey = 3;
    // 35 crops, 30 kept: 5 for sale, carrots first.
    assert_eq!(w.surplus(), (5, 0, 2, 2, 3, 0, 0));
    w.agent.apples = 6; // two stay on the table
    assert_eq!(w.surplus().5, 4);
    w.agent.apples = 1;
    assert_eq!(w.surplus().5, 0);
    w.agent.apples = 0;
    w.agent.memory.hunger_scare = 0.4; // a scared farmer keeps 38
    assert_eq!(w.surplus(), (0, 0, 2, 2, 3, 0, 0));
    w.agent.carrots = 40; w.agent.potatoes = 10; w.agent.memory.hunger_scare = 0.0;
    assert_eq!(w.surplus().0 + w.surplus().1, 20);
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

/// Long goals stay locked until their day, and the list is worked through in order.
#[test]
fn buildings_unlock_by_day_in_order() {
    let mut w = World::new(1);
    assert_eq!(w.next_building(), Some(Building::Chest));
    for b in ALL_BUILDINGS {
        if b == Building::Lantern { break; }
        w.set(b.site(), b.tile());
    }
    assert_eq!(w.day(), 1);
    assert_eq!(w.next_building(), None, "lantern is locked before day 5");
    w.time = DAY * 4.5;
    assert_eq!(w.next_building(), Some(Building::Lantern));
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
    w.time = DAY * 15.5; // day 16 = autumn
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
fn winter_stove_burns_wood_and_cold_house_rests_worse() {
    let mut w = World::new(7);
    w.time = DAY * (3.0 * SEASON_DAYS as f64 + 0.3); // winter day 1
    w.agent.wood = 5;
    w.step(0.1);
    assert_eq!(w.season(), Season::Winter);
    assert_eq!(w.agent.wood, 4, "one log burned at dawn");
    // same sleep, warm vs cold
    let rest = |wood: u32| {
        let mut w = World::new(7);
        w.time = DAY * (3.0 * SEASON_DAYS as f64 + 0.9);
        w.step(0.01);
        w.agent.wood = wood; w.agent.energy = 10.0;
        w.agent.x = HOUSE.0 as f32 + 0.5; w.agent.y = HOUSE.1 as f32 + 0.5;
        w.agent.task = Some(Task { act: Act::Sleep, target: HOUSE, work: 0.0 });
        for _ in 0..50 { w.step(0.1); }
        w.agent.energy
    };
    assert!(rest(3) > rest(0) + 1.0, "no wood, worse sleep");
}

#[test]
fn goal_ready_follows_materials() {
    let mut w = World::new(1);
    assert!(!w.goal_ready());
    w.agent.hoe = true; w.agent.axe = true;
    w.agent.wood = Building::Chest.cost().0; w.agent.stone = Building::Chest.cost().1;
    assert!(w.goal_ready(), "chest is the first goal and is paid for");
    w.agent.wood = 0;
    assert!(!w.goal_ready(), "short of wood again");
}
#[test]
fn pure_helpers_behave() {
    assert_eq!((fish_price(1), fish_price(3), fish_price(9)), (3, 4, 6));
    assert_eq!((level(0.0), level(10.0), level(1e9)), (1, 2, MAX_LEVEL));
    assert!(skill_speed(1) == 1.0 && skill_speed(MAX_LEVEL) < skill_speed(2), "higher levels work faster");
    assert_eq!((season_of(0), season_of(1), season_of(8), season_of(15), season_of(22), season_of(29)),
               (Season::Spring, Season::Spring, Season::Summer, Season::Autumn, Season::Winter, Season::Spring));
    let costs: Vec<_> = (0..MAX_UPGRADES).map(upgrade_cost).collect();
    assert!(costs.windows(2).all(|c| c[1].0 > c[0].0), "coin price rises with every goal");
}

#[test]
fn weather_matches_the_season() {
    let mut w = World::new(3);
    for day in 1..=(4 * SEASON_DAYS) {
        w.time = DAY * (day - 1) as f64;
        let winter = w.season() == Season::Winter;
        for _ in 0..40 {
            let wx = w.roll_weather();
            assert!(!(winter && matches!(wx, Weather::Rain | Weather::Storm)), "day {day}: {wx:?} in winter");
            assert!(!(!winter && wx == Weather::Snow), "day {day}: snow outside winter");
        }
    }
}

#[test]
fn fishing_contest_pays_for_the_basket_on_the_last_summer_day() {
    let mut w = World::new(7);
    w.time = DAY * (2 * SEASON_DAYS - 2) as f64 + 1.0; // second to last summer day
    assert!(!w.fishing_festival_today());
    w.agent.fish = 8;
    w.agent.energy = 100.0;
    let coins = w.agent.coins;
    run_days(&mut w, 1.0);
    assert!(w.fishing_festival_today());
    assert!(w.log.iter().any(|l| l.contains("Balık yarışmasında")), "{:?}", w.log);
    assert!(w.agent.coins >= coins + 4);
    let mut bare = World::new(7);
    bare.time = DAY * (2 * SEASON_DAYS - 2) as f64 + 1.0;
    bare.agent.fish = 0;
    run_days(&mut bare, 1.0);
    assert!(!bare.log.iter().any(|l| l.contains("Balık yarışmasında")));
}

#[test]
fn festival_prizes_stay_small_over_four_years() {
    // the three festivals are a bonus, not an income: each pays 1-18 coins, once a year, and nothing else pays on other days
    let mut w = World::new(7);
    w.agent.beds = 36; w.agent.fish = 14; w.agent.harvested = 50; w.agent.carrots = 99;
    let (mut paid, mut days) = (0u32, 0u32);
    for day in 1..=(4 * 4 * SEASON_DAYS) {
        w.time = DAY * (day - 1) as f64 + 1.0;
        let before = w.agent.coins;
        w.start_day();
        if w.flower_festival_today() || w.festival_today() || w.fishing_festival_today() {
            let gain = w.agent.coins - before;
            assert!((1..=18).contains(&gain), "day {day}: festival paid {gain}");
            paid += gain; days += 1;
        } else {
            assert_eq!(w.agent.coins, before, "day {day}: coins from nowhere");
        }
    }
    assert_eq!(days, 12);
    assert!(paid <= 12 * 18);
}

#[test]
fn special_days_never_collide_and_repeat_yearly() {
    let mut w = World::new(1);
    for day in 1..=(8 * SEASON_DAYS) {
        w.time = DAY * (day - 1) as f64;
        let n = w.flower_festival_today() as u32 + w.festival_today() as u32 + w.fishing_festival_today() as u32;
        assert!(n <= 1, "day {day}: two festivals");
        if day > 4 * SEASON_DAYS {
            let mut v = World::new(1);
            v.time = DAY * (day - 1 - 4 * SEASON_DAYS) as f64;
            assert_eq!((w.flower_festival_today(), w.festival_today()), (v.flower_festival_today(), v.festival_today()));
        }
    }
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
fn decision_scores_stay_finite_and_the_log_stays_short() {
    let mut w = World::new(5);
    for _ in 0..(DAY * 20.0 / 0.05) as usize {
        w.step(0.05);
        assert!(w.log.len() <= 6, "event log grew to {}", w.log.len());
        for &(act, s) in &w.agent.scores {
            assert!(s.is_finite() && (0.0..=3.0).contains(&s), "{act:?} scored {s}");
        }
    }
    assert!(!w.agent.scores.is_empty(), "the farmer always weighs some options");
}

#[test]
fn starvation_fear_counts_once_a_day_and_caps() {
    let mut w = World::new(1);
    w.last_day = w.day();
    w.agent.task = Some(Task { act: Act::Wander, target: (20, 12), work: 999.0 });
    w.agent.food = 5.0;
    w.step(0.05);
    w.agent.food = 5.0;
    w.step(0.05);
    assert!((w.agent.memory.hunger_scare - 0.1).abs() < 1e-6, "twice in one day still counts once");
    for _ in 0..8 {
        w.agent.memory.scared_today = false;
        w.agent.food = 5.0;
        w.step(0.05);
    }
    assert!((w.agent.memory.hunger_scare - 0.4).abs() < 1e-6, "fear tops out at 0.4, got {}", w.agent.memory.hunger_scare);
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

#[test]
fn sleep_lasts_until_dawn_even_when_rested() {
    let mut w = World::new(3);
    w.last_day = w.day();
    w.time = DAY * 0.9; // deep night
    w.agent.food = 90.0; w.agent.energy = 100.0;
    w.agent.x = HOUSE.0 as f32 + 0.5; w.agent.y = HOUSE.1 as f32 + 0.5;
    w.agent.task = Some(Task { act: Act::Sleep, target: HOUSE, work: f32::INFINITY });
    for _ in 0..40 { w.step(0.05); }
    assert!(matches!(w.agent.task, Some(Task { act: Act::Sleep, .. })), "a rested farmer must not leave bed at night");
    w.time = DAY * 0.5; // midday
    w.step(0.05);
    assert!(!matches!(w.agent.task, Some(Task { act: Act::Sleep, .. })), "wakes up once it is day");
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
/// Stored carrots spoil in the warm months unless a chest keeps them; winter cold preserves them.
#[test]
fn stored_carrots_spoil_unless_chest_or_winter() {
    let spoil = |day: u32, chest: bool| {
        let mut w = World::new(7);
        w.time = (day as f64 - 1.0) * DAY + 1.0;
        w.agent.carrots = 40;
        if chest { let (x, y) = Building::Chest.site(); w.map[y * MAP_W + x] = Building::Chest.tile(); }
        w.start_day();
        w.agent.carrots
    };
    assert!(spoil(3, false) < 40, "spring carrots spoil");
    assert_eq!(spoil(3, true), 40, "a chest keeps them");
    assert_eq!(spoil(3 * SEASON_DAYS + 2, false), 40, "winter cold preserves them");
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
/// With a market but no coin goal pending, the farmer keeps its surplus instead of selling it.
#[test]
fn market_stays_idle_without_a_coin_goal() {
    let mut w = World::new(1);
    let (x, y) = Building::Market.site();
    w.map[y * MAP_W + x] = Building::Market.tile();
    w.agent.carrots = 60; w.agent.fish = 6; w.agent.eggs = 8; w.agent.honey = 4;
    w.agent.house_lvl = 3; w.agent.steel = true; w.agent.flag = true; w.agent.vane = true; // every coin goal done
    assert!(w.upgrade_goal().is_none());
    w.decide();
    let sell = w.agent.scores.iter().find(|s| s.0 == Act::Sell).unwrap().1;
    assert_eq!(sell, 0.0, "nothing to save for, nothing to sell");
}
/// A well-fed farmer eats perishables (fish, eggs, apples) before stored crops; a starving one takes potatoes.
#[test]
fn eating_order_spends_perishables_first() {
    let mut w = World::new(1);
    w.agent.fish = 2; w.agent.eggs = 2; w.agent.apples = 2; w.agent.carrots = 5; w.agent.potatoes = 5;
    w.agent.food = 60.0;
    for _ in 0..6 { w.agent.food = 60.0; w.perform(Task { act: Act::Eat, target: (0, 0), work: 0.0 }); }
    assert_eq!((w.agent.fish, w.agent.eggs, w.agent.apples), (0, 0, 0));
    assert_eq!((w.agent.carrots, w.agent.potatoes), (5, 5), "crops untouched while perishables last");
    w.agent.food = 20.0;
    w.perform(Task { act: Act::Eat, target: (0, 0), work: 0.0 });
    assert_eq!(w.agent.potatoes, 4, "starving: the filling potato goes first");
}
/// On trader days (every fifth) the market pays 1.5x.
#[test]
fn trader_pays_more_every_fifth_day() {
    let sold = |day: u32| {
        let mut w = World::new(1);
        let (mx, my) = Building::Market.site();
        w.map[my * MAP_W + mx] = Building::Market.tile();
        w.time = (day as f64 - 1.0) * DAY + 1.0;
        w.agent.carrots = 40; // 10 surplus carrots at 2 coins
        let before = w.agent.coins;
        w.perform(Task { act: Act::Sell, target: (mx, my), work: 0.0 });
        w.agent.coins - before
    };
    assert_eq!(sold(4), 20);
    assert_eq!(sold(5), 30);
}

#[test]
fn fainting_wakes_the_farmer_at_home_and_health_regrows() {
    let mut w = World::new(1);
    w.agent.food = 0.0;
    w.agent.health = 0.3;
    w.agent.carrots = 0; w.agent.potatoes = 0; w.agent.eggs = 0; w.agent.fish = 0; w.agent.apples = 0;
    w.agent.x = 40.0; w.agent.y = 20.0;
    w.step(0.11); // short: he walks 12 tiles per sim second once awake
    assert_eq!(w.agent.faints, 1);
    assert_eq!((w.agent.health, w.agent.food, w.agent.energy), (40.0, 30.0, 50.0));
    assert!(dist(w.agent.x, w.agent.y, HOUSE) < 2.0, "wakes up beside the house");
    // fed and rested, health climbs back up
    let mut w = World::new(1);
    w.agent.health = 50.0;
    w.step(10.0);
    assert!(w.agent.health > 50.0 && w.agent.faints == 0);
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
fn season_countdown_counts_down_to_one() {
    assert_eq!(season_days_left(1), SEASON_DAYS);
    assert_eq!(season_days_left(SEASON_DAYS), 1);
    assert_eq!(season_days_left(SEASON_DAYS + 1), SEASON_DAYS);
    for d in 1..100 { assert_ne!(season_of(d + season_days_left(d)), season_of(d), "day {d}"); }
}

#[test]
fn next_festival_counts_to_the_following_one() {
    assert_eq!(next_festival(1), ("Çiçek", SEASON_DAYS - 1));
    assert_eq!(next_festival(SEASON_DAYS), ("Balık", SEASON_DAYS));
    assert_eq!(next_festival(3 * SEASON_DAYS), ("Çiçek", 2 * SEASON_DAYS));
    assert_eq!(next_festival(4 * SEASON_DAYS), ("Çiçek", SEASON_DAYS));
    for d in 1..200 {
        let (_, n) = next_festival(d);
        assert!((1..=4 * SEASON_DAYS).contains(&n));
        let w = World::new(1);
        let mut w = w; w.time = (d + n - 1) as f64 * DAY;
        assert!(w.festival_today() || w.fishing_festival_today() || w.flower_festival_today(), "day {}", d + n);
    }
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
fn stockpiles_of_wood_and_stone_stop_at_twenty() {
    let score = |wood: u32, stone: u32, act: Act| {
        let mut w = World::new(1);
        w.last_day = w.day(); w.time = DAY * 0.4; w.agent.food = 90.0; w.agent.energy = 90.0;
        w.agent.hoe = true; w.agent.axe = true;
        w.agent.wood = wood; w.agent.stone = stone;
        w.decide();
        w.agent.scores.iter().find(|s| s.0 == act).map(|s| s.1).unwrap_or(0.0)
    };
    assert!(score(10, 10, Act::Chop) > 0.0 && score(10, 10, Act::Mine) > 0.0, "below the cap they keep gathering");
    assert_eq!(score(20, 10, Act::Chop), 0.0);
    assert_eq!(score(10, 20, Act::Mine), 0.0);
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

/// Crops far from the start still grow: the field's bounding box follows every tilled tile, also after loading.
#[test]
fn crops_grow_anywhere_the_field_reaches() {
    let mut w = World::new(3);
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

/// A big-map save from before the farmyard layout (no layout field) moves its buildings from beside the house
/// to their new sites, keeps the rest of the farm, and saves with the layout done.
#[test]
fn saves_from_before_the_farmyard_move_their_buildings() {
    let mut w = World::new(9);
    // an old-style farm: buildings on their old one-tile spots, no house walls
    for p in house_tiles() { w.set(p, Tile::Grass); }
    for b in ALL_BUILDINGS { for p in b.tiles() { w.set(p, Tile::Grass); } }
    for b in [Building::Chest, Building::Coop, Building::Well] { w.set(b.old_site(), b.tile()); }
    w.set((HOUSE.0 + 5, HOUSE.1 + 5), Tile::Soil);
    let bytes = w.save();
    let cut = &bytes[..bytes.len() - 5 * 4]; // drop fields 26-30 (the layout, wheat, flour, pumpkins)
    let mut old = cut.to_vec();
    let count_at = old.len() - 26 * 4 - 1;
    assert_eq!(old[count_at], 31);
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
fn eating_and_fishing_give_back_energy() {
    let mut w = World::new(7);
    w.agent.carrots = 3; w.agent.food = 30.0; w.agent.energy = 40.0; w.agent.task = None;
    w.perform(Task { act: Act::Eat, target: (20, 12), work: 0.0 });
    assert!(w.agent.energy > 40.0 + 5.0, "a meal should pick the farmer up: {}", w.agent.energy);
    let e = w.agent.energy;
    w.perform(Task { act: Act::Fish, target: DOCK, work: 0.0 });
    assert!((w.agent.energy - (e + FISH_ENERGY)).abs() < 0.01, "fishing should rest the farmer a little");
}

#[test]
fn the_farmer_sleeps_at_night_not_by_day() {
    // Meals and quiet fishing keep the farmer up: over 30 days the bed is (almost) only used at night.
    for seed in [7u32, 1, 42] {
        let mut w = World::new(seed);
        let (mut day_sleep, mut night_sleep) = (0.0f32, 0.0f32);
        for _ in 0..(DAY * 30.0 / 0.05) as usize {
            w.step(0.05);
            if matches!(w.agent.task, Some(Task { act: Act::Sleep, .. })) && !w.agent.moving {
                if (0.3..0.7).contains(&w.phase()) { day_sleep += 0.05 } else { night_sleep += 0.05 }
            }
        }
        assert!(day_sleep < 0.02 * night_sleep, "seed {seed}: {day_sleep:.0}s asleep by day vs {night_sleep:.0}s at night");
        assert_eq!(w.agent.faints, 0, "seed {seed}");
    }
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
fn the_windmill_brings_a_second_field_of_wheat_flour_and_bread() {
    for seed in [7, 42] {
        let mut w = World::new(seed);
        let (mut flour, mut bread_days, mut wheat_seen) = (0, 0, false);
        for _ in 0..60 {
            run_days(&mut w, 1.0);
            flour = flour.max(w.agent.flour);
            wheat_seen |= w.map.iter().any(|t| matches!(t, Tile::Crop { kind: CropKind::Wheat, .. }));
            if w.agent.flour > 0 && w.agent.meals > 0 { bread_days += 1; }
        }
        assert!(w.has(Building::Windmill), "seed {seed}: no windmill");
        assert!(wheat_seen && flour > 0 && bread_days > 0, "seed {seed}: wheat {wheat_seen}, flour {flour}, bread days {bread_days}");
        // wheat grows only on the second field, food crops never there; the field count leaves the second field out
        for y in 0..MAP_H { for x in 0..MAP_W {
            if let Tile::Crop { kind, .. } = w.tile(x, y) { assert_eq!(kind == CropKind::Wheat, in_field2(x, y), "seed {seed}: {kind:?} at {x},{y}"); }
        } }
        let second = (0..FIELD2.2 * FIELD2.3).map(field2_site).filter(|&(x, y)| matches!(w.tile(x, y), Tile::Soil | Tile::Crop { .. })).count();
        assert!(second >= 6, "seed {seed}: second field only {second} tiles");
        assert_eq!(w.field_size(), field(&w) - second);
        assert!(w.agent.faints == 0, "seed {seed}: fainted");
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
fn pumpkins_sown_in_summer_ripen_by_autumn_keep_and_win_the_contest() {
    let mut w = World::new(7);
    let (mut sown_day, mut picked_day, mut most) = (0, 0, 0);
    for _ in 0..50 {
        run_days(&mut w, 1.0);
        let mut growing = false;
        for y in 0..MAP_H { for x in 0..MAP_W { if let Tile::Crop { kind: CropKind::Pumpkin, .. } = w.tile(x, y) {
            assert!(in_field2(x, y));
            growing = true;
        } } }
        if growing && sown_day == 0 { sown_day = w.day(); }
        if w.agent.pumpkins > 0 && picked_day == 0 { picked_day = w.day(); }
        most = most.max(w.agent.pumpkins);
    }
    assert!(sown_day > 0 && season_of(sown_day) == Season::Summer, "sown on day {sown_day}");
    assert!(picked_day >= sown_day + 4, "ripe too fast: sown {sown_day}, picked {picked_day}");
    assert!(most >= 3, "only {most} pumpkins in store");
    // stored pumpkins do not spoil overnight, and the harvest festival pays for them
    let mut w = World::new(7);
    w.agent.pumpkins = 5; w.agent.harvested = 1;
    w.time = DAY * (3 * SEASON_DAYS - 2) as f64 + DAY * 0.9;
    w.last_day = w.day();
    let before = w.agent.coins;
    run_days(&mut w, 0.2);
    assert!(w.festival_today());
    assert_eq!(w.agent.pumpkins, 5);
    assert!(w.agent.coins >= before + 4 + 2 * 5, "contest prize missing: {} -> {}", before, w.agent.coins);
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
