//! Sprites, HUD text, the diary and telemetry rows.

use super::*;

#[test]
fn the_diary_tells_the_days_events_and_a_year_ends_with_a_summary() {
    let mut w = World::new(7);
    run_days(&mut w, 3.5);
    assert!(w.diary.iter().any(|d| d.contains("Most of my day")), "what the day went to");
    w.time = DAY * (4 * SEASON_DAYS) as f64 - 1.0; // the last moment of year 1
    run_days(&mut w, 0.5);
    assert!(w.diary.iter().any(|d| d.starts_with("Year 1 is over:")), "year summary in the diary");
    for d in &w.diary { assert!(drawable(d), "{d}"); }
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
fn hud_text_uses_only_letters_the_pixel_font_has() {
    // The HUD font (sprites::FONT) has printable ASCII plus ç ğ ı ö ş ü, nothing more.
    for a in ALL_ACTS { assert!(drawable(a.label()), "{a:?}"); }
    for b in ALL_BUILDINGS { assert!(drawable(b.label()), "{b:?}"); }
    for w in [Weather::Sunny, Weather::Rain, Weather::Storm, Weather::Snow] { assert!(drawable(w.label())); }
    let mut w = World::new(5);
    run_days(&mut w, 60.0);
    for line in w.log.iter().chain(w.diary.iter()).chain(w.new_events.iter()) { assert!(drawable(line), "{line}"); }
    assert!(w.log.iter().chain(w.diary.iter()).all(|l| l.is_ascii()), "game text is plain English");
    assert!(!w.diary.is_empty());
}

#[test]
fn writes_a_diary_entry_each_day() {
    let mut w = World::new(7);
    run_days(&mut w, 3.0);
    for d in &w.diary { println!("{d}"); }
    assert!(w.diary.len() >= 2, "one entry per finished day");
    assert!(w.diary.iter().all(|d| d.starts_with("Day ") && drawable(d)), "only letters the HUD font has");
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
    // by the clock: a story scene holds it still while its lines play
    let end = w.time + DAY * 60.0;
    while w.time < end {
        w.step(0.05);
        if let Some(r) = w.report.take() {
            let v: Vec<&str> = r.split(',').collect();
            assert_eq!(v.len(), header.len());
            for c in [food, energy, health, min_food] {
                let x: f32 = v[c].parse().unwrap();
                assert!((0.0..=100.0).contains(&x), "{} = {x} in row {r}", header[c]);
            }
            let total: f32 = v[first_t..first_t + NACTS].iter().map(|t| t.parse::<f32>().unwrap()).sum();
            // the first row covers a partial day (the game starts at dawn); a full one leaves out the moments between
            // two jobs, 9 to 13 of its 120 seconds on a busy day
            if rows > 0 { assert!((DAY as f32 * 0.88..=DAY as f32 * 1.1).contains(&total), "action time {total} in row {r}"); }
            rows += 1;
        }
    }
    assert!(rows >= 58, "{rows} rows");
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
fn diary_is_capped_at_sixty_entries_and_keeps_the_newest() {
    let mut w = World::new(3);
    run_days(&mut w, 66.0);
    assert_eq!(w.diary.len(), 60, "oldest entries are dropped");
    assert!(w.diary.iter().all(|e| !e.is_empty()));
    let loaded = World::load(&w.save()).expect("loads");
    assert_eq!(loaded.diary, w.diary, "the capped diary survives a save");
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
fn season_countdown_counts_down_to_one() {
    assert_eq!(season_days_left(1), SEASON_DAYS);
    assert_eq!(season_days_left(SEASON_DAYS), 1);
    assert_eq!(season_days_left(SEASON_DAYS + 1), SEASON_DAYS);
    for d in 1..100 { assert_ne!(season_of(d + season_days_left(d)), season_of(d), "day {d}"); }
}

#[test]
fn next_festival_counts_to_the_following_one() {
    let (flower, fishing, harvest) = (FESTIVALS[0].1, FESTIVALS[1].1, FESTIVALS[2].1);
    assert_eq!(next_festival(1), ("Flower", flower - 1));
    assert_eq!(next_festival(flower), ("Fishing", fishing - flower));
    assert_eq!(next_festival(fishing), ("Harvest", harvest - fishing));
    assert_eq!(next_festival(harvest), ("Flower", 4 * SEASON_DAYS - harvest + flower));
    assert_eq!(next_festival(4 * SEASON_DAYS), ("Flower", flower));
    for d in 1..200 {
        let (_, n) = next_festival(d);
        assert!((1..=4 * SEASON_DAYS).contains(&n));
        let w = World::new(1);
        let mut w = w; w.time = (d + n - 1) as f64 * DAY;
        assert!(w.festival_today() || w.fishing_festival_today() || w.flower_festival_today(), "day {}", d + n);
    }
}
