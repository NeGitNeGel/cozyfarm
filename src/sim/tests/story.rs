//! Wren's story: the prologue plays on its own, voices, saves, Biscuit's bench.

use super::*;
use super::super::story::{all_scenes, scene, Voice, ATLAS_FIRST, ATLAS_OPEN, ATLAS_SCENES, STORY_UNTIL};

#[test]
fn the_prologue_plays_by_itself_on_the_first_day() {
    for seed in [7, 1, 42] {
        let mut w = World::new(seed);
        run_days(&mut w, 1.5);
        for id in 1..=3 { assert!(w.story.played(id), "seed {seed}: scene {id} has not played"); }
        assert!(w.story.feeding, "seed {seed}: Wren should leave food for Biscuit");
        let bench = scene(3).unwrap().journal;
        let wrote = |j: &str| w.diary.iter().any(|d| d.contains(&j[..20]));
        assert!(wrote(bench.0) || wrote(bench.1), "seed {seed}: the journal misses the bench: {:?}", w.diary);
    }
}

#[test]
fn feeding_biscuit_each_evening_builds_the_bond() {
    let mut w = World::new(7);
    run_days(&mut w, 6.0);
    assert!(w.story.fed >= 4, "fed {} evenings", w.story.fed);
    // two from the bowl by the bench, one or two more from scenes on the way (which ones play by day 6 depends on the walk)
    assert!((2..=4).contains(&w.story.bond), "bond {}", w.story.bond);
}

