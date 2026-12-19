//! The yearly festivals (on the story's dates), special days and the trader.

use super::*;

#[test]
fn harvest_festival_pays_a_prize_on_autumn_day_20() {
    let mut w = World::new(7);
    w.agent.harvested = 5;
    w.time = DAY * (FESTIVALS[2].1 - 2) as f64 + DAY * 0.5;
    w.last_day = w.day();
    run_days(&mut w, 0.3);
    assert!(!w.log.iter().any(|l| l.contains("harvest festival")), "too early");
    while w.day() < FESTIVALS[2].1 { w.step(0.05); } // day 21 starts; check before the 6-line log scrolls
    let hit = w.log.iter().filter(|l| l.contains("harvest festival")).count();
    assert_eq!(hit, 1);
}

#[test]
fn flower_festival_pays_for_beds_on_spring_day_14() {
    let mut w = World::new(7);
    w.story.on = false;
    assert!(!w.flower_festival_today());
    w.time = DAY * (FESTIVALS[0].1 - 2) as f64;
    w.last_day = w.day();
    w.agent.beds = 12;
    run_days(&mut w, 0.5);
    assert!(!w.log.iter().any(|l| l.contains("flower festival")), "too early");
    let coins = w.agent.coins;
    run_days(&mut w, 1.0); // day 14 starts
    assert!(w.flower_festival_today());
    assert!(w.log.iter().any(|l| l.contains("flower festival") && l.contains("7-coin")), "{:?}", w.log);
    assert!(w.agent.coins >= coins + 7);
    // without any bed there is no prize
    let mut bare = World::new(7);
    bare.time = DAY * (FESTIVALS[0].1 - 2) as f64;
    bare.last_day = bare.day();
    run_days(&mut bare, 1.5);
    assert!(!bare.log.iter().any(|l| l.contains("flower festival")));
}

#[test]
fn fishing_contest_pays_for_the_basket_on_summer_day_21() {
    let mut w = World::new(7);
    w.time = DAY * (FESTIVALS[1].1 - 2) as f64 + 1.0; // the day before the contest
    assert!(!w.fishing_festival_today());
    w.agent.fish = 8;
    w.agent.energy = 100.0;
    let coins = w.agent.coins;
    run_days(&mut w, 1.0);
    assert!(w.fishing_festival_today());
    assert!(w.log.iter().any(|l| l.contains("fishing contest")), "{:?}", w.log);
    assert!(w.agent.coins >= coins + 4);
    let mut bare = World::new(7);
    bare.time = DAY * (FESTIVALS[1].1 - 2) as f64 + 1.0;
    bare.agent.fish = 0;
    run_days(&mut bare, 1.0);
    assert!(!bare.log.iter().any(|l| l.contains("fishing contest")));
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
