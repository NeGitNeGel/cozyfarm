//! Wren's story: the prologue plays on its own, voices, saves, Biscuit's bench.

use super::*;
use super::super::story::{scene, Voice, SCENES, STORY_UNTIL};

#[test]
fn the_prologue_plays_by_itself_on_the_first_day() {
    for seed in [7, 1, 42] {
        let mut w = World::new(seed);
        run_days(&mut w, 1.5);
        for id in 1..=3 { assert!(w.story.played(id), "seed {seed}: scene {id} has not played"); }
        assert!(w.story.feeding, "seed {seed}: Wren should leave food for Biscuit");
        assert!(w.diary.iter().any(|d| d.contains("Biscuit")), "seed {seed}: the journal misses the bench: {:?}", w.diary);
    }
}

#[test]
fn feeding_biscuit_each_evening_builds_the_bond() {
    let mut w = World::new(7);
    run_days(&mut w, 6.0);
    assert!(w.story.fed >= 4, "fed {} evenings", w.story.fed);
    assert_eq!(w.story.bond, 2);
}

#[test]
fn scene_ids_are_unique_and_lines_fit_the_font() {
    let mut ids = std::collections::HashSet::new();
    for s in SCENES {
        assert!(ids.insert(s.id) && s.id < 128, "scene id {} repeats or is out of range", s.id);
        let texts = s.lines.iter().map(|l| l.text).chain([s.title, s.journal.0, s.journal.1]);
        for t in texts { for c in t.chars() { assert!(c == '\n' || (' '..='~').contains(&c), "scene {}: '{c}' is not plain ASCII", s.id); } }
        // a scene with A lines has B lines too: Wren's mood picks one
        let has = |v| s.lines.iter().any(|l| l.voice == v);
        assert_eq!(has(Voice::A), has(Voice::B), "scene {} has only one voice", s.id);
    }
    assert!(scene(STORY_UNTIL).is_some());
}

#[test]
fn a_scene_survives_save_and_load() {
    let mut w = World::new(7);
    while w.story.active.is_none() { w.step(0.05); }
    w.step(0.5);
    let before = w.story.active;
    let l = World::load(&w.save()).expect("loads");
    assert!(l.story.on);
    assert_eq!(l.story.active.map(|a| (a.0, a.1, a.3)), before.map(|a| (a.0, a.1, a.3)));
    let mut w = World::new(1);
    run_days(&mut w, 2.0);
    let l = World::load(&w.save()).expect("loads");
    assert_eq!((l.story.done, l.story.bond, l.story.fed, l.story.feeding), (w.story.done, w.story.bond, w.story.fed, w.story.feeding));
}

#[test]
fn saves_from_before_the_story_stay_classic_farms() {
    let mut w = World::new(7);
    w.story.on = false;
    run_days(&mut w, 1.0);
    let l = World::load(&w.save()).expect("loads");
    assert!(!l.story.on && !l.story.played(1));
}
