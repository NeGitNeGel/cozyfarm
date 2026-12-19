//! Walking routes: nobody walks on water or through walls; the river is crossed on the road bridge, never at the
//! broken Two-Penny Bridge.

use super::*;
use super::super::route::hard;
use super::super::story::{Place, Who};

fn wet(w: &World, x: f32, y: f32) -> bool {
    x >= 0.0 && y >= 0.0 && matches!(w.tile(x as usize, y as usize), Tile::Pond | Tile::Wall)
}

/// Wren goes round ponds, the river and walls, and reaches every job by land.
#[test]
fn wren_never_walks_on_water_or_through_walls() {
    for seed in [7, 1, 42, 13] {
        let mut w = World::new(seed);
        let end = w.time + DAY * 120.0;
        let mut wet_steps = 0;
        while w.time < end {
            w.step(0.05);
            if w.agent.moving && wet(&w, w.agent.x, w.agent.y) { wet_steps += 1; }
        }
        assert_eq!(wet_steps, 0, "seed {seed}: Wren walked on water or a wall");
        assert_eq!(w.walk_fails, 0, "seed {seed}: a job could not be reached by land");
    }
}

/// The way into the village crosses the river on the road bridge; the Two-Penny crossing stays closed.
#[test]
fn routes_cross_the_river_only_on_the_bridge() {
    for seed in [7, 1, 42, 13] {
        let w = World::new(seed);
        for p in [Place::Kettle, Place::WarmCrust, Place::Whistler, Place::StillwaterDock, Place::TwoPenny, Place::RumorBoard] {
            let to = w.place_xy(p);
            let (route, reached) = w.find_route(HOUSE, to);
            assert!(reached, "seed {seed}: no way to {p:?} at {to:?}");
            for t in &route[1..route.len() - 1] {
                assert!(!hard(w.tile(t.0, t.1)), "seed {seed}: the way to {p:?} goes over {:?} at {t:?}", w.tile(t.0, t.1));
            }
        }
        // straight across the river at the broken bridge: the route goes round by the road bridge instead
        let y = terrain::TWO_PENNY_Y;
        let rx = terrain::river_x(y, seed) as usize;
        let (route, reached) = w.find_route((rx - 4, y), (rx + 4, y));
        assert!(reached && route.len() > 20, "seed {seed}: crossed at the broken bridge ({} steps)", route.len());
        assert!(route.iter().all(|t| w.tile(t.0, t.1) != Tile::Pond), "seed {seed}: waded the river");
    }
}

/// Companions and village folk stand on dry land: beside Wren at the end of the dock, at their posts by day.
#[test]
fn companions_and_folk_stand_on_dry_land() {
    for seed in [7, 1, 42, 13] {
        let mut w = World::new(seed);
        let d = terrain::STILL_DOCK;
        w.agent.x = d.0 as f32 + 0.5; w.agent.y = d.1 as f32 + 1.5;
        for (dx, dy) in [(1.4, 0.0), (-1.4, 0.3)] {
            let (x, y) = w.beside_wren(dx, dy);
            assert!(!wet(&w, x, y), "seed {seed}: companion in the lake at {x},{y}");
        }
        // everyone met, at noon
        w.story.done = [u32::MAX; 4];
        w.time = (w.time / DAY).floor() * DAY + DAY * 0.45;
        w.agent.x = HOUSE.0 as f32 + 0.5; w.agent.y = HOUSE.1 as f32 + 2.5;
        for who in [Who::Ezra, Who::Bea, Who::Rosalind, Who::Pip, Who::Hollis, Who::Nell, Who::Tobias] {
            if let Some((x, y)) = w.speaker_xy(who) {
                assert!(!wet(&w, x, y), "seed {seed}: {who:?} stands on water or a wall at {x},{y}");
            }
        }
    }
}

/// A job aimed at the water (say, a wander target on the pond) ends on the bank.
#[test]
fn a_job_on_the_water_ends_on_the_bank() {
    let mut w = World::new(7);
    w.story.on = false;
    let pond = (0..MAP_W * MAP_H).map(|i| (i % MAP_W, i / MAP_W)).find(|p| in_home(p.0, p.1) && w.tile(p.0, p.1) == Tile::Pond).unwrap();
    w.agent.task = Some(Task { act: Act::Wander, target: pond, work: 1e9 });
    for _ in 0..4000 { w.step(0.05); if !w.agent.moving && w.walk_to.is_some() { break; } }
    assert!(!wet(&w, w.agent.x, w.agent.y), "stood in the pond at {},{}", w.agent.x, w.agent.y);
    assert!((w.agent.x - pond.0 as f32 - 0.5).abs() < 5.0 && (w.agent.y - pond.1 as f32 - 0.5).abs() < 5.0);
}

