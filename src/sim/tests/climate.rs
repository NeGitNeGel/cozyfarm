//! Climate: temperature, wind, soil water, snow and ice, crop needs, frost and the greenhouse.

use super::*;

/// A year of weather, one line a day: `cargo test --release -q climate_table -- --ignored --nocapture`.
#[test]
#[ignore]
fn climate_table() {
    let mut w = World::new(std::env::var("COZY_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(7));
    w.agent.task = Some(Task { act: Act::Wander, target: HOUSE, work: 1e9 });
    w.agent.food = 100.0;
    for _ in 0..4 * SEASON_DAYS {
        let (mut lo, mut hi, mut wl, mut wh, mut ws) = (99f32, -99f32, 9f32, 0f32, 0f32);
        let n = (DAY / 0.05) as usize;
        for _ in 0..n { w.step(0.05); w.agent.food = 100.0; w.agent.energy = 100.0; w.agent.health = 100.0;
            let t = w.temperature(); lo = lo.min(t); hi = hi.max(t); wl = wl.min(w.wind); wh = wh.max(w.wind); ws += w.wind; }
        println!("day {:2} {:6} {:6} mean {:5.1} lo {:5.1} hi {:5.1} wind {:.2}..{:.2} avg {:.2} soil {:.2} snow {:.2} ice {:.2}",
            w.day() - 1, w.season().label(), w.weather.label(), w.day_temp(), lo, hi, wl, wh, ws / n as f32, w.soil_water, w.snow, w.ice);
    }
}

/// Wind drifts: no jumps from one step to the next, and a year has both calm spells (sails still) and breezy ones.
#[test]
fn wind_changes_gradually_with_calm_and_breezy_spells() {
    let mut w = World::new(11);
    w.agent.task = Some(Task { act: Act::Wander, target: HOUSE, work: 1e9 });
    let (mut calm, mut breezy, mut biggest) = (0, 0, 0f32);
    let mut last = w.wind;
    for _ in 0..(DAY * 28.0 / 0.05) as usize {
        w.step(0.05);
        w.agent.food = 100.0; w.agent.energy = 100.0;
        biggest = biggest.max((w.wind - last).abs());
        last = w.wind;
        if w.wind < SAIL_CUT_IN_T { calm += 1; }
        if w.wind > 0.45 { breezy += 1; }
    }
    // 0.05 sim s is 36 game seconds: the wind may not swing by more than a hair in that time
    assert!(biggest < 0.01, "wind jumped by {biggest} in one step");
    assert!(calm > 500 && breezy > 500, "calm {calm}, breezy {breezy} steps");
}
const SAIL_CUT_IN_T: f32 = crate::sim::climate::SAIL_CUT_IN;

/// Summer is warm and frost-free, winter freezes; afternoons are warmer than the small hours.
#[test]
fn temperature_follows_the_season_and_the_hour() {
    let mut w = World::new(5);
    let at = |w: &mut World, day: u32, phase: f64| { w.time = DAY * (day - 1) as f64 + DAY * phase; w.temperature() };
    // the middle week of summer and of winter
    let (mid_summer, mid_winter) = (SEASON_DAYS + 11..=SEASON_DAYS + 17, 3 * SEASON_DAYS + 11..=3 * SEASON_DAYS + 17);
    let summer: Vec<f32> = mid_summer.clone().map(|d| at(&mut w, d, 0.6)).collect();
    let winter: Vec<f32> = mid_winter.clone().map(|d| at(&mut w, d, 0.6)).collect();
    assert!(summer.iter().sum::<f32>() / 7.0 > 18.0, "{summer:?}");
    assert!(winter.iter().sum::<f32>() / 7.0 < 6.0, "{winter:?}");
    assert!(mid_winter.into_iter().any(|d| at(&mut w, d, 0.12) < 0.0), "no frost in winter");
    assert!(mid_summer.into_iter().all(|d| at(&mut w, d, 0.12) > 3.0), "frost in summer");
    assert!(at(&mut w, SEASON_DAYS + 12, 0.62) > at(&mut w, SEASON_DAYS + 12, 0.12) + 4.0, "afternoon must be warmer than night");
}

/// Snow falls only when it is cold, lies through the cold, and is gone by summer; the pond ices over in a hard winter.
#[test]
fn snow_and_ice_come_with_the_cold() {
    let mut w = World::new(3);
    w.agent.task = Some(Task { act: Act::Wander, target: HOUSE, work: 1e9 });
    let (mut snowy_cold, mut most_snow, mut most_ice) = (true, 0f32, 0f32);
    for _ in 0..(DAY * (4 * SEASON_DAYS) as f64 / 0.1) as usize {
        w.step(0.1);
        w.agent.food = 100.0; w.agent.energy = 100.0;
        // the day's weather is rolled at midnight from that hour's temperature (a cold spell may ease by noon)
        if w.weather == Weather::Snow && w.phase() < 0.002 { snowy_cold &= w.dry_temp() < 1.6; }
        most_snow = most_snow.max(w.snow); most_ice = most_ice.max(w.ice);
        if w.season() == Season::Summer { assert!(w.snow < 0.01 && w.ice < 0.01, "snow or ice on day {}", w.day()); }
    }
    assert!(snowy_cold);
    assert!(most_snow > 0.5 && most_ice > 0.5, "snow {most_snow}, ice {most_ice}");
}

/// Rain soaks the soil, sun dries it; dry soil slows growth; the well keeps the field watered.
#[test]
fn soil_water_rises_with_rain_and_dries_in_sun() {
    let mut w = World::new(1);
    w.time = DAY * (SEASON_DAYS + 12) as f64 + DAY * 0.3; // a mid-summer morning
    w.last_day = w.day();
    w.agent.task = Some(Task { act: Act::Wander, target: HOUSE, work: 1e9 });
    w.weather = Weather::Sunny; w.soil_water = 0.6;
    for _ in 0..500 { w.step(0.1); }
    let dried = w.soil_water;
    assert!(dried < 0.5, "sun should dry the soil: {dried}");
    let slow = w.water_growth();
    w.weather = Weather::Rain;
    for _ in 0..100 { w.step(0.1); }
    assert!(w.soil_water > dried + 0.2 && w.water_growth() > slow);
    w.weather = Weather::Sunny; w.soil_water = 0.0; w.time = DAY * 10.5;
    w.set(Building::Well.site(), Tile::Well);
    w.step(0.1);
    assert!(w.soil_water >= crate::sim::climate::WELL_WATER - 0.01);
}

/// Every crop has its own warmth needs; frost kills tender crops outdoors but not hardy ones.
#[test]
fn frost_kills_tender_crops_but_not_hardy_ones() {
    assert!(CropKind::Pumpkin.temp_growth(9.0) == 0.0 && CropKind::Carrot.temp_growth(9.0) > 0.0);
    assert!(CropKind::Potato.temp_growth(18.0) == 1.0 && CropKind::Potato.temp_growth(35.0) == 0.0);
    let mut w = World::new(2);
    w.time = DAY * 25.1; // a winter night
    w.last_day = w.day();
    w.weather = Weather::Sunny;
    while w.temperature() > crate::sim::climate::FROST_KILL { w.time += DAY; w.last_day = w.day(); }
    w.agent.task = Some(Task { act: Act::Wander, target: HOUSE, work: 1e9 });
    w.set((HOUSE.0 + 6, HOUSE.1 + 4), Tile::Crop { growth: 0.5, kind: CropKind::Potato });
    w.set((HOUSE.0 + 7, HOUSE.1 + 4), Tile::Crop { growth: 0.5, kind: CropKind::Carrot });
    w.step(0.05);
    assert_eq!(w.tile(HOUSE.0 + 6, HOUSE.1 + 4), Tile::Soil, "potato must die in frost");
    assert!(matches!(w.tile(HOUSE.0 + 7, HOUSE.1 + 4), Tile::Crop { kind: CropKind::Carrot, .. }), "carrots are hardy");
    assert_eq!(w.frost_losses, 1);
}

/// Nothing is sown outdoors in winter; with a greenhouse the farmer sows its beds instead and they grow.
#[test]
fn winter_crops_go_under_glass() {
    let mut w = World::new(7);
    w.time = DAY * (3 * SEASON_DAYS + 13) as f64 + DAY * 0.5; // mid-winter
    w.last_day = w.day();
    w.snow = 1.0;
    w.agent.seeds = 5; w.agent.potato_seeds = 5; w.agent.wood = 10;
    let soil = Some((HOUSE.0 + 6, HOUSE.1 + 4));
    assert!(!w.sow_outdoors_ok(CropKind::Carrot) && !w.sow_outdoors_ok(CropKind::Potato) && !w.sow_outdoors_ok(CropKind::Pumpkin));
    assert_eq!(w.sowing_plan(soil), None, "no greenhouse: seeds are kept");
    w.set(Building::Greenhouse.site(), Tile::Greenhouse);
    let (at, _) = w.sowing_plan(soil).expect("greenhouse beds");
    assert_eq!(at, Building::Greenhouse.site());
    w.perform(Task { act: Act::Plant, target: at, work: 0.0 });
    assert!(matches!(w.greenhouse[0], Tile::Crop { .. }));
    w.agent.task = Some(Task { act: Act::Wander, target: HOUSE, work: 1e9 });
    for _ in 0..400 { w.step(0.05); w.agent.food = 100.0; }
    assert!(matches!(w.greenhouse[0], Tile::Crop { growth, .. } if growth > 0.3), "{:?}", w.greenhouse[0]);
    // and in summer, outdoors it is again
    w.time = DAY * (SEASON_DAYS + 12) as f64 + DAY * 0.5; w.snow = 0.0;
    w.weather = Weather::Sunny;
    assert!(w.sow_outdoors_ok(CropKind::Carrot) && w.sow_outdoors_ok(CropKind::Potato));
}

/// The windmill grinds only while its sails turn: not in a calm, not with sails furled in a gale.
#[test]
fn the_mill_needs_wind() {
    let mut w = World::new(4);
    w.set(Building::Windmill.site(), Tile::Windmill);
    w.agent.wheat = 6;
    w.wind = 0.05;
    assert!(!w.can_mill());
    w.wind = 0.4;
    assert!(w.can_mill() && w.sail_speed() > 0.0);
    w.wind = 0.95;
    assert!(!w.can_mill());
}


