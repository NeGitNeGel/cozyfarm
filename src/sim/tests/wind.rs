//! The wind (the viewer's gusts): a few a day, noticed or let go, never harmful, kept in the save.

use super::*;
use super::super::story::wind::Gust;

/// A story farm on day 2 around noon, with no scene playing or waiting and Wren rested and fed.
fn calm_noon(seed: u32) -> World {
    let mut w = World::new(seed);
    run_days(&mut w, 1.45);
    let mut guard = 0;
    while (w.story.active.is_some() || w.story.waiting.is_some()) && guard < 20_000 { w.step(0.05); guard += 1; }
    w.agent.energy = 80.0;
    w.agent.food = 80.0;
    if matches!(w.agent.task, Some(Task { act: Act::Sleep | Act::Eat | Act::Shelter, .. })) { w.agent.task = None; }
    w
}

/// A spot a few tiles from Wren that can be stood on.
fn near_spot(w: &World) -> (f32, f32) {
    for (dx, dy) in [(5, 0), (-5, 0), (0, 5), (0, -5), (4, 4), (-4, -4)] {
        let (x, y) = (w.agent.x + dx as f32, w.agent.y + dy as f32);
        if w.walkable(x, y) { return (x, y); }
    }
    (w.agent.x, w.agent.y)
}

#[test]
fn one_gust_a_day_at_first_and_it_comes_back_at_dawn() {
    let mut w = calm_noon(7);
    assert_eq!(w.gusts_left(), 1);
    let (x, y) = near_spot(&w);
    assert_ne!(w.gust(x, y), Gust::NoneLeft);
    assert_eq!(w.gusts_left(), 0);
    assert_eq!(w.gust(x, y), Gust::NoneLeft, "a second gust the same day is not there");
    let day = w.day();
    while w.day() == day { w.step(0.05); }
    assert_eq!(w.gusts_left(), 1, "the wind is back at dawn");
}

#[test]
fn a_gust_near_wren_is_followed_and_teaches_trust() {
    for seed in [7, 1, 42] {
        let mut w = calm_noon(seed);
        let (x, y) = near_spot(&w);
        let before = w.story.trust;
        assert_eq!(w.gust(x, y), Gust::Followed, "seed {seed}");
        assert_eq!(w.story.trust, before + 1);
        assert!(matches!(w.agent.task, Some(Task { act: Act::Wander, .. })), "seed {seed}: Wren goes to look");
        assert!(w.story.musing.is_some(), "seed {seed}: Wren says something about the wind");
        // and actually walks over there, on dry land
        let start = (w.agent.x - x).hypot(w.agent.y - y);
        let mut closest = start;
        for _ in 0..200 { w.step(0.05); assert!(w.walkable(w.agent.x, w.agent.y)); closest = closest.min((w.agent.x - x).hypot(w.agent.y - y)); }
        assert!(closest < 1.5, "seed {seed}: Wren got only within {closest:.1} tiles (from {start:.1})");
        assert!(w.story.journal.iter().any(|l| l.contains("breeze") || l.contains("wind")), "seed {seed}");
    }
}

#[test]
fn a_far_gust_goes_unnoticed_and_a_tired_wren_lets_it_go() {
    let mut w = calm_noon(7);
    let far = if w.agent.x < MAP_W as f32 / 2.0 { (w.agent.x + 60.0, w.agent.y) } else { (w.agent.x - 60.0, w.agent.y) };
    assert_eq!(w.gust(far.0, far.1), Gust::Unnoticed);
    let mut w = calm_noon(7);
    w.agent.energy = 20.0;
    let task_before = w.agent.task.map(|t| (t.act, t.target));
    let (x, y) = near_spot(&w);
    assert_eq!(w.gust(x, y), Gust::Ignored);
    assert!(w.agent.task.map(|t| (t.act, t.target)) == task_before, "a tired Wren keeps doing what they were doing");
    assert!(w.story.journal.iter().any(|l| l.contains("Not today, wind")));
    assert_eq!(w.story.trust, 0);
}

#[test]
fn a_gust_through_a_scene_warms_its_voice() {
    let mut w = World::new(7);
    // the opening letter plays on the first morning
    let mut guard = 0;
    while w.story.active.is_none() && guard < 20_000 { w.step(0.05); guard += 1; if w.story.waiting.is_some() { w.story_begin(); } }
    let a = w.story.active.expect("a scene plays on day 1");
    let (x, y) = (w.agent.x, w.agent.y);
    assert_eq!(w.gust(x, y), Gust::Warmed);
    assert!(w.story.active.is_some_and(|b| b.0 == a.0 && b.3), "same scene, lighter voice");
}

#[test]
fn the_wind_keeps_in_the_save_and_classic_farms_have_none() {
    let mut w = calm_noon(7);
    let (x, y) = near_spot(&w);
    w.gust(x, y);
    let l = World::load(&w.save()).expect("loads");
    assert_eq!((l.story.trust, l.story.gust_day, l.story.gusts_used, l.story.wind_day),
               (w.story.trust, w.story.gust_day, w.story.gusts_used, w.story.wind_day));
    assert_eq!(l.gusts_left(), 0);
    let mut c = World::new(7);
    c.story.on = false;
    assert_eq!(c.gusts_left(), 0);
    assert_eq!(c.gust(c.agent.x, c.agent.y), Gust::NoneLeft);
}

/// Gusts never gate the story: with no gust sent, every scene this build has plays (within a year), and Wren's
/// trust in the wind stays 0. Keep it passing as later parts raise STORY_UNTIL.
#[test]
fn the_story_plays_on_with_no_wind_at_all() {
    use super::super::story::{all_scenes, scene_open};
    let ids: Vec<u16> = all_scenes().filter(|s| scene_open(s.id)).map(|s| s.id).collect();
    for seed in [7, 42] {
        let mut w = World::new(seed);
        let year = 6 * SEASON_DAYS; // Year 2 spring runs on after the Wind Song
        while w.day() <= year && !ids.iter().all(|&id| w.story.played(id)) {
            w.step(0.05);
            if w.story.waiting.is_some() { w.story_begin(); }
            if w.story.active.is_some() { w.story_skip(); }
        }
        let missing: Vec<u16> = ids.iter().copied().filter(|&id| !w.story.played(id)).collect();
        assert!(missing.is_empty(), "seed {seed}: scenes {missing:?} never played without wind");
        assert_eq!((w.story.trust, w.story.gusts_used), (0, 0), "seed {seed}");
    }
}
