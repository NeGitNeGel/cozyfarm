//! Walking routes: Wren goes round water, walls and buildings instead of straight through them, prefers paths and
//! the road (so the river is crossed on the bridge), and steps round trees and rocks when that is not far.
//! The broken Two-Penny Bridge is plain river until the story mends it, so nobody crosses there.

use super::*;
use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// Tiles nobody walks on or through: water, walls and building sites. A route may still end on a building site
/// (the job is done there), never on water or a wall.
pub fn hard(t: Tile) -> bool {
    matches!(t, Tile::Pond | Tile::Wall | Tile::House | Tile::Chest | Tile::Greenhouse | Tile::Coop | Tile::Well | Tile::Windmill
        | Tile::Market | Tile::Beehive | Tile::Barn)
}

/// Cost of stepping onto a tile (straight; a diagonal step costs 1.4 times as much): paths are quick, trees,
/// rocks and fences are a scramble worth a detour.
fn cost(t: Tile) -> u32 {
    match t {
        Tile::Path => 7,
        Tile::Tree | Tile::Rock | Tile::Fence | Tile::Lantern | Tile::Scarecrow | Tile::Sapling | Tile::Apple { .. } => 40,
        _ => 10,
    }
}

/// The same for the valley's other people: they keep out of the crops and beds and go round trees and rocks.
fn folk_cost(t: Tile) -> u32 {
    match t {
        Tile::Soil | Tile::Crop { .. } | Tile::Garden => 400,
        Tile::Tree | Tile::Rock | Tile::Fence | Tile::Lantern | Tile::Scarecrow | Tile::Sapling | Tile::Apple { .. } => 200,
        _ => cost(t),
    }
}

/// The 8 steps, with their cost factor in tenths.
const STEPS: [(i32, i32, u32); 8] = [(1, 0, 10), (-1, 0, 10), (0, 1, 10), (0, -1, 10), (1, 1, 14), (1, -1, 14), (-1, 1, 14), (-1, -1, 14)];

impl World {
    /// Whether someone could stand at (x, y) in tiles: on the map and not on water, a wall or a building.
    pub fn walkable(&self, x: f32, y: f32) -> bool {
        x >= 0.0 && y >= 0.0 && (x as usize) < MAP_W && (y as usize) < MAP_H && !hard(self.tile(x as usize, y as usize))
    }

    /// The cheapest route of tiles from `from` to `to` (both included). `to` may be a building site; water and
    /// walls are never crossed and corners are never cut past them. When `to` cannot be reached the route ends
    /// at the reachable tile nearest to it and the second value is false.
    #[cfg(test)]
    pub fn find_route(&self, from: (usize, usize), to: (usize, usize)) -> (Vec<(usize, usize)>, bool) { self.route_by(from, to, cost) }

    /// `find_route` with the walker's own idea of what a tile costs.
    fn route_by(&self, from: (usize, usize), to: (usize, usize), cost: fn(Tile) -> u32) -> (Vec<(usize, usize)>, bool) {
        let idx = |(x, y): (usize, usize)| y * MAP_W + x;
        let h = |(x, y): (usize, usize)| {
            let (dx, dy) = (x.abs_diff(to.0) as u32, y.abs_diff(to.1) as u32);
            // octile distance at the cheapest step (a path tile)
            (dx.max(dy) * 10 + dx.min(dy) * 4) * 7 / 10
        };
        let n = MAP_W * MAP_H;
        let mut best = vec![u32::MAX; n];
        let mut came = vec![u32::MAX; n];
        let mut open = BinaryHeap::new();
        best[idx(from)] = 0;
        open.push(Reverse((h(from), 0u32, idx(from) as u32)));
        let (mut near, mut near_h) = (from, h(from));
        while let Some(Reverse((_, g, i))) = open.pop() {
            let i = i as usize;
            if g > best[i] { continue; }
            let p = (i % MAP_W, i / MAP_W);
            if p == to { near = p; break; }
            if h(p) < near_h { near = p; near_h = h(p); }
            for (dx, dy, f) in STEPS {
                let (nx, ny) = (p.0 as i32 + dx, p.1 as i32 + dy);
                if nx < 0 || ny < 0 || nx >= MAP_W as i32 || ny >= MAP_H as i32 { continue; }
                let q = (nx as usize, ny as usize);
                let t = self.tile(q.0, q.1);
                if hard(t) && q != to { continue; }
                // no squeezing diagonally between two blocked tiles or round a blocked corner
                if dx != 0 && dy != 0 && (hard(self.tile(q.0, p.1)) || hard(self.tile(p.0, q.1))) { continue; }
                let ng = g + cost(t) * f / 10;
                let j = idx(q);
                if ng < best[j] { best[j] = ng; came[j] = i as u32; open.push(Reverse((ng + h(q), ng, j as u32))); }
            }
        }
        let mut route = vec![near];
        let mut i = idx(near);
        while came[i] != u32::MAX { i = came[i] as usize; route.push((i % MAP_W, i / MAP_W)); }
        route.reverse();
        (route, near == to)
    }