#[test]
fn scene_ids_are_unique_and_lines_fit_the_font() {
    let mut ids = std::collections::HashSet::new();
    for s in all_scenes() {
        assert!(ids.insert(s.id) && s.id < 128, "scene id {} repeats or is out of range", s.id);
        let texts = s.lines.iter().map(|l| l.text).chain([s.title, s.journal.0, s.journal.1]);
        for t in texts { for c in t.chars() { assert!(c == '\n' || (' '..='~').contains(&c), "scene {}: '{c}' is not plain ASCII", s.id); } }
        // a scene with A lines has B lines too: Wren's mood picks one
        let has = |v| s.lines.iter().any(|l| l.voice == v);
        assert_eq!(has(Voice::A), has(Voice::B), "scene {} has only one voice", s.id);
    }
    assert!(scene(STORY_UNTIL).is_some());
    // the weekly pages: ids in order from ATLAS_FIRST, one per open page
    for (k, s) in ATLAS_SCENES.iter().enumerate() { assert_eq!(s.id, ATLAS_FIRST + k as u16, "atlas pages are numbered in order"); }
    assert!(ATLAS_OPEN as usize <= ATLAS_SCENES.len(), "more pages open than written");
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

#[test]
fn a_ready_scene_waits_for_the_viewer_then_starts_by_itself() {
    let mut w = World::new(7);
    w.step(0.05);
    let (id, _) = w.story.waiting.expect("scene 1 waits to start");
    assert!(w.story.active.is_none() && w.story_speaker().is_some());
    // Wren holds still while it waits
    let at = (w.agent.x, w.agent.y);
    w.step(1.0);
    assert_eq!(at, (w.agent.x, w.agent.y));
    // a tap starts it at once; untapped it starts after a while anyway
    w.story_begin();
    assert_eq!(w.story.active.map(|a| a.0), Some(id));
    let mut v = World::new(7);
    for _ in 0..(super::super::story::WAIT_SECS / 0.05) as usize + 2 { v.step(0.05); }
    assert!(v.story.active.is_some() || v.story.played(id));
}

#[test]
fn next_moves_line_by_line_and_skip_ends_the_scene() {
    let mut w = World::new(7);
    w.step(0.05);
    w.story_begin();
    let first = w.story.active.unwrap().1;
    w.story_next();
    assert!(w.story.active.unwrap().1 > first, "Next goes to a later line");
    // reading time alone moves on too (the game counts it while the clock stands still)
    let i = w.story.active.unwrap().1;
    w.story_tick(30.0);
    assert!(w.story.active.is_none_or(|a| a.1 > i));
    w.story_skip();
    assert!(w.story.active.is_none() && w.story.played(1), "a skipped scene still counts as played");
    assert!(w.story.journal.len() == 1, "and goes in the journal");
}

#[test]
fn every_speaker_has_a_name_and_ezra_stands_by_the_post_office() {
    for s in all_scenes() { for l in s.lines {
        use super::super::story::Who;
        assert!(matches!(l.who, Who::Card | Who::Act) || l.who.name().is_some(), "scene {}: a speaker without a name", s.id);
    } }
    let mut w = World::new(7);
    while !w.story.played(1) { w.step(0.05); w.story_begin(); w.story_skip(); }
    while w.story.waiting.is_none() && w.story.active.is_none() { w.step(0.05); }
    assert!(w.story_has(super::super::story::Who::Ezra));
    let (ex, ey) = w.speaker_xy(super::super::story::Who::Ezra).unwrap();
    assert!(((ex - w.agent.x).powi(2) + (ey - w.agent.y).powi(2)).sqrt() < 6.0, "Ezra waits near Wren at the post office");
}

#[test]
fn tobias_scenes_play_in_spring_and_the_greenhouse_is_mended() {
    for seed in [7, 1, 42] {
        let mut w = World::new(seed);
        let mut at = [0.0f64; 13];
        while w.day() <= SEASON_DAYS {
            w.step(0.05);
            for id in [4, 10, 11, 12] { if w.story.played(id) && at[id as usize] == 0.0 { at[id as usize] = w.time / DAY; } }
        }
        println!("seed {seed}: scenes 4/10/11/12 on day {:.2?}", [at[4], at[10], at[11], at[12]].map(|t| t + 1.0));
        // the frost night is an evening or night; the greenhouse is mended on a later morning, not that same evening
        let night = |t: f64| (0.6..0.95).contains(&t.fract());
        assert!(night(at[11]) && at[12] > at[11] + 0.1 && at[12].fract() < 0.55, "seed {seed}: frost night then the next clear day");
        for id in [4, 10, 11, 12] { assert!(w.story.played(id), "seed {seed}: scene {id} has not played in spring"); }
        assert!(w.has(Building::Greenhouse), "seed {seed}: the greenhouse is mended");
        assert!(w.story.tobias >= 4 && w.story.quilt != 0 && w.story.flag(super::super::story::FLAG_FROST_BOOK));
        assert_eq!(w.agent.faints, 0);
    }
}

#[test]
fn the_frost_night_covers_the_seedlings_and_keeps_its_marks_in_the_save() {
    let mut w = World::new(7);
    while !w.story.played(11) { w.step(0.05); }
    assert!(w.frost_day >= w.day(), "tonight's frost check is spent: the seedlings are covered");
    assert!(w.story.flag(super::super::story::FLAG_FROST_SENSE) && w.story.quilt == super::super::story::QUILT_TOBIAS);
    let l = World::load(&w.save()).expect("loads");
    assert_eq!((l.story.tobias, l.story.flags, l.story.quilt), (w.story.tobias, w.story.flags, w.story.quilt));
    assert!(l.story.played(11));
}

#[test]
fn story_farms_do_not_buy_the_greenhouse_classic_farms_still_do() {
    let mut w = World::new(7);
    assert!(!w.has(Building::Greenhouse));
    let mut c = World::new(7);
    c.story.on = false;
    c.agent.hoe = true; c.agent.axe = true;
    assert_eq!(c.next_building(), Some(Building::Chest));
    w.agent.hoe = true;
    for b in ALL_BUILDINGS { if b != Building::Greenhouse { w.place(b); } }
    assert!(w.next_building().is_none(), "nothing left to buy on a story farm until the greenhouse is mended");
    c.place(Building::Chest);
    assert_eq!(c.next_building(), Some(Building::Greenhouse));
}

#[test]
fn millbrook_scenes_play_in_spring_and_the_folk_keep_their_posts() {
    use super::super::story::{Who, JOB_MITTEN};
    for seed in [7, 1, 42] {
        let mut w = World::new(seed);
        let mut day_of = [0u32; 13];
        let mut seen_out = [false; 4];
        while w.day() <= SEASON_DAYS {
            w.step(0.05);
            for id in 4..=12 { if w.story.played(id) && day_of[id as usize] == 0 { day_of[id as usize] = w.day(); } }
            // once met, Bea stands at the Kettle by day and is indoors at night
            if w.story.played(5) {
                let day_spot = w.folk_xy(Who::Bea);
                if w.daytime() && w.story.active.is_none() && !w.storm_now() { seen_out[0] |= day_spot.is_some(); }
                if w.is_night() { seen_out[1] |= day_spot.is_some(); }
            }
        }
        println!("seed {seed}: scenes 5-8, 10 on days {:?}", [day_of[5], day_of[6], day_of[7], day_of[8], day_of[10]]);
        for id in [5, 6, 7, 8, 10] { assert!(w.story.played(id), "seed {seed}: scene {id} has not played in spring"); }
        assert!(seen_out[0] && !seen_out[1], "seed {seed}: Bea is at the Kettle by day, home at night");
        assert_eq!(w.story.open_jobs(), 0, "seed {seed}: the mitten job is done");
        assert!(w.story.board & (1 << JOB_MITTEN) != 0 && w.story.flag(super::super::story::FLAG_MARBLE));
        assert!(w.story.friend(Who::Bea) >= 1 && w.story.friend(Who::Pip) >= 1 && w.story.friend(Who::Nell) >= 1);
        assert_eq!(w.agent.faints, 0, "seed {seed}");
        let l = World::load(&w.save()).expect("loads");
        assert_eq!((l.story.board, l.story.folk), (w.story.board, w.story.folk));
    }
}

/// First Rain and The First Page: Biscuit comes in out of the rain and follows Wren from then on; the last
/// Saturday of spring Wren draws the atlas's first page at the north shore.
#[test]
fn biscuit_follows_after_the_first_rain_and_the_first_atlas_page_is_drawn() {
    use super::super::story::{FLAG_FOLLOWS, FLAG_SCENT};
    for seed in [7, 1, 42, 13] {
        let mut w = World::new(seed);
        let mut day_of = [0u32; 14];
        let mut followed_before_rain = false;
        while w.day() <= SEASON_DAYS {
            w.step(0.05);
            for id in [9u16, 13] { if w.story.played(id) && day_of[id as usize] == 0 { day_of[id as usize] = w.day(); } }
            if !w.story.played(9) { followed_before_rain |= w.biscuit_follows(); }
        }
        println!("seed {seed}: scenes 9 / 13 on days {:?}", [day_of[9], day_of[13]]);
        assert!(!followed_before_rain, "seed {seed}: Biscuit waits on his bench until the first rain");
        assert!(w.story.played(9), "seed {seed}: First Rain has not played in spring");
        assert!(w.story.played(13), "seed {seed}: The First Page has not played in spring");
        assert!(day_of[13] % 7 == 0 && day_of[13] >= 21, "seed {seed}: scene 13 is a late-spring Saturday, was day {}", day_of[13]);
        assert!(day_of[13] > day_of[9], "seed {seed}");
        assert!(w.story.bond >= 3 && w.story.flag(FLAG_FOLLOWS) && w.story.flag(FLAG_SCENT) && w.story.atlas == 1);
        // he now trots beside Wren, on dry land
        let (x, y) = w.biscuit_xy();
        assert!((x - w.agent.x).hypot(y - w.agent.y) < 2.5 && w.walkable(x, y), "seed {seed}: Biscuit at {x},{y}");
        let l = World::load(&w.save()).expect("loads");
        assert_eq!((l.story.atlas, l.story.flags), (1, w.story.flags));
        assert!(l.biscuit_follows());
    }
}

/// The north shore place is dry, open ground on every seed (the boat and the reeds stand there).
#[test]
fn the_north_shore_is_open_dry_ground() {
    for seed in [7, 1, 42, 13, 99] {
        let w = World::new(seed);
        let (x, y) = terrain::NORTH_SHORE;
        for dx in 0..3 { assert!(!super::super::route::hard(w.tile(x + dx, y)) && w.tile(x + dx, y) != Tile::Tree, "seed {seed}: tile {} blocked", x + dx); }
        assert!(w.find_route(HOUSE, (x, y)).1, "seed {seed}: no way to the north shore");
    }
}


/// Mira's old well is a dry, open spot Wren can walk to, and story saves from before it get it on load.
#[test]
fn the_old_well_stands_on_open_ground_and_older_story_saves_get_it() {
    for seed in [7, 1, 42, 13, 99] {
        let w = World::new(seed);
        let (x, y) = terrain::OLD_WELL;
        assert_eq!(w.tile(x, y), Tile::Wall, "seed {seed}: the well");
        let stand = w.place_xy(super::super::story::Place::OldWell);
        assert!(!super::super::route::hard(w.tile(stand.0, stand.1)) && w.tile(stand.0, stand.1) != Tile::Tree, "seed {seed}");
        assert!(w.find_route(HOUSE, stand).1, "seed {seed}: no way to the old well");
    }
    let mut w = World::new(7);
    let (x, y) = terrain::OLD_WELL;
    w.layout = 3;
    w.map[y * MAP_W + x] = Tile::Grass;
    let l = World::load(&w.save()).expect("loads");
    assert_eq!((l.layout, l.tile(x, y)), (4, Tile::Wall));
}

/// The Five Gears: Marisol comes on a windy summer afternoon, the gears turn up one by one (a well, a box of
/// valentines, Tobias's beans, Hollis's box, Nell's dock) and the sails turn once. No gusts needed.
#[test]
fn marisol_comes_in_summer_and_the_five_gears_are_found() {
    use super::super::story::{Who, FLAG_DIG, FLAG_GAUGE, FLAG_GUARD, FLAG_MILL_OPEN, FLAG_MILL_SPUN};
    let ids = [14u16, 15, 16, 20, 48, 21, 22, 23];
    for seed in [7, 1, 42, 13] {
        let mut w = World::new(seed);
        let mut day_of = [0u32; 8];
        while w.day() <= 3 * SEASON_DAYS && !w.story.played(23) {
            w.step(0.05);
            if w.story.waiting.is_some() { w.story_begin(); }
            if w.story.active.is_some() { w.story_skip(); }
            for (k, &id) in ids.iter().enumerate() { if day_of[k] == 0 && w.story.played(id) { day_of[k] = w.day(); } }
        }
        println!("seed {seed}: scenes {ids:?} on days {day_of:?}");
        for (k, &id) in ids.iter().enumerate() { assert!(day_of[k] > 0, "seed {seed}: scene {id} never played"); }
        for k in 1..8 { assert!(day_of[k] > day_of[k - 1], "seed {seed}: scene {} came before {}", ids[k], ids[k - 1]); }
        assert!(day_of[0] > SEASON_DAYS && day_of[0] <= 2 * SEASON_DAYS, "seed {seed}: Marisol comes in summer");
        assert!(day_of[6] <= 2 * SEASON_DAYS, "seed {seed}: Hollis's box opens in summer");
        assert_eq!(w.story.gears, 5);
        for f in [FLAG_GAUGE, FLAG_DIG, FLAG_GUARD, FLAG_MILL_OPEN, FLAG_MILL_SPUN] { assert!(w.story.flag(f), "seed {seed}: flag {f}"); }
        assert!(w.story.friend(Who::Marisol) >= 2 && w.story.friend(Who::Hollis) >= 4);
        let l = World::load(&w.save()).expect("loads");
        assert_eq!((l.story.gears, l.story.flags, l.story.days.clone()), (5, w.story.flags, w.story.days.clone()));
    }
}

/// Part 9: the bottle, the closed bridge, the storm night and Kite Day all play in summer, on every seed, with no
/// gust sent; Kite Day raises the valley's Breath (two gusts a day), and a storm drowns out a gust.
#[test]
fn the_bottle_the_bridge_the_storm_and_kite_day_play_in_summer() {
    use super::super::story::{wind::Gust, FLAG_FISHPAL, FLAG_HERD, QUILT_PIP};
    let ids = [17u16, 18, 19, 21];
    for seed in [7, 1, 42, 13] {
        let mut w = World::new(seed);
        let mut day_of = [0u32; 4];
        while w.day() <= 3 * SEASON_DAYS && !(w.story.played(23) && ids.iter().all(|&i| w.story.played(i))) {
            w.step(0.05);
            if w.story.waiting.is_some() { w.story_begin(); }
            if w.story.active.is_some() { w.story_skip(); }
            for (k, &id) in ids.iter().enumerate() { if day_of[k] == 0 && w.story.played(id) { day_of[k] = w.day(); } }
        }
        println!("seed {seed}: scenes {ids:?} on days {day_of:?}; 22 {} 23 {}", w.story.played(22), w.story.played(23));
        for (k, &id) in ids.iter().enumerate() {
            assert!(day_of[k] > SEASON_DAYS && day_of[k] <= 2 * SEASON_DAYS + 7, "seed {seed}: scene {id} on day {}", day_of[k]);
        }
        assert_eq!(day_of[3], SEASON_DAYS * 2 - SEASON_DAYS + 21, "seed {seed}: Kite Day is summer day 21");
        assert!(w.story.flag(FLAG_FISHPAL) && w.story.flag(FLAG_HERD) && w.story.quilt & QUILT_PIP != 0, "seed {seed}");
        assert_eq!(w.breath(), 1, "seed {seed}");
        assert_eq!(w.story.trust, 0, "no gust was sent");
    }
    // a storm drowns out the little wind, and spends nothing
    let mut w = World::new(7);
    w.story.done[0] = u32::MAX;
    w.story.done[1] = u32::MAX;
    w.weather = Weather::Storm;
    w.time = (w.time / DAY).floor() * DAY + DAY * 0.5;
    assert!(w.storm_now());
    let left = w.gusts_left();
    assert_eq!(w.gust(w.agent.x, w.agent.y), Gust::Drowned);
    assert_eq!(w.gusts_left(), left);
}

/// Part 10: Wake the Whistler (bearings, sails, cap), Marisol leaves, the first flour (Breath 2), Rosalind's recipe
/// and Bread Day all play in autumn on every seed, with no gust sent.
#[test]
fn the_whistler_wakes_and_bread_day_comes_in_autumn() {
    use super::super::story::{Who, FLAG_LOAF, QUILT_ROSALIND};
    let ids = [24u16, 49, 50, 51, 52, 25, 26, 27];
    for seed in [7, 1, 42, 13] {
        let mut w = World::new(seed);
        let mut day_of = [0u32; 8];
        while w.day() <= 3 * SEASON_DAYS && !w.story.played(27) {
            w.step(0.05);
            if w.story.waiting.is_some() { w.story_begin(); }
            if w.story.active.is_some() { w.story_skip(); }
            for (k, &id) in ids.iter().enumerate() { if day_of[k] == 0 && w.story.played(id) { day_of[k] = w.day(); } }
        }
        println!("seed {seed}: scenes {ids:?} on days {day_of:?} wood {} stone {} flour {}", w.agent.wood, w.agent.stone, w.agent.flour);
        for (k, &id) in ids.iter().enumerate() {
            assert!(day_of[k] > 2 * SEASON_DAYS && day_of[k] <= 3 * SEASON_DAYS, "seed {seed}: scene {id} on day {}", day_of[k]);
        }
        for (a, b) in [(0, 1), (1, 2), (2, 3), (3, 5), (5, 6), (6, 7)] { assert!(day_of[a] <= day_of[b], "seed {seed}: {} before {}", ids[b], ids[a]); }
        assert_eq!(w.breath(), 2, "seed {seed}");
        assert!(w.story.flag(FLAG_LOAF) && w.story.quilt & QUILT_ROSALIND != 0, "seed {seed}");
        assert!(w.folk_xy(Who::Marisol).is_none(), "seed {seed}: Marisol has gone south");
        assert_eq!(w.story.trust, 0, "no gust was sent");
        let l = World::load(&w.save()).expect("loads");
        assert_eq!((l.story.quilt, l.story.flags), (w.story.quilt, w.story.flags));
    }
}

#[test]
fn gordon_the_fair_and_lantern_night_close_the_autumn() {
    use super::super::story::QUILT_NELL;
    for seed in [7, 1, 42, 13] {
        let mut w = World::new(seed);
        let mut day_of = [0u32; 3];
        while w.day() <= 3 * SEASON_DAYS && !w.story.played(30) {
            w.step(0.05);
            if w.story.waiting.is_some() { w.story_begin(); }
            if w.story.active.is_some() { w.story_skip(); }
            for (k, id) in [28u16, 29, 30].into_iter().enumerate() { if day_of[k] == 0 && w.story.played(id) { day_of[k] = w.day(); } }
        }
        println!("seed {seed}: scenes 28-30 on days {day_of:?}");
        assert!(day_of[0] > 2 * SEASON_DAYS && day_of[0] <= day_of[1] && day_of[1] <= day_of[2] && day_of[2] <= 3 * SEASON_DAYS, "seed {seed}: {day_of:?}");
        assert_eq!(w.breath(), 3, "seed {seed}");
        assert!(w.story.quilt & QUILT_NELL != 0, "seed {seed}");
    }
}

#[test]
fn wren_crosses_the_water_and_always_rows_back() {
    use super::super::story::{ACROSS, FLAG_BOAT};
    for seed in [7, 1, 42, 13] {
        let mut w = World::new(seed);
        let mut day_of = [0u32; 3];
        while w.day() <= 4 * SEASON_DAYS && !w.story.played(32) {
            w.step(0.05);
            if w.story.waiting.is_some() { w.story_begin(); }
            if w.story.active.is_some() {
                let across = w.scene_now() == Some(ACROSS);
                w.story_skip();
                if across { assert!(w.walkable(w.agent.x, w.agent.y) && w.agent.x < w.far_bank().0 - 3.0, "seed {seed}: left across the river"); }
            }
            for (k, id) in [31u16, ACROSS, 32].into_iter().enumerate() { if day_of[k] == 0 && w.story.played(id) { day_of[k] = w.day(); } }
        }
        println!("seed {seed}: crossing on days {day_of:?}");
        assert!(day_of[0] > 0 && day_of[1] >= day_of[0] && day_of[2] > day_of[1], "seed {seed}: {day_of:?}");
        assert!(w.story.flag(FLAG_BOAT), "seed {seed}");
        for _ in 0..(14.0 * DAY / 0.05) as u32 { w.step(0.05); if w.story.active.is_some() { w.story_skip(); } }
        assert!(w.story.wool >= 3, "seed {seed}: the weekly trade brings wool ({})", w.story.wool);
        let l = World::load(&w.save()).expect("loads");
        assert_eq!(l.story.wool, w.story.wool);
    }
}

#[test]
fn the_first_snow_and_the_quilt() {
    for seed in [7, 1, 42, 13] {
        let mut w = World::new(seed);
        let mut day_of = [0u32; 2];
        while w.day() <= 4 * SEASON_DAYS && !w.story.played(34) {
            w.step(0.05);
            if w.story.waiting.is_some() { w.story_begin(); }
            if w.story.active.is_some() { w.story_skip(); }
            for (k, id) in [33u16, 34].into_iter().enumerate() { if day_of[k] == 0 && w.story.played(id) { day_of[k] = w.day(); } }
        }
        println!("seed {seed}: snow and quilt on days {day_of:?}");
        assert!(day_of[0] > 3 * SEASON_DAYS && day_of[1] > day_of[0], "seed {seed}: {day_of:?}");
        assert_eq!(w.story.quilt.count_ones(), 8, "seed {seed}: quilt {:b}", w.story.quilt);
    }
}

#[test]
fn the_almanac_the_glass_winter_and_the_millers_letter() {
    use super::super::story::{wind::Gust, FLAG_APPRENTICE};
    for seed in [7, 1, 42, 13] {
        let mut w = World::new(seed);
        let mut day_of = [0u32; 3];
        let mut hushed = false;
        while w.day() <= 4 * SEASON_DAYS && !w.story.played(37) {
            w.step(0.05);
            if w.story.waiting.is_some() { w.story_begin(); }
            if w.story.active.is_some() {
                if w.scene_now() == Some(36) {
                    let left = w.gusts_left();
                    assert_eq!(w.gust(w.agent.x, w.agent.y), Gust::Drowned, "seed {seed}");
                    assert_eq!(w.gusts_left(), left, "seed {seed}: nothing is spent");
                    hushed = true;
                }
                w.story_skip();
            }
            for (k, id) in [35u16, 36, 37].into_iter().enumerate() { if day_of[k] == 0 && w.story.played(id) { day_of[k] = w.day(); } }
        }
        println!("seed {seed}: glass winter on days {day_of:?}");
        assert!(day_of[0] > 3 * SEASON_DAYS && day_of[1] > day_of[0] && day_of[2] > day_of[1] && day_of[2] < 104, "seed {seed}: {day_of:?}");
        assert!(hushed && w.story.flag(FLAG_APPRENTICE), "seed {seed}");
        assert_eq!(w.breath(), 4, "seed {seed}");
    }
}

#[test]
fn the_loaf_beas_night_and_the_long_night() {
    use super::super::story::{over_the_river, QUILT_THORNE};
    for seed in [7, 1, 42, 13] {
        let mut w = World::new(seed);
        let mut day_of = [0u32; 4];
        while w.day() <= 4 * SEASON_DAYS && !w.story.played(40) {
            w.step(0.05);
            if w.story.waiting.is_some() { w.story_begin(); }
            if w.story.active.is_some() {
                let across = w.scene_now().is_some_and(over_the_river);
                w.story_skip();
                if across { assert!(w.agent.x < w.far_bank().0 - 3.0, "seed {seed}: left across the river"); }
            }
            for (k, id) in [38u16, 54, 39, 40].into_iter().enumerate() { if day_of[k] == 0 && w.story.played(id) { day_of[k] = w.day(); } }
        }
        println!("seed {seed}: loaf, Bea and the Long Night on days {day_of:?}");
        assert!(day_of.windows(2).all(|p| p[0] <= p[1]) && day_of[0] > 3 * SEASON_DAYS && day_of[3] >= 104 && day_of[3] <= 108, "seed {seed}: {day_of:?}");
        assert!(w.story.quilt & QUILT_THORNE != 0, "seed {seed}");
    }
}

#[test]
fn the_bridge_stands_and_the_wind_comes_home() {
    use super::super::story::{FLAG_BRIDGE, WIND_SONG};
    use super::super::terrain::{river_x, TWO_PENNY_Y};
    for seed in [7, 1, 42, 13] {
        let mut w = World::new(seed);
        let mut day_of = [0u32; 3];
        while w.day() <= 5 * SEASON_DAYS && !w.story.played(WIND_SONG) {
            w.step(0.05);
            if w.story.waiting.is_some() { w.story_begin(); }
            if w.story.active.is_some() { w.story_skip(); }
            for (k, id) in [41u16, 42, WIND_SONG].into_iter().enumerate() { if day_of[k] == 0 && w.story.played(id) { day_of[k] = w.day(); } }
        }
        println!("seed {seed}: postscript, bridge and song on days {day_of:?}");
        assert!(day_of[0] > 3 * SEASON_DAYS && day_of[1] >= 108 && day_of[1] <= 112 && day_of[2] > 112 && day_of[2] <= 116, "seed {seed}: {day_of:?}");
        assert!(w.story.flag(FLAG_BRIDGE), "seed {seed}");
        assert_eq!(w.breath(), 5, "seed {seed}");
        let x = river_x(TWO_PENNY_Y, seed) as usize;
        assert!(w.walkable(x as f32 + 0.5, TWO_PENNY_Y as f32 + 0.5), "seed {seed}: the bridge is road");
        let l = World::load(&w.save()).expect("loads");
        assert!(l.story.flag(FLAG_BRIDGE) && l.walkable(x as f32 + 0.5, TWO_PENNY_Y as f32 + 0.5), "seed {seed}: and stays so");
    }
}

#[test]
fn year_two_plays_in_order_after_the_wind_song_and_ends_on_the_near_bank() {
    use super::super::story::{SCENES_Y2, WIND_SONG, YEAR2_UNTIL};
    for seed in [7, 1] {
        let mut w = World::new(seed);
        let mut order = vec![];
        while w.day() <= 9 * SEASON_DAYS && !w.story.played(YEAR2_UNTIL) {
            w.step(0.05);
            if w.story.waiting.is_some() { w.story_begin(); }
            if let Some(a) = w.story.active { if SCENES_Y2.iter().any(|s| s.id == a.0) && order.last() != Some(&a.0) { order.push(a.0); }
                let over = super::super::story::over_the_river(a.0);
                w.story_skip();
                if over { assert!(w.agent.x < super::super::terrain::river_x(w.agent.y as usize, seed), "seed {seed}: scene {} left Wren over the river", a.0); }
            }
        }
        assert_eq!(order, SCENES_Y2.iter().map(|s| s.id).collect::<Vec<_>>(), "seed {seed}");
        assert!(w.story.played(WIND_SONG));
    }
}
