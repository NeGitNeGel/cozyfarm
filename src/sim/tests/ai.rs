//! Decisions, priorities, skills, traits, crafting and long-term goals.

use super::*;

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
    // a Classic farm buys its greenhouse; on a story farm it is Mira's ruin, mended in the story
    let mut w = World::new(7);
    w.story.on = false;
    run_days(&mut w, 14.0);
    println!("chest={} greenhouse={} wood={} stone={}",
        w.has(Building::Chest), w.has(Building::Greenhouse), w.agent.wood, w.agent.stone);
    assert!(w.has(Building::Chest) && w.has(Building::Greenhouse), "should build both within 2 weeks");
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
fn paves_paths_that_speed_up_walking() {
    let mut w = World::new(7);
    w.story.on = false; // a Classic farm: no story scene interrupts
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
        v.story.on = false;
        for yy in 1..4 { for xx in 1..12 { v.set((xx, yy), Tile::Grass); } } // open ground: the walk goes straight
        v.agent.x = x; v.agent.y = y;
        v.agent.task = Some(Task { act: Act::Wander, target: (tx, ty), work: 1e9 });
        v.step(0.1);
        (v.agent.x - x).abs() + (v.agent.y - y).abs()
    };
    let grass = walk(2.5, 2.5, 10, 2);
    let mut v = World::new(7);
    v.story.on = false;
    for yy in 1..4 { for xx in 1..12 { v.set((xx, yy), Tile::Grass); } }
    v.set((2, 2), Tile::Path);
    v.agent.x = 2.5; v.agent.y = 2.5;
    v.agent.task = Some(Task { act: Act::Wander, target: (10, 2), work: 1e9 });
    v.step(0.1);
    assert!((v.agent.x - 2.5) > grass * 1.3, "path walk {} vs grass {}", v.agent.x - 2.5, grass);
    // saved
    assert_eq!(World::load(&w.save()).unwrap().agent.paved, 1);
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
    w.time = DAY * (3 * SEASON_DAYS) as f64 + DAY * 0.4; // first winter day
    w.set((10, 5), Tile::Soil);
    w.agent.seeds = 3;
    assert_eq!(w.season(), Season::Winter);
    w.decide();
    assert_eq!(w.agent.scores.iter().find(|s| s.0 == Act::Plant).unwrap().1, 0.0, "no planting in winter without a greenhouse");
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
    let s = SEASON_DAYS;
    assert_eq!((season_of(0), season_of(1), season_of(s + 1), season_of(2 * s + 1), season_of(3 * s + 1), season_of(4 * s + 1)),
               (Season::Spring, Season::Spring, Season::Summer, Season::Autumn, Season::Winter, Season::Spring));
    let costs: Vec<_> = (0..MAX_UPGRADES).map(upgrade_cost).collect();
    assert!(costs.windows(2).all(|c| c[1].0 > c[0].0), "coin price rises with every goal");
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

