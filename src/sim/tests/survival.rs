//! Long survival runs, seasons, weather, sleep, food and energy.

use super::*;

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
fn seasons_cycle() {
    let mut w = World::new(1);
    assert_eq!(w.season(), Season::Spring);
    w.time = DAY * (SEASON_DAYS * 3) as f64 + 1.0;
    assert_eq!(w.season(), Season::Winter);
    w.time = DAY * (SEASON_DAYS * 4) as f64 + 1.0;
    assert_eq!(w.season(), Season::Spring);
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
    let hot: Vec<u32> = (1..=2 * SEASON_DAYS).filter(|&d| { w.time = (d - 1) as f64 * DAY; w.heat_wave() }).collect();
    assert!(!hot.is_empty() && hot.len() < (SEASON_DAYS / 2) as usize, "heat days {hot:?}");
    assert!(hot.iter().all(|&d| season_of(d) == Season::Summer));
    w.time = (hot[0] - 1) as f64 * DAY;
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
fn weather_matches_the_season() {
    let mut w = World::new(3);
    for day in 1..=(4 * SEASON_DAYS) {
        w.time = DAY * (day - 1) as f64;
        let cold = w.dry_temp() < 1.5;
        for _ in 0..40 {
            let wx = w.roll_weather();
            assert!(!(cold && matches!(wx, Weather::Rain | Weather::Storm)), "day {day}: {wx:?} in the cold");
            assert!(!(!cold && wx == Weather::Snow), "day {day}: snow in the warm");
            assert!(!(w.season() == Season::Summer && wx == Weather::Snow));
        }
    }
}

#[test]
fn sleep_lasts_until_dawn_even_when_rested() {
    let mut w = World::new(3);
    w.story.on = false; // a Classic farm: no story scene interrupts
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
