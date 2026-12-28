//! Villagers (render-only) walking between their cottages and the market.

use crate::*;
use sprites_folk::{BACK, FRONT, SIDEWAYS};

/// How far one step goes, tiles.
pub(crate) const STEP: f32 = 0.45;

/// Rows from the top of a person's picture to the spot they stand on (their feet reach a little past it).
pub(crate) const FOOT: f32 = 24.0;

/// Which side of someone we see when they walk along (dx, dy).
pub(crate) fn heading(dx: f32, dy: f32) -> usize { if dx.abs() >= dy.abs() { SIDEWAYS } else if dy < 0.0 { BACK } else { FRONT } }

/// Speed of a walking villager (tiles per second of animation time, real time x game speed) and how long they stay at the market stall.
pub(crate) const VILLAGER_SPEED: f32 = 1.1;
pub(crate) const VILLAGER_AT_MARKET: f32 = 12.0;

/// A villager (render-only): walks from their own cottage door along the road to the farm's market stall and back,
/// resting at both ends. At dusk, or when a storm comes, they turn for home and go in through their door.
pub(crate) struct Villager { pub(crate) route: Vec<(f32, f32)>, lens: Vec<f32>, pub(crate) total: f32, at_home: f32, pub(crate) s: f32 }

impl Villager {
    /// Villager `i` lives in cottage `i` (of the village's cottages); their walk to the market, as waypoints in tiles.
    pub(crate) fn new(seed: u32, i: usize) -> Villager {
        let homes: Vec<(usize, usize, u8)> = sim::terrain::village_spots(seed).into_iter().filter(|v| v.2 < 2).collect();
        let (hx, hy, _) = homes[i % homes.len()];
        let ry = sim::terrain::road_y(hx + 1, seed) as f32;
        // out of the door (bottom middle of the cottage), round the side if the cottage stands below the road
        let mut route = vec![(hx as f32 + sim::HOUSE_WIDE as f32 / 2.0, hy as f32 + 1.2)];
        if hy as f32 > ry { route.push((hx as f32 - 0.5, hy as f32 + 1.2)); route.push((hx as f32 - 0.5, ry + 0.6)); }
        else { route.push((hx as f32 + sim::HOUSE_WIDE as f32 / 2.0, ry + 0.6)); }
        let end = sim::HOME.0 + sim::HOME.2;
        // along the road, west column by column; where the road steps a row it turns within its own column
        // (the road's tiles), so it never cuts a corner over the water beside it
        for x in (end..hx).rev() {
            let (here, next) = (sim::terrain::road_y(x, seed), sim::terrain::road_y(x.saturating_sub(1), seed));
            route.push((x as f32 + 0.5, here as f32 + 0.6));
            if next != here && x > end { route.push((x as f32 + 0.5, next as f32 + 0.6)); }
        }
        // round the south side of Wren's field, never through the crops, and up to the counter, side by side
        let (hx, hy, spot) = (HOUSE.0 as f32, HOUSE.1 as f32, HOUSE.0 as f32 + 1.4 + (i % 3) as f32 * 0.6);
        route.extend([(hx + 12.0, hy + 9.4), (spot, hy + 9.4), (spot, hy + 4.7)]);
        let lens: Vec<f32> = route.windows(2).map(|w| (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1)).collect();
        let total = lens.iter().sum();
        let mut v = Villager { route, lens, total, at_home: 40.0 + i as f32 * 25.0, s: 0.0 };
        v.s = (i as f32 * 61.0) % v.cycle();
        v
    }
    /// Puts the villager indoors (the game was opened after dark, or in a storm).
    pub(crate) fn stay_in(&mut self) { self.s = 2.0 * self.walk() + VILLAGER_AT_MARKET + 0.1; }
    pub(crate) fn walk(&self) -> f32 { self.total / VILLAGER_SPEED }
    pub(crate) fn cycle(&self) -> f32 { 2.0 * self.walk() + VILLAGER_AT_MARKET + self.at_home }

    /// Moves the villager's day on by `dt` seconds of animation time; `home_time` (dusk, night, a storm) sends them home and keeps them in.
    pub(crate) fn advance(&mut self, dt: f32, home_time: bool) {
        let (walk, back) = (self.walk(), self.walk() + VILLAGER_AT_MARKET);
        if !home_time { self.s = (self.s + dt) % self.cycle(); return; }
        // on the way out: turn round where they stand; at the stall: set off home now
        if self.s < walk { self.s = back + walk - self.s; } else if self.s < back { self.s = back; }
        // indoors they stay put until it is time to go out again
        if self.s < back + walk { self.s += dt; }
    }

    /// Where the villager is (tiles), which side of them we see (a view of `sprites_folk`), whether they face left, the
    /// steps they have walked (None while standing) and how visible they are (they fade going in and out through their door); None while indoors.
    pub(crate) fn at(&self) -> Option<(f32, f32, usize, bool, Option<f32>, f32)> {
        let (walk, s) = (self.walk(), self.s);
        let (dist, back) = if s < walk { (s * VILLAGER_SPEED, false) } else if s < walk + VILLAGER_AT_MARKET { (self.total, false) }
            else if s < 2.0 * walk + VILLAGER_AT_MARKET { (self.total - (s - walk - VILLAGER_AT_MARKET) * VILLAGER_SPEED, true) } else { return None };
        let moving = s < walk || (s >= walk + VILLAGER_AT_MARKET && s < 2.0 * walk + VILLAGER_AT_MARKET);
        let alpha = (dist / 0.8).clamp(0.0, 1.0);
        if alpha < 0.02 { return None; }
        let mut left = dist;
        for (k, l) in self.lens.iter().enumerate() {
            if left <= *l || k == self.lens.len() - 1 {
                let f = (left / l.max(1e-3)).clamp(0.0, 1.0);
                let (a, b) = (self.route[k], self.route[k + 1]);
                let (x, y) = (a.0 + (b.0 - a.0) * f, a.1 + (b.1 - a.1) * f);
                let (dx, dy) = if back { (a.0 - b.0, a.1 - b.1) } else { (b.0 - a.0, b.1 - a.1) };
                let view = if !moving { BACK } else { heading(dx, dy) };
                return Some((x, y, view, dx < 0.0, moving.then_some(dist / STEP), alpha));
            }
            left -= l;
        }
        None
    }

    /// The cottage door (tiles) while the villager is stepping through it.
    pub(crate) fn at_door(&self) -> Option<(f32, f32)> {
        self.at().filter(|v| v.5 < 1.0).map(|_| self.route[0])
    }
}