    /// Whether a straight walk from a to b (tile coordinates, floats) keeps clear of anything blocked or rough:
    /// a little wide, so the walker never clips a pond's corner.
    fn clear_line(&self, a: (f32, f32), b: (f32, f32), end: (usize, usize), cost: fn(Tile) -> u32) -> bool {
        let d = (b.0 - a.0).hypot(b.1 - a.1);
        let steps = (d / 0.2).ceil().max(1.0) as usize;
        for k in 0..=steps {
            let f = k as f32 / steps as f32;
            let (x, y) = (a.0 + (b.0 - a.0) * f, a.1 + (b.1 - a.1) * f);
            for (ox, oy) in [(-0.3, -0.3), (0.3, -0.3), (-0.3, 0.3), (0.3, 0.3)] {
                let (px, py) = (x + ox, y + oy);
                if px < 0.0 || py < 0.0 { return false; }
                let p = (px as usize, py as usize);
                if p.0 >= MAP_W || p.1 >= MAP_H { return false; }
                if p == end { continue; }
                let t = self.tile(p.0, p.1);
                if hard(t) || cost(t) > 10 { return false; }
            }
        }
        true
    }

    /// The waypoints (tile centres) for walking from where Wren stands to `to`, straightened where the ground
    /// allows; the last one is `to` itself (or, when it cannot be reached, the nearest reachable tile).
    pub(crate) fn plan_walk(&self, to: (usize, usize)) -> (Vec<(f32, f32)>, bool) { self.straightened((self.agent.x, self.agent.y), to, cost) }

    /// The way one of the valley's people walks from one spot to another: round crops, trees, water and walls, along the
    /// road where there is one. None when there is no way by land.
    pub fn folk_route(&self, from: (f32, f32), to: (f32, f32)) -> Option<Vec<(f32, f32)>> {
        let (mut way, reached) = self.straightened(from, (to.0.max(0.0) as usize, to.1.max(0.0) as usize), folk_cost);
        way.pop();
        way.push(to);
        reached.then_some(way)
    }

    fn straightened(&self, start: (f32, f32), to: (usize, usize), cost: fn(Tile) -> u32) -> (Vec<(f32, f32)>, bool) {
        let from = ((start.0.max(0.0) as usize).min(MAP_W - 1), (start.1.max(0.0) as usize).min(MAP_H - 1));
        let (tiles, reached) = self.route_by(from, to, cost);
        let c = |p: (usize, usize)| (p.0 as f32 + 0.5, p.1 as f32 + 0.5);
        let mut out = Vec::new();
        let mut here = start;
        let mut i = 0;
        while i + 1 < tiles.len() {
            // walk on to the furthest tile still in a clear straight line from here
            let mut j = i + 1;
            while j + 1 < tiles.len() && self.clear_line(here, c(tiles[j + 1]), to, cost) { j += 1; }
            out.push(c(tiles[j]));
            here = c(tiles[j]);
            i = j;
        }
        (out, reached)
    }

    /// The nearest tile to `p` that someone can stand on (p itself when it is fine), for jobs aimed at water or a
    /// wall: the walker stops on the bank instead.
    pub(crate) fn stand_near(&self, p: (usize, usize)) -> (usize, usize) {
        if !matches!(self.tile(p.0, p.1), Tile::Pond | Tile::Wall) { return p; }
        let a = (self.agent.x, self.agent.y);
        let mut best: Option<((usize, usize), f32)> = None;
        for r in 1..=4i32 {
            for dy in -r..=r { for dx in -r..=r {
                if dx.abs().max(dy.abs()) != r { continue; }
                let (x, y) = (p.0 as i32 + dx, p.1 as i32 + dy);
                if x < 0 || y < 0 || x >= MAP_W as i32 || y >= MAP_H as i32 { continue; }
                let q = (x as usize, y as usize);
                if hard(self.tile(q.0, q.1)) { continue; }
                let score = ((dx * dx + dy * dy) as f32).sqrt() * 4.0 + (q.0 as f32 + 0.5 - a.0).hypot(q.1 as f32 + 0.5 - a.1) * 0.01;
                if best.is_none_or(|b| score < b.1) { best = Some((q, score)); }
            } }
            if let Some((q, _)) = best { return q; }
        }
        p
    }

    /// A spot about (dx, dy) tiles from Wren that is not on water or a wall (a companion beside them): the offset,
    /// its mirror images, or Wren's own spot.
    pub fn beside_wren(&self, dx: f32, dy: f32) -> (f32, f32) {
        let (x, y) = (self.agent.x, self.agent.y);
        for (ox, oy) in [(dx, dy), (-dx, dy), (dx, -dy), (-dx, -dy), (dy, dx), (-dy, -dx)] {
            if self.walkable(x + ox, y + oy) { return (x + ox, y + oy); }
        }
        (x, y)
    }
}
