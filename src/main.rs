//! Cozy farm: a self-driven farmer lives on its own; the player only watches.
//! All art lives in src/sprites.rs as text, no asset files.
//! Controls: 1-4 set game speed (1x, 4x, 16x, 64x), P pauses; the HUD buttons do the same by click or tap.

mod art;
mod font;
mod hud;
mod platform;
mod sim;
mod sprites;
mod sprites_bld;
mod sprites_gen;
mod sprites_life;
use font::{draw_text, measure_text};
use hud::*;
use macroquad::prelude::*;
use sim::*;
use sprites::*;
use sprites_gen::{DETAILS, GROUND_KINDS, GROUND_VARIANTS, ROCK_VARIANTS, TREE_KINDS, TREE_VARIANTS};

const SIM_STEP: f32 = 0.05; // fixed simulation step in seconds
const LOG_DIR: &str = "logs";
const KEEP_SHOTS: u32 = 14; // keep the last two weeks of daily screenshots

// atlas indices
#[allow(dead_code)] // the first hand-drawn ground and tree art: still in the sheet so indices stay put
const S_GRASS: usize = 0;
#[allow(dead_code)]
const S_FLOWER: usize = 1;
#[allow(dead_code)]
const S_SOIL: usize = 2;
const S_SPROUT: usize = 3;
const S_LEAFY: usize = 4;
const S_CARROT: usize = 5;
#[allow(dead_code)] // the hand-drawn picture, replaced by sprites_bld
const S_HOUSE: usize = 6;
#[allow(dead_code)] // the first hand-drawn ground and tree art: still in the sheet so indices stay put
const S_TREE: usize = 7;
#[allow(dead_code)]
const S_ROCK: usize = 8;
const S_CHEST: usize = 9;
#[allow(dead_code)] // the hand-drawn picture, replaced by sprites_bld
const S_GREENHOUSE: usize = 10;
const S_POTATO: usize = 11;
#[allow(dead_code)] // the hand-drawn picture, replaced by sprites_bld
const S_COOP: usize = 12;
const S_CHICKEN: usize = 13;
const S_FENCE: usize = 14;
const S_FARMER: usize = 15; // 15, 16, 17 = idle, walk A, walk B
#[allow(dead_code)] // the hand-drawn picture, replaced by sprites_bld
const S_WELL: usize = 18;
#[allow(dead_code)] // the hand-drawn picture, replaced by sprites_bld
const S_WINDMILL: usize = 19;
#[allow(dead_code)] // the hand-drawn picture, replaced by sprites_bld
const S_LANTERN: usize = 20;
#[allow(dead_code)] // the hand-drawn picture, replaced by sprites_bld
const S_WINDMILL_B: usize = 21;
#[allow(dead_code)] // the first hand-drawn ground and tree art: still in the sheet so indices stay put
const S_WATER: usize = 22; // 22, 23 = two ripple frames
#[allow(dead_code)] // the hand-drawn picture, replaced by sprites_bld
const S_MARKET: usize = 24;
#[allow(dead_code)] // the hand-drawn picture, replaced by sprites_bld
const S_HOUSE_UP: usize = 25; // 25..=27 upgrade overlays
const S_BEEHIVE: usize = 28;
const S_GARDEN: usize = 29;
const S_SCARECROW: usize = 30;
#[allow(dead_code)] // the first hand-drawn ground and tree art: still in the sheet so indices stay put
const S_PATH: usize = 34;
const S_DOG: usize = 35;
/// Garden decor bought after the weathervane, in DECOR order: bench, birdhouse, fountain, statue.
const S_DECOR: usize = 36;
#[allow(dead_code)] // the hand-drawn picture, replaced by sprites_bld
const S_BARN: usize = 40;
const S_COW: usize = 41;
// generated sprites (sprites_gen.rs), after the cow
const S_GROUND: usize = S_COW + 1;
const S_TREES: usize = S_GROUND + GROUND_KINDS * GROUND_VARIANTS;
const S_ROCKS: usize = S_TREES + TREE_KINDS * TREE_VARIANTS;
const S_DETAIL: usize = S_ROCKS + ROCK_VARIANTS;
const S_FLOWERS: usize = S_DETAIL + DETAILS; // two flower tiles
/// Buildings at full size (sprites_bld.rs), the last sprites.
const S_BLD: usize = S_FLOWERS + 2;
/// Phase C pictures (sprites_life.rs): farmer from behind, tools, crop stages, animals, villagers, village, icons.
const S_LIFE: usize = S_BLD + sprites_bld::COUNT;
/// Wind sway frames (`sprites_gen::sway`), `SWAYS.len()` per picture: trees by kind and variant, then the apple
/// tree and the ripe apple tree (the scarecrow stands still).
const S_SWAY: usize = S_LIFE + sprites_life::COUNT;
const SWAY_APPLE: usize = TREE_KINDS * TREE_VARIANTS;

/// The picture to draw for `still` leaning `lean` px in the wind (0 = the still picture), sway slot `slot`.
fn swayed(still: usize, slot: usize, lean: i32) -> usize {
    match sprites_gen::SWAYS.iter().position(|o| *o == lean) { Some(k) => S_SWAY + slot * sprites_gen::SWAYS.len() + k, None => still }
}

/// Things drawn in the standing-up pass, sorted by where they touch the ground.
enum Obj { Tile(usize, usize), Decor(usize), Cow, Chicken(usize), Farmer, Dog, Snowman, Critter(usize), Village(usize), Villager(usize), Building(Building), Reveller(usize), Stall(usize) }

/// Wild animals (render-only, nothing in the sim): rabbits in the meadows, deer at the forest edge, ducks on the
/// water, a fox at night. They wander, rest (deer graze) and run from the farmer and the dog.
#[derive(Clone, Copy, PartialEq)]
enum Kind { Rabbit, Deer, Duck, Fox }

struct Critter { kind: Kind, x: f32, y: f32, tx: f32, ty: f32, rest: f32, flip: bool, running: bool }

/// Whether a wild animal of this kind may stand on tile (x, y).
fn critter_fits(world: &World, kind: Kind, x: f32, y: f32) -> bool {
    if x < 1.0 || y < 1.0 || x >= (MAP_W - 1) as f32 || y >= (MAP_H - 1) as f32 { return false; }
    let (tx, ty) = (x as usize, y as usize);
    let t = world.tile(tx, ty);
    let forest = sim::terrain::ground(tx, ty, world.seed) == sim::terrain::Ground::Forest;
    match kind {
        Kind::Duck => t == Tile::Pond,
        Kind::Deer => matches!(t, Tile::Grass | Tile::Flower) && forest,
        Kind::Rabbit => matches!(t, Tile::Grass | Tile::Flower) && !forest && !reserved(tx, ty),
        Kind::Fox => matches!(t, Tile::Grass | Tile::Flower | Tile::Path),
    }
}

/// Keeps a few wild animals around the view: drops the ones far off, brings new ones in just outside the view,
/// and moves each one (wander, rest, flee).
fn update_critters(cs: &mut Vec<Critter>, world: &World, view: (f32, f32, f32, f32), threats: [(f32, f32); 2], dt: f32, night: bool, icy: bool) {
    use macroquad::rand::gen_range;
    let (vx0, vy0, vx1, vy1) = view;
    let near = |x: f32, y: f32, m: f32| x > vx0 - m && x < vx1 + m && y > vy0 - m && y < vy1 + m;
    let winter = world.season() == Season::Winter;
    cs.retain(|c| near(c.x, c.y, 14.0) && match c.kind {
        Kind::Duck => !icy,
        // the fox and, after dark, the rabbits and deer slip away once out of sight (they walk off, see below)
        Kind::Fox => night || near(c.x, c.y, 0.0),
        _ => !night || near(c.x, c.y, 0.0),
    });
    let want = |k: Kind| match k {
        Kind::Rabbit => if night { 0 } else if winter { 2 } else { 4 },
        Kind::Deer => if night { 0 } else { 3 },
        Kind::Duck => if icy { 0 } else { 4 },
        Kind::Fox => if night { 1 } else { 0 },
    };
    for kind in [Kind::Rabbit, Kind::Deer, Kind::Duck, Kind::Fox] {
        if cs.iter().filter(|c| c.kind == kind).count() >= want(kind) { continue; }
        for _ in 0..4 {
            let (x, y) = (gen_range(vx0 - 8.0, vx1 + 8.0).floor() + 0.5, gen_range(vy0 - 8.0, vy1 + 8.0).floor() + 0.5);
            // ducks may already be out on the water; the others walk in from outside the view
            if (kind != Kind::Duck && near(x, y, 0.5)) || !critter_fits(world, kind, x, y) { continue; }
            cs.push(Critter { kind, x, y, tx: x, ty: y, rest: gen_range(0.0, 3.0), flip: gen_range(0, 2) == 0, running: false });
            break;
        }
    }
    for c in cs.iter_mut() {
        let (fear, walk, run) = match c.kind { Kind::Rabbit => (3.0, 1.4, 4.5), Kind::Deer => (5.0, 0.9, 4.8), Kind::Duck => (2.5, 0.5, 1.6), Kind::Fox => (4.0, 1.6, 4.0) };
        let threat = threats.iter().copied().min_by(|a, b| (a.0 - c.x).hypot(a.1 - c.y).total_cmp(&(b.0 - c.x).hypot(b.1 - c.y))).unwrap();
        let d = (threat.0 - c.x).hypot(threat.1 - c.y);
        if d < fear && !c.running {
            // run away from the threat, to a spot the animal can stand on
            for _ in 0..6 {
                let a = (c.y - threat.1).atan2(c.x - threat.0) + gen_range(-0.7, 0.7);
                let r = gen_range(4.0, 7.0);
                let (x, y) = (c.x + a.cos() * r, c.y + a.sin() * r);
                if critter_fits(world, c.kind, x, y) { c.tx = x; c.ty = y; c.running = true; c.rest = 0.0; break; }
            }
        }
        let (dx, dy) = (c.tx - c.x, c.ty - c.y);
        let dist = dx.hypot(dy);
        if dist < 0.05 {
            c.running = false;
            if c.rest > 0.0 { c.rest -= dt; continue; }
            c.rest = gen_range(2.0, 7.0);
            // out of hours (rabbits and deer at night, the fox by day) they head off out of view, not vanish in it
            let leaving = match c.kind { Kind::Fox => !night, Kind::Rabbit | Kind::Deer => night, Kind::Duck => false };
            let (ox, oy) = if leaving {
                let (cx, cy) = ((vx0 + vx1) / 2.0, (vy0 + vy1) / 2.0);
                let d = (c.x - cx).hypot(c.y - cy).max(0.1);
                c.rest = 0.3;
                ((c.x - cx) / d * 4.0, (c.y - cy) / d * 3.0)
            } else { (0.0, 0.0) };
            for _ in 0..6 {
                let (x, y) = (c.x + ox + gen_range(-4.0, 4.0), c.y + oy + gen_range(-3.0, 3.0));
                if critter_fits(world, c.kind, x, y) { c.tx = x; c.ty = y; break; }
            }
            continue;
        }
        let step = ((if c.running { run } else { walk }) * dt).min(dist);
        let (nx, ny) = (c.x + dx / dist * step, c.y + dy / dist * step);
        if critter_fits(world, c.kind, nx, ny) { c.x = nx; c.y = ny; } else { c.tx = c.x; c.ty = c.y; }
        if dx.abs() > 0.01 { c.flip = dx < 0.0; }
    }
}

/// The wind now, 0..1 (it always blows from the west): a breeze with slow gusts, stronger in rain and storms.
/// Trees, the scarecrow, smoke, sails, rain and falling leaves all follow it. Real time, so it stays smooth.
fn wind_now(world: &World, t: f64) -> f32 {
    let t = t as f32;
    let base = if world.storm_now() { 0.95 } else if world.raining_now() { 0.55 } else if world.weather == Weather::Snow { 0.4 } else { 0.3 };
    let gust = 0.55 + 0.45 * ((t * 0.31).sin() * (t * 0.117 + 1.7).sin()).abs().sqrt();
    (base * gust).min(1.0)
}

/// Places the camera visits on its tour (tiles): the farm, the pond, the north forest, the rocky hill, the bridge, the village.
fn tour_points(seed: u32) -> [(f32, f32); 6] {
    let (hx, hy) = (HOUSE.0 as f32, HOUSE.1 as f32);
    let bx = sim::terrain::river_x(sim::terrain::road_y((hx + 36.0) as usize, seed), seed);
    let vx = HOUSE.0 + 62;
    [(hx, hy), (hx - 12.0, hy + 6.0), (hx - 6.0, hy - 22.0), (hx + 30.0, hy - 22.0), (bx, sim::terrain::road_y(bx as usize, seed) as f32), (vx as f32, sim::terrain::road_y(vx, seed) as f32)]
}

/// Where the touring camera looks at time t: it glides from place to place, lingering a little at each.
fn tour_at(points: &[(f32, f32)], t: f64) -> (f32, f32) {
    let leg = 14.0;
    let k = (t / leg) as usize;
    let f = ((t / leg).fract() as f32 * 1.3).min(1.0);
    let f = f * f * (3.0 - 2.0 * f);
    let (a, b) = (points[k % points.len()], points[(k + 1) % points.len()]);
    (a.0 + (b.0 - a.0) * f, a.1 + (b.1 - a.1) * f)
}

/// The full-size picture of a building (`sprites_bld`), for the ones drawn that way.
fn bld_pic(b: Building) -> Option<usize> {
    use sprites_bld as p;
    match b {
        Building::Barn => Some(p::BARN), Building::Greenhouse => Some(p::GREENHOUSE), Building::Coop => Some(p::COOP),
        Building::Windmill => Some(p::WINDMILL), Building::Market => Some(p::MARKET), Building::Well => Some(p::WELL),
        Building::Lantern => Some(p::LANTERN), _ => None,
    }
}

/// The arrow tab that opens and hides the top panel: centred just under the panel's visible edge, big enough
/// for a thumb.
fn hud_tab(hud_h: f32) -> Rect {
    let (w, h) = (56.0, 26.0);
    Rect::new((screen_width() - w) / 2.0, hud_h, w, h)
}

/// Draws the tab: a down arrow when the panel is hidden (tap to open), an up arrow when it is shown (tap to hide).
fn draw_hud_tab(r: Rect, open: bool) {
    draw_rectangle(r.x, r.y, r.w, r.h, Color::from_rgba(40, 30, 35, 220));
    draw_rectangle_lines(r.x, r.y, r.w, r.h, 1.0, Color::from_rgba(150, 120, 110, 255));
    let (cx, cy) = (r.x + r.w / 2.0, r.y + r.h / 2.0);
    let c = Color::from_rgba(240, 220, 170, 255);
    if open { draw_triangle(vec2(cx - 9.0, cy + 4.0), vec2(cx + 9.0, cy + 4.0), vec2(cx, cy - 5.0), c); }
    else { draw_triangle(vec2(cx - 9.0, cy - 4.0), vec2(cx + 9.0, cy - 4.0), vec2(cx, cy + 5.0), c); }
}

/// The tool the farmer holds for a job (an index into `sprites_life::tool`).
fn tool_for(act: Act) -> Option<usize> {
    use sprites_life as l;
    match act {
        Act::Till => Some(l::HOE), Act::Chop => Some(l::AXE), Act::Mine => Some(l::PICK), Act::Fish => Some(l::ROD),
        Act::Plant => Some(l::SEEDS), Act::Harvest | Act::Orchard => Some(l::BASKET), Act::Build | Act::Upgrade => Some(l::HAMMER),
        Act::Garden => Some(l::CAN), _ => None,
    }
}

/// How long a caught fish hangs from the rod before it goes in the basket, real seconds.
const CATCH_SHOW: f64 = 0.9;

/// The fishing animation, render-only: each fishing job is a cast, a wait with the bobber out, and a reel-in over
/// its last moments; a catch swings a fish up on the line. Timed in real seconds, so it reads at any speed.
#[derive(Default)]
struct Fishing {
    active: bool,
    left: f32,     // sim seconds of work left last frame (a jump up means a new cast)
    total: f32,    // real seconds the job lasts at the pace it began
    cast_at: f64,  // real time the cast starts (held back while a catch is still shown)
    catches: u32,  // fish + golden fish, to notice a catch
    caught_at: f64,
}

/// Where the bobber is.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Bobber { Tip, Flying(f32), Water { pull: f32 } }

/// What to draw this frame: the body pose (None = the plain standing picture), the rod's swing, the bobber.
#[derive(Clone, Copy, PartialEq, Debug)]
struct FishView { pose: Option<usize>, swing: f32, bobber: Bobber }

fn ease(t: f32) -> f32 { let t = t.clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) }

impl Fishing {
    /// `left`: sim seconds of fishing left while the farmer stands at the pier, else None; `pace`: sim s per real s.
    fn update(&mut self, left: Option<f32>, catches: u32, pace: f32, now: f64) {
        if catches > self.catches && (self.active || left.is_some()) { self.caught_at = now; }
        self.catches = catches;
        match left {
            Some(l) => {
                if !self.active || l > self.left + 0.01 {
                    self.active = true;
                    self.total = l / pace.max(1e-3);
                    self.cast_at = now.max(self.caught_at + CATCH_SHOW);
                }
                self.left = l;
            }
            None => self.active = false,
        }
    }
    /// Age of the fish on the line, while one is shown.
    fn catch_age(&self, now: f64) -> Option<f32> {
        let age = now - self.caught_at;
        (self.caught_at > 0.0 && (0.0..CATCH_SHOW).contains(&age)).then_some(age as f32)
    }
    fn view(&self, now: f64, pace: f32) -> FishView {
        use sprites_life::{CAST_BACK, CAST_OUT, REEL};
        let rest = FishView { pose: None, swing: 0.3 + (now as f32 * 1.3).sin() * 0.04, bobber: Bobber::Water { pull: 0.0 } };
        if !self.active { return rest; }
        let cast_d = (self.total * 0.25).min(1.1);
        let reel_d = (self.total * 0.3).min(1.6);
        let rem = (self.left / pace.max(1e-3)).max(0.0);
        let u = ((now - self.cast_at) as f32 / cast_d.max(1e-3)).max(-1.0);
        if u < 0.0 {
            // a fish is still being shown: hold the rod up
            return FishView { pose: None, swing: 0.05, bobber: Bobber::Tip };
        }
        if rem < reel_d && u >= 1.0 {
            let v = 1.0 - rem / reel_d.max(1e-3);
            let t = now as f32;
            return FishView { pose: Some(REEL + (t * 10.0) as usize % 2), swing: 0.12 + (t * 23.0).sin() * 0.06, bobber: Bobber::Water { pull: ease(v) } };
        }
        if u < 0.45 {
            FishView { pose: Some(CAST_BACK), swing: 0.3 + (-1.25 - 0.3) * ease(u / 0.45), bobber: Bobber::Tip }
        } else if u < 0.6 {
            FishView { pose: Some(CAST_OUT), swing: -1.25 + 2.05 * ease((u - 0.45) / 0.15), bobber: Bobber::Tip }
        } else if u < 1.0 {
            let w = (u - 0.6) / 0.4;
            FishView { pose: Some(CAST_OUT), swing: 0.8 - 0.5 * ease(w), bobber: Bobber::Flying(w) }
        } else { rest }
    }
}

/// Speed of a walking villager (tiles per real second) and how long they stay at the market stall.
const VILLAGER_SPEED: f32 = 1.1;
const VILLAGER_AT_MARKET: f32 = 12.0;

/// A villager (render-only): walks from their own cottage door along the road to the farm's market stall and back,
/// resting at both ends. At dusk, or when a storm comes, they turn for home and go in through their door.
struct Villager { route: Vec<(f32, f32)>, lens: Vec<f32>, total: f32, at_home: f32, s: f32 }

impl Villager {
    /// Villager `i` lives in cottage `i` (of the village's cottages); their walk to the market, as waypoints in tiles.
    fn new(seed: u32, i: usize) -> Villager {
        let homes: Vec<(usize, usize, u8)> = sim::terrain::village_spots(seed).into_iter().filter(|v| v.2 < 2).collect();
        let (hx, hy, _) = homes[i % homes.len()];
        let ry = sim::terrain::road_y(hx + 1, seed) as f32;
        // out of the door (bottom middle of the cottage), round the side if the cottage stands below the road
        let mut route = vec![(hx as f32 + 1.5, hy as f32 + 1.2)];
        if hy as f32 > ry { route.push((hx as f32 - 0.5, hy as f32 + 1.2)); route.push((hx as f32 - 0.5, ry + 0.6)); }
        else { route.push((hx as f32 + 1.5, ry + 0.6)); }
        let end = sim::HOME.0 + sim::HOME.2;
        route.extend((end..hx).rev().map(|x| (x as f32 + 0.5, sim::terrain::road_y(x, seed) as f32 + 0.6)));
        route.push((HOUSE.0 as f32 + 3.5, DOCK.1 as f32 + 0.6));
        route.push((HOUSE.0 as f32 + 3.5, HOUSE.1 as f32 + 4.6));
        let lens: Vec<f32> = route.windows(2).map(|w| (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1)).collect();
        let total = lens.iter().sum();
        let mut v = Villager { route, lens, total, at_home: 40.0 + i as f32 * 25.0, s: 0.0 };
        v.s = (i as f32 * 61.0) % v.cycle();
        v
    }
    fn walk(&self) -> f32 { self.total / VILLAGER_SPEED }
    fn cycle(&self) -> f32 { 2.0 * self.walk() + VILLAGER_AT_MARKET + self.at_home }

    /// Moves the villager's day on by `dt` real seconds; `home_time` (dusk, night, a storm) sends them home and keeps them in.
    fn advance(&mut self, dt: f32, home_time: bool) {
        let (walk, back) = (self.walk(), self.walk() + VILLAGER_AT_MARKET);
        if !home_time { self.s = (self.s + dt) % self.cycle(); return; }
        // on the way out: turn round where they stand; at the stall: set off home now
        if self.s < walk { self.s = back + walk - self.s; } else if self.s < back { self.s = back; }
        // indoors they stay put until it is time to go out again
        if self.s < back + walk { self.s += dt; }
    }

    /// Where the villager is (tiles), whether they face away (walking up) or left, their walking frame and how
    /// visible they are (they fade going in and out through their door); None while indoors.
    fn at(&self, t: f64) -> Option<(f32, f32, bool, bool, usize, f32)> {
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
                let frame = if moving { 1 + (t * 6.0) as usize % 2 } else { 0 };
                return Some((x, y, dy < 0.0 && dy.abs() > dx.abs(), dx < 0.0, frame, alpha));
            }
            left -= l;
        }
        None
    }

    /// The cottage door (tiles) while the villager is stepping through it.
    fn at_door(&self) -> Option<(f32, f32)> {
        self.at(0.0).filter(|v| v.5 < 1.0).map(|_| self.route[0])
    }
}

const S_SAPLING: usize = 31;
const S_APPLE: usize = 32;
const S_APPLE_RIPE: usize = 33;

fn window_conf() -> Conf {
    Conf {
        window_title: "Cozy Farm".into(),
        window_width: 1152,
        window_height: 842,
        fullscreen: true,
        window_resizable: false,
        ..Default::default()
    }
}

/// Darkness overlay alpha for the current time of day.
/// Daylight hours (heat veils are drawn only then).
fn p_day_ok(phase: f64) -> bool { (0.25..0.8).contains(&phase) }

/// Colour and strength of the veil laid over the world through the day (phase 0 midnight .. 0.5 noon):
/// deep blue at night, violet then amber at dawn and dusk, warm in the early and late hours, clear at midday.
fn day_curve(phase: f64) -> [f32; 4] {
    const K: [(f32, [f32; 4]); 11] = [
        (0.00, [0.03, 0.05, 0.16, 0.62]), (0.17, [0.05, 0.07, 0.20, 0.58]), (0.215, [0.30, 0.20, 0.42, 0.40]),
        (0.25, [0.95, 0.52, 0.30, 0.22]), (0.32, [1.00, 0.82, 0.55, 0.07]), (0.42, [1.0, 1.0, 1.0, 0.0]),
        (0.64, [1.0, 1.0, 1.0, 0.0]), (0.74, [1.00, 0.62, 0.28, 0.16]), (0.79, [0.62, 0.26, 0.36, 0.34]),
        (0.85, [0.07, 0.07, 0.22, 0.56]), (1.00, [0.03, 0.05, 0.16, 0.62]),
    ];
    let p = phase.rem_euclid(1.0) as f32;
    let i = K.iter().rposition(|k| k.0 <= p).unwrap_or(0).min(K.len() - 2);
    let (a, b) = (K[i], K[i + 1]);
    let t = ((p - a.0) / (b.0 - a.0)).clamp(0.0, 1.0);
    let t = t * t * (3.0 - 2.0 * t);
    std::array::from_fn(|j| a.1[j] + (b.1[j] - a.1[j]) * t)
}

/// A light on the map: centre and radius in tiles, strength 0..1.
#[derive(Clone, Copy)]
struct Light { x: f32, y: f32, r: f32, k: f32 }

/// How much a set of lights brightens the world point (x, y) in tiles, 0..1.
fn light_at(lights: &[Light], x: f32, y: f32) -> f32 {
    let mut l = 0.0;
    for s in lights {
        let d2 = (x - s.x).powi(2) + (y - s.y).powi(2);
        if d2 < s.r * s.r { let f = 1.0 - d2.sqrt() / s.r; l += s.k * f * f; }
    }
    l.min(1.0)
}

/// The light layer: the day-curve veil as a mesh over the view with a corner every half tile. Lights thin the
/// veil and warm it, and the colours blend smoothly between corners, so pools of lamplight have soft edges.
/// `cam` is the view's top-left in world pixels, `top` the screen y where the map starts.
fn draw_light_layer(veil: [f32; 4], lights: &[Light], cam: (f32, f32), ts: f32, top: f32, w: f32, h: f32) {
    use macroquad::models::{draw_mesh, Mesh, Vertex};
    if veil[3] < 0.01 { return; }
    let step = ts / 2.0;
    let (cols, rows) = ((w / step) as usize + 2, (h / step) as usize + 2);
    let (ox, oy) = (-(cam.0.rem_euclid(step)), -(cam.1.rem_euclid(step)));
    let corner = |i: usize, j: usize| -> Vertex {
        let (sx, sy) = (ox + i as f32 * step, oy + j as f32 * step);
        let l = light_at(lights, (cam.0 + sx) / ts, (cam.1 + sy) / ts);
        let warm = [1.0, 0.7, 0.35];
        let c = Color::new(veil[0] + (warm[0] - veil[0]) * l, veil[1] + (warm[1] - veil[1]) * l, veil[2] + (warm[2] - veil[2]) * l, veil[3] * (1.0 - 0.88 * l));
        Vertex::new(sx, top + sy, 0.0, 0.0, 0.0, c)
    };
    let mut upper: Vec<Vertex> = (0..=cols).map(|i| corner(i, 0)).collect();
    for j in 1..=rows {
        let lower: Vec<Vertex> = (0..=cols).map(|i| corner(i, j)).collect();
        let mut vertices = upper.clone();
        vertices.extend_from_slice(&lower);
        let n = (cols + 1) as u16;
        let mut indices = Vec::with_capacity(cols * 6);
        for i in 0..cols as u16 { indices.extend_from_slice(&[i, i + 1, n + i + 1, i, n + i + 1, n + i]); }
        draw_mesh(&Mesh { vertices, indices, texture: None });
        upper = lower;
    }
}

/// A lit window: (light centre x, y in tiles, pane top-left in tiles, pane size in tiles, strength).
type LitWindow = (f32, f32, (f32, f32), (f32, f32), f32);

/// Windows that glow after dark: (see `LitWindow`).
/// The house stays lit in the evening and goes dark once the farmer is asleep past midnight; the barn, coop and
/// mill show a dim lamp.
fn lit_windows(world: &World, sleeping: bool) -> Vec<LitWindow> {
    let p = world.phase();
    let mut v = Vec::new();
    if darkness(p) < 0.05 { return v; }
    let t = sprites::TILE as f32;
    let mut add = |pic: usize, left: f32, bottom: f32, k: f32| {
        let h = sprites_bld::all_heights()[pic] as f32;
        for &(x, y, w, hh) in sprites_bld::windows(pic) {
            let (wx, wy) = (left + x as f32 / t, bottom - (h - y as f32) / t);
            v.push((wx + w as f32 / t / 2.0, wy + hh as f32 / t, (wx, wy), (w as f32 / t, hh as f32 / t), k));
        }
    };
    let late = sleeping && (0.0..0.2).contains(&p);
    if !late { add((world.agent.house_lvl as usize).min(3), (HOUSE.0 - 1) as f32, (HOUSE.1 + 1) as f32, 1.0); }
    for (b, pic) in [(Building::Barn, sprites_bld::BARN), (Building::Coop, sprites_bld::COOP), (Building::Windmill, sprites_bld::WINDMILL)] {
        if world.has(b) { let (x, y) = b.site(); add(pic, x as f32, (y + 1) as f32, 0.5); }
    }
    v
}

/// How much snow lies on the ground, 0..1: it settles through the first day of winter and melts through the
/// first day of spring.
fn snow_cover(day: u32, phase: f64) -> f32 {
    let into = ((day.max(1) - 1) % sim::SEASON_DAYS) as f32 + phase as f32;
    match sim::season_of(day) {
        Season::Winter => (into / 0.9).min(1.0),
        Season::Spring => 1.0 - (into / 1.2).min(1.0),
        _ => 0.0,
    }
}

fn darkness(phase: f64) -> f32 {
    // brightest at noon (0.5), darkest at midnight (0.0)
    let light = (phase * std::f64::consts::TAU - std::f64::consts::PI).cos() as f32; // -1 midnight .. 1 noon
    ((0.3 - light) * 0.55).clamp(0.0, 0.6)
}


/// Opt-in anonymous feedback. The web page (web/index.html) owns the form address and the
/// consent flag; with no address configured nothing is ever sent. Native builds send nothing.
#[cfg(target_arch = "wasm32")]
mod feedback {
    extern "C" { fn cozy_fb_enabled() -> i32; fn cozy_fb_consent() -> i32; fn cozy_fb_set_consent(v: i32); fn cozy_fb_send(ptr: *const u8, len: usize); }
    /// A feedback form is configured on the page.
    pub fn available() -> bool { unsafe { cozy_fb_enabled() != 0 } }
    /// 0 = not asked yet, 1 = yes, 2 = no.
    pub fn consent() -> i32 { unsafe { cozy_fb_consent() } }
    pub fn set_consent(v: i32) { unsafe { cozy_fb_set_consent(v) } }
    pub fn send(text: &str) { unsafe { cozy_fb_send(text.as_ptr(), text.len()) } }
}
#[cfg(not(target_arch = "wasm32"))]
mod feedback {
    pub fn available() -> bool { false }
    pub fn consent() -> i32 { 2 }
    pub fn set_consent(_: i32) {}
    pub fn send(_: &str) {}
}

fn append(path: &str, line: &str) {
    use std::io::Write;
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(f, "{line}");
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let art = art::Art::new(&sheet());
    // Continue from the autosave if there is one, unless the URL / environment asks for a given world.
    let opts = platform::Options::read();
    let saved = if opts.new { None } else { platform::load_save().and_then(|b| World::load(&b)) };
    let first_visit = saved.is_none() && !opts.new;
    if opts.new && opts.seed.is_none() && opts.day.is_none() { platform::clear_save(); } // ?new=1 starts the farm over
    // A shared or jumped-ahead world (?seed=, ?day=) is a guest: it never overwrites the player's own save.
    let guest = opts.seed.is_some() || opts.day.is_some();
    let mut world = saved.unwrap_or_else(|| {
        let mut w = World::new(opts.seed.unwrap_or(macroquad::miniquad::date::now() as u32));
        if let Some(d) = opts.day { w.advance_to(d, opts.phase.unwrap_or(50) as f64 / 100.0); }
        if let Some(i) = opts.weather { w.weather = [Weather::Sunny, Weather::Rain, Weather::Storm, Weather::Snow][i as usize]; }
        w
    });
    let mut saved_day = world.day();
    let mut show_diary = false;
    let mut welcome = first_visit && !opts.quiet;
    let mut hud_open = true; // the top panel: the arrow tab (or the up/down keys) slides it away and back
    let mut hud_slide = 1.0f32; // 1 shown .. 0 hidden above the screen, eased towards hud_open
    let mut speed = opts.speed.filter(|s| *s > 0).map_or(1.0, |s| s as f32);
    let mut paused = opts.speed == Some(0);
    // Animation clock: real seconds times speed (the sim clock runs TIME_SCALE slower, see sim::TIME_SCALE).
    let mut vt = 0.0f64;
    let mut acc = 0.0f32;
    if platform::FILES { let _ = std::fs::create_dir_all(format!("{LOG_DIR}/shots")); }
    let stats_path = format!("{LOG_DIR}/days.csv");
    if platform::FILES && !std::path::Path::new(&stats_path).exists() {
        let _ = std::fs::write(&stats_path, format!("{}
", World::REPORT_HEADER));
    }
    let mut shot_day = 0u32;
    let mut fullscreen = cfg!(not(target_arch = "wasm32")); // the web page starts windowed
    let mut dog = (HOUSE.0 as f32, HOUSE.1 as f32 + 1.5); // render-only companion, not part of the sim
    let mut cam = (world.agent.x, world.agent.y); // where the camera looks, in tiles; glides after the farmer
    let mut zoom = 0i32; // whole-number steps away from the automatic pixel scale
    let mut dog_flip = false;
    let mut prints: Vec<(f32, f32, f64)> = Vec::new(); // (x, y, time) footprints in the snow, render-only
    let mut critters: Vec<Critter> = Vec::new();
    let village = sim::terrain::village_spots(world.seed);
    // how far the farmer has gone in through the door (0 outside .. 1 in bed) and the cow into the barn (render-only)
    let mut farmer_in = if matches!(world.agent.task, Some(Task { act: Act::Sleep, .. })) && !world.agent.moving { 1.0f32 } else { 0.0 };
    let mut cow_in = if world.season() == Season::Winter || darkness(world.phase()) >= 0.4 { 1.0f32 } else { 0.0 };
    let mut villagers_out: Vec<Villager> = (0..sprites_life::VILLAGER_LOOKS + 1).map(|i| Villager::new(world.seed, i)).collect();
    let mut last_pos = (world.agent.x, world.agent.y);
    // Smooth walking: the sim moves the farmer in steps (5 a second at 1x), so the picture slides between the
    // position before the last step and after it by how far the clock is towards the next one. Render-only.
    let mut prev_pos = (world.agent.x, world.agent.y);
    let mut walk_clock = 0.0f32; // real seconds spent walking, drives the leg frames
    let mut pier = 0.0f32; // how far the farmer has stepped out on the pier (0 grass .. 1.5 tiles)
    let mut fishing = Fishing::default();
    let mut facing_up = false; // the farmer walks away from the camera (drawn from behind)
    let mut tour = false; // C: the camera tours the land (at night it stays on the sleeping farm, where the life is)
    let tour_pts = tour_points(world.seed);
    let mut banner = (0u32, -1e9_f64); // (day shown, wall-clock start) of the day banner, render-only
    let mut last_rain = -1e9_f64; // sim time of the last rain, for the rainbow (render-only)

    loop {
        if is_key_pressed(KeyCode::F) || is_key_pressed(KeyCode::F11) {
            fullscreen = !fullscreen;
            set_fullscreen(fullscreen);
        }
        if is_key_pressed(KeyCode::Up) { hud_open = false; }
        if is_key_pressed(KeyCode::Down) { hud_open = true; }
        if is_key_pressed(KeyCode::Escape) { break; }
        // HUD scale: shrinks on narrow screens (phones, never below half size) and grows on big ones
        // (1080p and up) so the text stays readable; the map keeps at least 60% of the height.
        let max_ui = if screen_height() >= 900.0 { 1.3 } else { 1.0 };
        let ui = (screen_width() / HUD_W).clamp(0.5, max_ui);
        // whole screen pixels, so the map never starts half a pixel down (that drew lines between tile rows on phones)
        hud_slide += ((if hud_open { 1.0 } else { 0.0 }) - hud_slide) * (1.0 - (-get_frame_time() * 12.0).exp());
        if (hud_slide - if hud_open { 1.0 } else { 0.0 }).abs() < 0.002 { hud_slide = if hud_open { 1.0 } else { 0.0 }; }
        // the map starts under the panel's visible part, on a whole pixel
        let hud_h = (HUD_H * ui * hud_slide).round();
        let tab = hud_tab(hud_h);
        let asking = feedback::available() && feedback::consent() == 0;
        if asking {
            // the consent card below takes this tap
        } else if welcome && (is_mouse_button_pressed(MouseButton::Left) || get_last_key_pressed().is_some()) {
            welcome = false;
        } else if is_mouse_button_pressed(MouseButton::Left) && tab.contains(mouse_position().into()) {
            hud_open = !hud_open;
        } else if is_mouse_button_pressed(MouseButton::Left) && hud_open {
            let (mx, my) = mouse_position();
            match button_at(mx / ui, my / ui) {
                Some(i @ 0..=3) => { speed = [1., 4., 16., 64.][i]; paused = false; }
                Some(4) => paused = !paused,
                Some(5) => show_diary = !show_diary,
                Some(6) => { fullscreen = !fullscreen; set_fullscreen(fullscreen); }
                _ => {}
            }
        }
        // Zoom: + / - or the mouse wheel step the whole-number pixel scale (the HUD is not zoomed).
        if is_key_pressed(KeyCode::Equal) || is_key_pressed(KeyCode::KpAdd) || mouse_wheel().1 > 0.0 { zoom += 1; }
        if is_key_pressed(KeyCode::Minus) || is_key_pressed(KeyCode::KpSubtract) || mouse_wheel().1 < 0.0 { zoom -= 1; }
        // Largest whole-number pixel scale that still shows about 14 tiles of height, then the player's zoom.
        let auto = ((screen_height() - if hud_open { HUD_H * ui } else { 0.0 }) / (14.0 * TILE as f32)).floor().max(2.0) as i32;
        zoom = zoom.clamp(1 - auto, 8 - auto);
        let scale = (auto + zoom) as f32;
        let ts = TILE as f32 * scale;
        for (k, s) in [(KeyCode::Key1, 1.), (KeyCode::Key2, 4.), (KeyCode::Key3, 16.), (KeyCode::Key4, 64.)] {
            if is_key_pressed(k) { speed = s; paused = false; }
        }
        if is_key_pressed(KeyCode::P) { paused = !paused; }
        if is_key_pressed(KeyCode::C) { tour = !tour; }
        if is_key_pressed(KeyCode::D) { show_diary = !show_diary; }

        if !paused {
            vt += (get_frame_time().min(0.1) * speed) as f64;
            acc += get_frame_time().min(0.1) * speed * sim::TIME_SCALE;
            while acc >= SIM_STEP { prev_pos = (world.agent.x, world.agent.y); world.step(SIM_STEP); acc -= SIM_STEP; }
        }
        // where the farmer is drawn: between the last two sim positions (a faint or a load jumps straight there)
        let (rx, ry, walking) = {
            let (cx, cy) = (world.agent.x, world.agent.y);
            let (dx, dy) = (cx - prev_pos.0, cy - prev_pos.1);
            let k = (acc / SIM_STEP).clamp(0.0, 1.0);
            let d = dx.hypot(dy);
            if d > 3.0 { prev_pos = (cx, cy); (cx, cy, false) } else { (prev_pos.0 + dx * k, prev_pos.1 + dy * k, d > 1e-4) }
        };
        if walking && !paused { walk_clock += get_frame_time().min(0.1); }
        // Autosave once per in-game day, and on demand with S.
        if !guest && (world.day() != saved_day || is_key_pressed(KeyCode::S)) {
            saved_day = world.day();
            platform::store_save(&world.save());
        }

        clear_background(BLACK);

        // Follow camera: glides after the farmer, clamped to the map and snapped to whole screen pixels so art
        // stays crisp. A long jump (a loaded farm, a faint) cuts straight there.
        let (view_w, view_h) = (screen_width(), screen_height() - hud_h);
        let (vis_w, vis_h) = ((view_w / ts) as usize + 1, (view_h / ts) as usize + 1);
        {
            let touring = tour;
            let (gx, gy) = if touring { tour_at(&tour_pts, get_time()) } else { (rx, ry) };
            let k = 1.0 - (-get_frame_time() * if touring { 0.8 } else { 3.0 }).exp();
            if (gx - cam.0).hypot(gy - cam.1) > 25.0 { cam = (gx, gy); } else { cam.0 += (gx - cam.0) * k; cam.1 += (gy - cam.1) * k; }
        }
        let cam_x = (cam.0 * ts - view_w / 2.0).clamp(0.0, (MAP_W as f32 * ts - view_w).max(0.0)).round();
        let cam_y = (cam.1 * ts - view_h / 2.0).clamp(0.0, (MAP_H as f32 * ts - view_h).max(0.0)).round();
        let (tx0, ty0) = ((cam_x / ts) as usize, (cam_y / ts) as usize);
        let season_ix = world.season() as usize;
        // while snow settles (first day of winter) or melts (first day of spring) the winter art is laid over
        // the autumn or spring art, fading in or out
        let snow = snow_cover(world.day(), world.phase());
        let (base_ix, over) = match world.season() {
            Season::Winter if snow < 1.0 => (2, snow),
            Season::Spring if snow > 0.0 => (0, snow),
            _ => (season_ix, 0.0),
        };
        let atlas = &art.atlas[base_ix];
        let rects = &art.rects;
        let draw = |idx: usize, x: f32, y: f32, flip_x: bool| {
            let r = rects[idx];
            let params = DrawTextureParams { source: Some(r), dest_size: Some(vec2(r.w * scale, r.h * scale)), flip_x, ..Default::default() };
            draw_texture_ex(atlas, x, y, WHITE, params.clone());
            if over > 0.0 { draw_texture_ex(&art.atlas[3], x, y, Color::new(1.0, 1.0, 1.0, over), params); }
        };
        // the same, see-through by `alpha` (someone stepping through a door)
        let draw_a = |idx: usize, x: f32, y: f32, flip_x: bool, alpha: f32| {
            let r = rects[idx];
            let params = DrawTextureParams { source: Some(r), dest_size: Some(vec2(r.w * scale, r.h * scale)), flip_x, ..Default::default() };
            draw_texture_ex(atlas, x, y, Color::new(1.0, 1.0, 1.0, alpha), params.clone());
            if over > 0.0 { draw_texture_ex(&art.atlas[3], x, y, Color::new(1.0, 1.0, 1.0, over * alpha), params); }
        };
        let draw_edge = |kind: usize, mask: u8, x: f32, y: f32| {
            draw_texture_ex(&art.edges, x, y, WHITE, DrawTextureParams {
                source: Some(art::Art::edge(kind, mask)), dest_size: Some(vec2(ts, ts)), ..Default::default()
            });
        };
        let seed = world.seed;
        // A path tile with water on both sides is a bridge: water flows under it.
        let is_bridge = |x: usize, y: usize| {
            let wet = |dx: i32, dy: i32| {
                let (nx, ny) = (x as i32 + dx, y as i32 + dy);
                nx >= 0 && ny >= 0 && (nx as usize) < MAP_W && (ny as usize) < MAP_H && world.tile(nx as usize, ny as usize) == Tile::Pond
            };
            world.tile(x, y) == Tile::Path && (wet(-1, 0) && wet(1, 0) || wet(0, -1) && wet(0, 1))
        };
        // Which of the 8 neighbours count as the same kind, for the edge tiles; off the map counts as same.
        let mask = |x: usize, y: usize, same: &dyn Fn(usize, usize) -> bool| -> u8 {
            let mut m = 0;
            for (bit, dx, dy) in [(art::N, 0, -1), (art::E, 1, 0), (art::S, 0, 1), (art::W, -1, 0), (art::NE, 1, -1), (art::SE, 1, 1), (art::SW, -1, 1), (art::NW, -1, -1)] {
                let (nx, ny) = (x as i32 + dx, y as i32 + dy);
                if nx < 0 || ny < 0 || nx as usize >= MAP_W || ny as usize >= MAP_H || same(nx as usize, ny as usize) { m |= bit; }
            }
            m
        };
        let water = |x: usize, y: usize| world.tile(x, y) == Tile::Pond || is_bridge(x, y);
        let field = |x: usize, y: usize| matches!(world.tile(x, y), Tile::Soil | Tile::Crop { .. });
        let paved = |x: usize, y: usize| world.tile(x, y) == Tile::Path;
        let winter = world.season() == Season::Winter;
        // the pond freezes once most of the snow has settled and thaws as it melts
        let icy = snow > 0.6;
        let wave = (get_time() * 1.5) as usize % 2;

        // the wind sways trees, apple trees and the scarecrow: a pixel now and then in a breeze, two in a storm;
        // a gust rolls across the land from the west, so neighbouring trees lean one after another
        let wind = wind_now(&world, get_time());
        // how far a crown leans now, in px (-1 springing back .. 2 in a strong gust); only the crown moves
        let gust = |x: usize, y: usize| -> i32 {
            let t = get_time() as f32 * (1.6 + wind * 3.0) - x as f32 * 0.35 + (hash(x, y) % 7) as f32 * 0.2;
            ((t.sin() * 0.5 + 0.35) * wind * 2.6).round().clamp(-1.0, 2.0) as i32
        };
        // Rows below the screen still matter: tall trees standing there reach up into view.
        let (y_end, x_end) = ((ty0 + vis_h + 3).min(MAP_H), (tx0 + vis_w + 1).min(MAP_W));

        // 1. Ground: grass shades, then water, fields and paths with blended edges, flowers and small details.
        for y in ty0..y_end {
            for x in tx0..x_end {
                let (px, py) = (x as f32 * ts - cam_x, y as f32 * ts + hud_h - cam_y);
                if py > screen_height() { continue; }
                let t = world.tile(x, y);
                let th = sim::terrain::tile_hash(x, y, seed);
                if !(t == Tile::Pond && mask(x, y, &water) == 255) {
                    let g = sim::terrain::ground(x, y, seed) as usize;
                    draw(S_GROUND + g * GROUND_VARIANTS + th as usize % GROUND_VARIANTS, px, py, false);
                }
                match t {
                    Tile::Pond => draw_edge(if icy { art::EDGE_ICE } else { art::EDGE_WATER + wave }, mask(x, y, &water), px, py),
                    Tile::Soil | Tile::Crop { .. } => draw_edge(art::EDGE_SOIL, mask(x, y, &field), px, py),
                    Tile::Path if is_bridge(x, y) => {
                        draw_edge(if icy { art::EDGE_ICE } else { art::EDGE_WATER + wave }, mask(x, y, &water), px, py);
                        // wooden bridge: planks across the stream with a rail on each side
                        let along_x = world.tile(x, y.saturating_sub(1)) == Tile::Pond;
                        let plank = Color::new(0.56, 0.38, 0.22, 1.0);
                        let gap = Color::new(0.34, 0.22, 0.12, 1.0);
                        if along_x {
                            draw_rectangle(px, py + 0.15 * ts, ts, 0.7 * ts, plank);
                            for k in 0..4 { draw_rectangle(px + k as f32 * 0.25 * ts, py + 0.15 * ts, scale, 0.7 * ts, gap); }
                            draw_rectangle(px, py + 0.1 * ts, ts, 1.5 * scale, gap);
                            draw_rectangle(px, py + 0.85 * ts, ts, 1.5 * scale, gap);
                        } else {
                            draw_rectangle(px + 0.15 * ts, py, 0.7 * ts, ts, plank);
                            for k in 0..4 { draw_rectangle(px + 0.15 * ts, py + k as f32 * 0.25 * ts, 0.7 * ts, scale, gap); }
                        }
                    }
                    Tile::Path => draw_edge(art::EDGE_PATH, mask(x, y, &paved), px, py),
                    Tile::Flower => draw(S_FLOWERS + (th >> 4) as usize % 2, px, py, false),
                    Tile::Garden => draw(S_GARDEN, px, py, false),
                    Tile::Grass if th.is_multiple_of(7) => {
                        let d = (th >> 8) as usize % DETAILS;
                        let ok = match d { 0 | 2 | 5 => !winter, 4 => sim::terrain::ground(x, y, seed) == sim::terrain::Ground::Forest, _ => true };
                        if ok { draw(S_DETAIL + d, px, py, false); }
                    }
                    _ => {}
                }
                if let Tile::Crop { growth, kind } = t {
                    let ripe = match kind { CropKind::Potato => S_POTATO, CropKind::Carrot => S_CARROT, CropKind::Wheat => S_LIFE + sprites_life::WHEAT, CropKind::Pumpkin => S_LIFE + sprites_life::PUMPKIN };
                    let stage = if growth < 0.35 { S_LIFE + sprites_life::CROP_SEEDS } else if growth < 0.8 { S_SPROUT }
                        else if growth < 1.3 { S_LIFE + sprites_life::CROP_SMALL } else if growth < RIPE { S_LEAFY }
                        else if growth > RIPE + WITHER * 0.6 { S_LIFE + sprites_life::WILT + sprites_life::wilt_index(kind) } else { ripe };
                    draw(stage, px, py, false);
                    // ripe crops glint now and then so they catch the eye
                    if growth >= RIPE {
                        let t = get_time() as f32 * 1.2 + (hash(x, y) % 100) as f32;
                        if t.fract() < 0.25 { draw_rectangle(px + (3 + hash(y, x) % 9) as f32 * scale, py + (3 + hash(x, y) % 6) as f32 * scale, scale, scale, Color::new(1.0, 1.0, 0.8, 1.0 - t.fract() * 4.0)); }
                    }
                }
            }
        }

        if winter {
            if walking && prints.last().is_none_or(|p| (p.0 - rx).hypot(p.1 - ry) > 0.5) { prints.push((rx, ry + 0.3, vt)); }
            prints.retain(|p| vt - p.2 < 20.0);
            for p in &prints {
                draw_rectangle(p.0 * ts - cam_x, p.1 * ts + hud_h - cam_y, 2.0 * scale, 1.5 * scale, Color::new(0.45, 0.5, 0.6, 0.5 * (1.0 - ((vt - p.2) / 20.0) as f32)));
            }
        } else if !prints.is_empty() { prints.clear(); }

        // wooden pier: planks over the pond edge and the dock tile, so fishing happens over water
        for tx in [DOCK.0 - 2, DOCK.0 - 1, DOCK.0] {
            let (qx, qy) = (tx as f32 * ts - cam_x, DOCK.1 as f32 * ts + hud_h - cam_y);
            draw_rectangle(qx, qy + ts * 0.2, ts, ts * 0.6, Color::new(0.55, 0.38, 0.2, 1.0));
            for k in 1..4 { draw_rectangle(qx + k as f32 * ts * 0.25, qy + ts * 0.2, scale * 0.6, ts * 0.6, Color::new(0.38, 0.25, 0.13, 1.0)); }
        }
        draw_rectangle((DOCK.0 - 2) as f32 * ts - cam_x, DOCK.1 as f32 * ts + hud_h - cam_y + ts * 0.15, scale * 1.5, ts * 0.7, Color::new(0.3, 0.2, 0.1, 1.0));

        let a = &world.agent;
        // while fishing the farmer steps out on the pier, not on the grass
        let at_pier = matches!(a.task, Some(Task { act: Act::Fish, .. })) && !a.moving && !walking;
        pier += ((if at_pier { 1.5 } else { 0.0 }) - pier) * (1.0 - (-get_frame_time() * 8.0).exp());
        if (pier - if at_pier { 1.5 } else { 0.0 }).abs() < 0.01 { pier = if at_pier { 1.5 } else { 0.0 }; }
        let ax = rx - pier;
        let sleeping_inside = matches!(a.task, Some(Task { act: Act::Sleep, .. })) && !a.moving;
        // the farmer steps in through the door (fading) instead of vanishing on the doorstep, and out again at dawn
        let fdt = get_frame_time() * if paused { 0.0 } else { 4.0 };
        farmer_in = if sleeping_inside { (farmer_in + fdt).min(1.0) } else { (farmer_in - fdt).max(0.0) };
        let farmer_door = farmer_in > 0.0 && farmer_in < 1.0;
        let (fx, fy) = ((ax * ts - ts * 0.5 - cam_x).round(), (ry * ts - 20.0 * scale + hud_h - cam_y).round());
        // the fishing animation: cast, wait, reel in, and a fish swung up on a catch
        let catches = a.fish + a.golden;
        let fish_left = match a.task { Some(Task { act: Act::Fish, work, .. }) if at_pier => Some(work - acc), _ => None };
        let fish_pace = speed * sim::TIME_SCALE; // sim seconds per real second
        fishing.update(fish_left, catches, fish_pace, get_time());
        let fv = fishing.view(get_time(), fish_pace);
        // the dog trots after the farmer and waits by the door while they sleep
        let (gx, gy) = if sleeping_inside { (HOUSE.0 as f32 + 0.3, HOUSE.1 as f32 + 1.4) } else { (rx - if a.flip { -0.9 } else { 0.9 }, ry + 0.2) };
        let (ddx, ddy) = (gx - dog.0, gy - dog.1);
        let dd = (ddx * ddx + ddy * ddy).sqrt();
        let dog_running = dd > 0.35;
        if dd > 20.0 { dog = (gx, gy); } else if dog_running {
            let step = (4.2 * get_frame_time()).min(dd);
            dog.0 += ddx / dd * step; dog.1 += ddy / dd * step;
            if ddx.abs() > 0.02 { dog_flip = ddx < 0.0; }
        }

        // 1b. Reflections: trees, rocks and buildings standing on a shore show upside down in the water below them,
        // rippling a little (fainter on ice).
        for y in ty0.saturating_sub(1)..y_end.saturating_sub(1) {
            for x in tx0..x_end {
                let t = world.tile(x, y);
                let below = |k: usize| y + k < MAP_H && world.tile(x, y + k) == Tile::Pond;
                if !below(1) { continue; }
                let th = sim::terrain::tile_hash(x, y, seed);
                let (idx, flip, left) = match t {
                    Tile::Tree => (S_TREES + sim::terrain::tree_kind(x, y, seed) as usize * TREE_VARIANTS + (th >> 3) as usize % TREE_VARIANTS, (th >> 5).is_multiple_of(2), x as f32),
                    Tile::Rock => (S_ROCKS + (th >> 3) as usize % ROCK_VARIANTS, (th >> 6).is_multiple_of(2), x as f32),
                    Tile::Apple { ripe } => (if ripe { S_APPLE_RIPE } else { S_APPLE }, false, x as f32),
                    _ => match sim::ALL_BUILDINGS.iter().find(|b| b.tile() == t && b.site() == (x, y)).and_then(|b| bld_pic(*b)) {
                        Some(pic) => (S_BLD + pic, false, x as f32),
                        None => continue,
                    },
                };
                let r = rects[idx];
                let deep = (1..=3).take_while(|k| below(*k)).count() as f32;
                let hh = r.h.min(deep * TILE as f32);
                let (px, py) = (left * ts - cam_x, (y + 1) as f32 * ts + hud_h - cam_y);
                let a = if icy { 0.12 } else { 0.3 };
                for band in 0..(hh as usize).div_ceil(2) {
                    // two pixel rows at a time, each shifted by the ripple
                    let ry = band as f32 * 2.0;
                    let wob = ((get_time() as f32 * 2.0 + ry * 0.7).sin() * if icy { 0.0 } else { 0.6 }).round() * scale;
                    let src = Rect::new(r.x, r.y + r.h - ry - 2.0, r.w, 2.0);
                    draw_texture_ex(atlas, px + wob, py + ry * scale, Color::new(0.75, 0.88, 1.0, a), DrawTextureParams {
                        source: Some(src), dest_size: Some(vec2(r.w * scale, 2.0 * scale)), flip_x: flip, flip_y: true, ..Default::default()
                    });
                }
            }
        }

        // which way the farmer faces: from behind while walking mostly up the screen
        {
            let (dx, dy) = (rx - last_pos.0, ry - last_pos.1);
            if walking && dx.hypot(dy) > 1e-4 { facing_up = dy < 0.0 && dy.abs() > dx.abs() * 1.2; }
            last_pos = (rx, ry);
        }
        let mut rod_tip: Option<Vec2> = None;
        let mut build_progress = 0.0f32;

        // 2. Everything that stands up, drawn back to front (by where it touches the ground), each on its shadow.
        let mut objs: Vec<(f32, Obj)> = Vec::with_capacity(256);
        // a building stands on its bottom-left tile and reaches up to 2 tiles right and 3 up, so look that far
        // past the view's left and bottom edges or buildings would pop in only once their corner tile shows
        for y in ty0..(y_end + 1).min(MAP_H) {
            for x in tx0.saturating_sub(3)..x_end {
                if !matches!(world.tile(x, y), Tile::Grass | Tile::Flower | Tile::Soil | Tile::Crop { .. } | Tile::Pond | Tile::Path | Tile::Garden | Tile::Wall) {
                    objs.push((y as f32 + 0.6, Obj::Tile(x, y)));
                }
            }
        }
        for i in 0..world.agent.decor as usize { objs.push((decor_site(i).1 as f32 + 0.6, Obj::Decor(i))); }
        // wild animals around the view, the village and its people
        let view = (cam_x / ts, cam_y / ts, (cam_x + view_w) / ts, (cam_y + view_h) / ts);
        let night_now = darkness(world.phase()) > 0.35;
        update_critters(&mut critters, &world, view, [(rx, ry), dog], get_frame_time() * if paused { 0.0 } else { 1.0 }, night_now, icy);
        for (i, c) in critters.iter().enumerate() { objs.push((c.y, Obj::Critter(i))); }
        let in_view = |x: f32, y: f32| x > view.0 - 4.0 && x < view.2 + 4.0 && y > view.1 - 1.0 && y < view.3 + 4.0;
        for (i, &(vx, vy, _)) in village.iter().enumerate() { if in_view(vx as f32, vy as f32) { objs.push((vy as f32 + 0.6, Obj::Village(i))); } }
        // villagers head home at dusk (or when a storm comes) and go in through their own door; out again by day
        let home_time = darkness(world.phase()) > 0.25 || world.storm_now();
        for v in villagers_out.iter_mut() { v.advance(get_frame_time() * if paused { 0.0 } else { 1.0 }, home_time); }
        let villagers: Vec<_> = villagers_out.iter().filter_map(|v| v.at(get_time())).collect();
        let doors_open: Vec<(f32, f32)> = villagers_out.iter().filter_map(|v| v.at_door()).collect();
        for (i, v) in villagers.iter().enumerate() { if in_view(v.0, v.1) { objs.push((v.1, Obj::Villager(i))); } }
        // a building going up: the farmer is on the way to its site or at work there
        if let Some(Task { act: Act::Build, target, work }) = world.agent.task {
            if let Some(b) = sim::ALL_BUILDINGS.iter().copied().find(|b| b.site() == target && !world.has(*b)) {
                let at_work = !world.agent.moving;
                build_progress = if at_work { (1.0 - work / 6.0).clamp(0.0, 1.0) } else { 0.0 };
                objs.push((target.1 as f32 + 0.6, Obj::Building(b)));
            }
        }
        // festival days: the village square fills with stalls and dancing villagers
        // (the stalls stay up all the festival day; the dancers drift home as night falls)
        let festival = (world.festival_today() || world.fishing_festival_today() || world.flower_festival_today()) && !world.raining_now();
        let dancers = ((0.35 - darkness(world.phase())) / 0.15).clamp(0.0, 1.0);
        let square = village.iter().find(|v| v.2 == 2).map(|v| (v.0 as f32 + 0.5, v.1 as f32 + 0.5)).unwrap_or((0.0, 0.0));
        if festival && in_view(square.0, square.1) {
            for i in 0..2 { objs.push((square.1 + 1.6, Obj::Stall(i))); }
            for i in (0..7).filter(|_| dancers > 0.0) { let a = i as f32 / 7.0 * std::f32::consts::TAU + get_time() as f32 * 0.3; objs.push((square.1 + 2.0 + a.sin() * 1.1, Obj::Reveller(i))); }
        }
        let shade = 1.0 - darkness(world.phase());
        // the cow grazes beside the barn by day (render-only); in winter she stays inside
        // at dusk she ambles back to the barn doors and goes in (and comes out again in the morning)
        let cow_home = winter || darkness(world.phase()) >= 0.4;
        let cdt = get_frame_time() * if paused { 0.0 } else { 0.2 };
        cow_in = if cow_home { (cow_in + cdt).min(1.0) } else { (cow_in - cdt).max(0.0) };
        let cow = if world.has(Building::Barn) && cow_in < 1.0 {
            let (bx, by) = Building::Barn.site();
            let t = vt as f32 * 0.15;
            let graze = (bx as f32 + t.sin() * 1.1 + 1.0, by as f32 + 0.9);
            let k = (cow_in / 0.8).min(1.0);
            let k = k * k * (3.0 - 2.0 * k);
            let (door_x, door_y) = (bx as f32 + 1.0, by as f32 + 0.35);
            let p = (graze.0 + (door_x - graze.0) * k, graze.1 + (door_y - graze.1) * k);
            let walking_in = cow_in > 0.0 && (door_x - graze.0).abs() > 0.05;
            let flip = if walking_in { (door_x - graze.0 < 0.0) == cow_home } else { t.cos() < 0.0 };
            objs.push((p.1 + 0.95, Obj::Cow));
            Some((p.0, p.1, flip, ((1.0 - cow_in) / 0.2).min(1.0)))
        } else { None };
        // chickens peck around the coop
        // (at dusk they roam less and less and huddle by the coop door through the night)
        let (ccx, ccy) = Building::Coop.site();
        let roam = 1.0 - darkness(world.phase());
        let chickens: Vec<(f32, f32, bool)> = (0..world.chickens as usize).map(|i| {
            let t = vt as f32 * 0.4 + i as f32 * 2.1;
            let ox = t.sin() * 0.9 * roam + (hash(i, 3) % 7) as f32 * 0.1 - 0.3;
            let oy = (t * 0.7).cos() * 0.6 * roam + 0.9;
            (ccx as f32 + 0.5 + ox, ccy as f32 + oy, t.cos() < 0.0)
        }).collect();
        for (i, c) in chickens.iter().enumerate() { objs.push((c.1 + 0.9, Obj::Chicken(i))); }
        if farmer_in < 1.0 { objs.push((ry + 0.25, Obj::Farmer)); }
        objs.push((dog.1 + 0.3, Obj::Dog));
        if winter { objs.push((HOUSE.1 as f32 + 1.95, Obj::Snowman)); }
        objs.sort_by(|p, q| p.0.total_cmp(&q.0));

        // an open cottage door (the 48x48 house pictures share one door): the lamp-lit room shows through
        let open_door = |left: f32, top: f32| {
            let glow = darkness(world.phase()) / 0.6;
            let room = Color::new(0.28 + 0.62 * glow, 0.17 + 0.47 * glow, 0.09 + 0.2 * glow, 1.0);
            draw_rectangle(left + 20.0 * scale, top + 32.0 * scale, 8.0 * scale, 12.0 * scale, room);
            draw_rectangle(left + 20.0 * scale, top + 32.0 * scale, 2.0 * scale, 12.0 * scale, Color::new(0.45, 0.3, 0.17, 1.0));
        };
        for (_, o) in &objs {
            match *o {
                Obj::Tile(x, y) => {
                    let (px, py) = (x as f32 * ts - cam_x, y as f32 * ts + hud_h - cam_y);
                    let t = world.tile(x, y);
                    let th = sim::terrain::tile_hash(x, y, seed);
                    // a soft shadow where it meets the ground; buildings get one as wide as their footprint
                    let wide = sim::ALL_BUILDINGS.iter().find(|b| b.tile() == t && b.site() == (x, y)).map(|b| b.footprint().0 as f32);
                    let (wx, ww) = if t == Tile::House { (px - ts, 3.0) } else { (px, wide.unwrap_or(1.0)) };
                    let (rx, ry) = match t { Tile::Tree => (0.42, 0.13), Tile::Rock | Tile::Sapling | Tile::Lantern | Tile::Scarecrow => (0.3, 0.09), _ => (0.5 * ww, 0.16) };
                    draw_ellipse(wx + ts * 0.5 * ww, py + ts * 0.88, rx * ts, ry * ts, 0.0, Color::new(0.05, 0.08, 0.1, 0.28 * shade));
                    // a building picture stands on the bottom-left tile of its footprint
                    let bld = |i: usize, left: f32| { let r = rects[S_BLD + i]; draw(S_BLD + i, left, py + ts - r.h * scale, false); py + ts - r.h * scale };
                    match t {
                        Tile::House => {
                            let top = bld(world.agent.house_lvl.min(3) as usize, px - ts);
                            if farmer_door { open_door(px - ts, top); }
                            let (px, py) = (px - ts, top);
                            if world.agent.flag {
                                // flagpole on the roof, the cloth ripples in the wind
                                let t = get_time() as f32 * (2.0 + wind * 8.0);
                                draw_rectangle(px + 13.0 * scale, py + 1.0 * scale, scale, 9.0 * scale, Color::new(0.35, 0.25, 0.2, 1.0));
                                for i in 0..5 {
                                    draw_rectangle(px + (14 + i) as f32 * scale, py + 1.0 * scale + (t + i as f32 * 0.8).sin() * 0.6 * scale, scale, 3.0 * scale, Color::new(0.9, 0.25 + 0.1 * i as f32 * 0.5, 0.2, 1.0));
                                }
                            }
                            if world.agent.vane {
                                // weathervane on the ridge: a cock that swings slowly with the wind
                                let sway = (get_time() as f32 * 0.7).sin();
                                let c = Color::new(0.2, 0.2, 0.25, 1.0);
                                draw_rectangle(px + 26.0 * scale, py - 1.0 * scale, scale, 5.0 * scale, c);
                                draw_rectangle(px + (24.0 + sway) * scale, py - 2.0 * scale, 5.0 * scale, scale, c);
                                draw_rectangle(px + (28.0 + sway) * scale, py - 3.0 * scale, scale, 2.0 * scale, Color::new(0.8, 0.3, 0.2, 1.0));
                            }
                        }
                        Tile::Tree => {
                            let kind = sim::terrain::tree_kind(x, y, seed) as usize;
                            let slot = kind * TREE_VARIANTS + (th >> 3) as usize % TREE_VARIANTS;
                            let flip = (th >> 5).is_multiple_of(2);
                            // a flipped picture leans the other way, so flip the lean too: the wind blows east
                            let lean = if flip { -gust(x, y) } else { gust(x, y) };
                            let idx = swayed(S_TREES + slot, slot, lean);
                            draw(idx, px, py + ts - rects[idx].h * scale, flip);
                        }
                        Tile::Rock => draw(S_ROCKS + (th >> 3) as usize % ROCK_VARIANTS, px, py, (th >> 6).is_multiple_of(2)),
                        Tile::Chest => draw(S_CHEST, px, py, false),
                        Tile::Greenhouse => { bld(sprites_bld::GREENHOUSE, px); }
                        Tile::Coop => { bld(sprites_bld::COOP, px); }
                        Tile::Fence => draw(S_FENCE, px, py, false),
                        Tile::Lantern => { bld(sprites_bld::LANTERN, px); }
                        Tile::Beehive => draw(S_BEEHIVE, px, py, false),
                        Tile::Barn => { bld(sprites_bld::BARN, px); }
                        Tile::Scarecrow => draw(S_SCARECROW, px, py, false),
                        Tile::Sapling => draw(S_SAPLING, px, py, false),
                        Tile::Apple { ripe } => draw(swayed(if ripe { S_APPLE_RIPE } else { S_APPLE }, SWAY_APPLE + usize::from(ripe), gust(x, y)), px, py, false),
                        Tile::Market => { bld(sprites_bld::MARKET, px); }
                        Tile::Well => { bld(sprites_bld::WELL, px); }
                        Tile::Windmill => {
                            // four lattice sails turn on the hub; real time keeps them smooth at any game speed
                            let top = bld(sprites_bld::WINDMILL, px);
                            let (hx, hy) = (px + sprites_bld::MILL_HUB.0 * scale, top + sprites_bld::MILL_HUB.1 * scale);
                            let turn = (get_time() as f32 * (0.3 + wind * 2.4)) % std::f32::consts::TAU;
                            let wood = Color::new(0.36, 0.24, 0.15, 1.0);
                            let cloth = Color::new(0.93, 0.9, 0.82, 1.0);
                            for k in 0..4 {
                                let a = turn + k as f32 * std::f32::consts::FRAC_PI_2;
                                let (c, s) = (a.cos(), a.sin());
                                let at = |r: f32, side: f32| vec2(hx + (c * r - s * side) * scale, hy + (s * r + c * side) * scale);
                                draw_triangle(at(5.0, 0.5), at(21.0, 0.5), at(21.0, 5.0), cloth);
                                draw_triangle(at(5.0, 0.5), at(21.0, 5.0), at(5.0, 4.0), cloth);
                                for r in [9.0, 13.0, 17.0] { let (p, q) = (at(r, 0.5), at(r, 4.6)); draw_line(p.x, p.y, q.x, q.y, scale * 0.5, wood); }
                                let (p, q) = (at(0.0, 0.0), at(22.0, 0.0));
                                draw_line(p.x, p.y, q.x, q.y, scale * 1.2, wood);
                            }
                            draw_circle(hx, hy, scale * 1.5, Color::new(0.25, 0.16, 0.1, 1.0));
                        }
                        _ => {}
                    }
                }
                Obj::Decor(i) => {
                    // garden decor the farmer bought after the weathervane; the fountain sparkles
                    let (dx, dy) = decor_site(i);
                    let (px, py) = (dx as f32 * ts - cam_x, dy as f32 * ts + hud_h - cam_y);
                    draw_ellipse(px + ts * 0.5, py + ts * 0.88, 0.4 * ts, 0.12 * ts, 0.0, Color::new(0.05, 0.08, 0.1, 0.25 * shade));
                    draw(S_DECOR + i, px, py, false);
                    if i == 2 && !winter && (get_time() * 3.0).fract() < 0.5 {
                        draw_rectangle(px + 7.0 * scale, py + scale, scale, scale, Color::new(0.85, 0.95, 1.0, 0.9));
                    }
                }
                Obj::Cow => if let Some((cx, cy, flip, alpha)) = cow {
                    draw_ellipse(cx * ts - cam_x + ts * 0.5, cy * ts + hud_h - cam_y + ts * 0.9, 0.4 * ts, 0.1 * ts, 0.0, Color::new(0.05, 0.08, 0.1, 0.22 * shade * alpha));
                    draw_a(S_COW, cx * ts - cam_x, cy * ts + hud_h - cam_y, flip, alpha);
                }
                Obj::Chicken(i) => {
                    let (cx, cy, flip) = chickens[i];
                    draw(S_CHICKEN, cx * ts - cam_x, cy * ts + hud_h - cam_y, flip);
                }
                Obj::Farmer => {
                    // soft shadow under the farmer, fainter at night
                    let fa = 1.0 - farmer_in;
                    draw_ellipse(ax * ts - cam_x, a.y * ts + hud_h - cam_y + 0.3 * ts, 0.3 * ts, 0.1 * ts, 0.0, Color::new(0.0, 0.0, 0.0, 0.25 * shade * fa));
                    // legs step in real time (a little quicker when the clock runs fast), not on sim steps
                    let frame = if walking { 1 + ((walk_clock * 8.0 * speed.sqrt().min(2.0)) as usize % 2) } else { 0 };
                    // working (digging, chopping, casting) is a quick up-and-down bob
                    let busy = !a.moving && !walking && matches!(a.task, Some(Task { act: Act::Till | Act::Plant | Act::Harvest | Act::Chop | Act::Mine | Act::Fish | Act::Garden | Act::Build, .. }));
                    // work debris at the target tile: dirt, wood chips, stone dust or water drops
                    if let (true, Some(task)) = (busy && !at_pier, a.task) {
                        let col = match task.act { Act::Chop => Color::new(0.65, 0.45, 0.25, 1.0), Act::Mine => Color::new(0.7, 0.7, 0.72, 1.0), Act::Fish => Color::new(0.6, 0.8, 1.0, 1.0), _ => Color::new(0.5, 0.35, 0.2, 1.0) };
                        let (bx, by) = ((task.target.0 as f32 + 0.5) * ts - cam_x, (task.target.1 as f32 + 0.6) * ts + hud_h - cam_y);
                        let t = get_time() as f32 * 3.0;
                        for i in 0..4 {
                            let f = (t + i as f32 * 0.25).fract();
                            let dir = if i % 2 == 0 { 1.0 } else { -1.0 } * (0.4 + (i / 2) as f32 * 0.5);
                            draw_rectangle(bx + dir * f * 0.6 * ts, by - (f * (1.0 - f)) * 1.6 * ts, scale, scale, Color { a: 1.0 - f, ..col });
                        }
                    }
                    let bob = if busy && !at_pier { (get_time() as f32 * 12.0).sin().abs() * 1.5 * scale } else { 0.0 };
                    let pose = if busy && at_pier { fv.pose } else { None };
                    let body = match pose {
                        Some(p) => S_LIFE + sprites_life::FISHING + p,
                        None if facing_up && !busy => S_LIFE + sprites_life::BACK + frame,
                        None => S_FARMER + frame,
                    };
                    draw_a(body, fx, fy - bob - farmer_in * 0.3 * ts, a.flip, fa);
                    // the tool for the job in hand: swung while working, held while walking to it
                    if let Some(k) = a.task.and_then(|t| tool_for(t.act)) {
                        let t = get_time() as f32;
                        let swing = if !busy { 0.35 } else {
                            match k {
                                sprites_life::HOE | sprites_life::AXE | sprites_life::PICK | sprites_life::HAMMER => -0.9 + 1.5 * (1.0 - (t * 1.9).fract()).powi(2),
                                sprites_life::CAN => 0.7 + (t * 3.0).sin() * 0.1,
                                sprites_life::ROD => fv.swing,
                                _ => (t * 4.0).sin() * 0.2,
                            }
                        };
                        let (hx, hy) = pose.map_or((13.0, 17.0), |p| sprites_life::FISH_HAND[p]);
                        let hx = if a.flip { 16.0 - hx } else { hx };
                        let (hand, rot) = (vec2(fx + hx * scale, fy - bob + hy * scale), if a.flip { -swing } else { swing });
                        let r = rects[S_LIFE + sprites_life::TOOL + k];
                        let (gx, gy) = sprites_life::GRIP;
                        let gx = if a.flip { 16.0 - gx } else { gx };
                        draw_texture_ex(atlas, hand.x - gx * scale, hand.y - gy * scale, WHITE, DrawTextureParams {
                            source: Some(r), dest_size: Some(vec2(r.w * scale, r.h * scale)), flip_x: a.flip, rotation: rot, pivot: Some(hand), ..Default::default()
                        });
                        if k == sprites_life::ROD { rod_tip = Some(hand + Vec2::from_angle(rot).rotate(vec2(if a.flip { -10.5 } else { 10.5 }, -12.5) * scale)); }
                    }
                    // out in the rain the farmer holds up a little red umbrella
                    if world.raining_now() && !busy {
                        let (ux, uy) = (fx + (if a.flip { 5.0 } else { 11.0 }) * scale, fy - bob);
                        draw_line(ux, uy + 4.0 * scale, ux, uy + 10.0 * scale, scale * 0.8, Color::new(0.3, 0.2, 0.15, 1.0));
                        draw_triangle(vec2(ux - 6.0 * scale, uy + 4.0 * scale), vec2(ux + 6.0 * scale, uy + 4.0 * scale), vec2(ux, uy - 1.0 * scale), Color::new(0.85, 0.2, 0.2, 1.0));
                        draw_line(ux - 6.0 * scale, uy + 4.0 * scale, ux + 6.0 * scale, uy + 4.0 * scale, scale * 0.8, Color::new(0.95, 0.85, 0.85, 1.0));
                    }
                }
                Obj::Dog => {
                    let bob = if dog_running { (get_time() as f32 * 14.0).sin().abs() * 1.5 * scale } else { 0.0 };
                    draw_ellipse(dog.0 * ts - cam_x, dog.1 * ts + hud_h - cam_y + 0.3 * ts, 0.25 * ts, 0.08 * ts, 0.0, Color::new(0.0, 0.0, 0.0, 0.2 * shade));
                    draw(S_DOG, dog.0 * ts - ts * 0.5 - cam_x, dog.1 * ts - 0.6 * ts + hud_h - cam_y - bob, dog_flip);
                    // a little heart floats up when the dog has caught up with the farmer and they both stand still
                    if !dog_running && !a.moving && !sleeping_inside {
                        let age = (get_time() as f32 * 0.5).fract();
                        let (hx, hy) = (dog.0 * ts - cam_x + (age * 9.0).sin() * 2.0 * scale, dog.1 * ts - 0.7 * ts + hud_h - cam_y - age * 0.6 * ts);
                        let c = Color::new(0.95, 0.3, 0.4, 1.0 - age);
                        draw_circle(hx - scale, hy, scale * 1.2, c);
                        draw_circle(hx + scale, hy, scale * 1.2, c);
                        draw_triangle(vec2(hx - 2.2 * scale, hy + 0.4 * scale), vec2(hx + 2.2 * scale, hy + 0.4 * scale), vec2(hx, hy + 2.8 * scale), c);
                    }
                }
                Obj::Critter(i) => {
                    let c = &critters[i];
                    let moving = (c.tx - c.x).hypot(c.ty - c.y) > 0.05;
                    let tick = (get_time() * if c.running { 10.0 } else { 5.0 }) as usize % 2;
                    let (idx, w, h) = match c.kind {
                        Kind::Rabbit => (sprites_life::RABBIT + if moving { tick } else { 0 }, 1.0, 1.0),
                        Kind::Deer => (sprites_life::DEER + usize::from(!moving && c.rest > 0.0 && (get_time() * 0.3 + c.x as f64).fract() < 0.7), 2.0, 2.0),
                        Kind::Duck => (sprites_life::DUCK + (get_time() * 1.5) as usize % 2, 1.0, 1.0),
                        Kind::Fox => (sprites_life::FOX + if moving { tick } else { 0 }, 1.0, 1.0),
                    };
                    let (px, py) = ((c.x - w / 2.0) * ts - cam_x, (c.y - h + 0.15) * ts + hud_h - cam_y);
                    if c.kind != Kind::Duck { draw_ellipse(c.x * ts - cam_x, c.y * ts + hud_h - cam_y, 0.28 * w * ts, 0.07 * ts, 0.0, Color::new(0.0, 0.0, 0.0, 0.2 * shade)); }
                    draw(S_LIFE + idx, px, py, c.flip);
                }
                Obj::Village(i) => {
                    let (vx, vy, kind) = village[i];
                    let (px, py) = (vx as f32 * ts - cam_x, (vy + 1) as f32 * ts + hud_h - cam_y);
                    let (idx, wide) = match kind { 0 | 1 => (S_LIFE + sprites_life::VHOUSE + kind as usize, 3.0), 2 => (S_BLD + sprites_bld::WELL, 1.0), _ => (S_LIFE + sprites_life::SIGN, 1.0) };
                    draw_ellipse(px + wide * ts * 0.5, py - ts * 0.12, wide * ts * 0.5, 0.16 * ts, 0.0, Color::new(0.05, 0.08, 0.1, 0.28 * shade));
                    let r = rects[idx];
                    draw(idx, px, py - r.h * scale, false);
                    if kind < 2 && doors_open.iter().any(|d| (d.0 - (vx as f32 + 1.5)).abs() < 0.1 && (d.1 - (vy as f32 + 1.2)).abs() < 0.1) {
                        open_door(px, py - r.h * scale);
                    }
                    if kind == 3 {
                        let size = 6.0 * scale;
                        let tw = measure_text("Köy", None, size as u16, 1.0).width;
                        draw_text("Köy", px + 8.0 * scale - tw / 2.0, py - r.h * scale + 10.0 * scale, size, Color::new(0.25, 0.15, 0.08, 1.0));
                    }
                }
                Obj::Villager(i) => {
                    let (x, y, back, left, frame, alpha) = villagers[i];
                    let look = i % sprites_life::VILLAGER_LOOKS;
                    draw_ellipse(x * ts - cam_x, y * ts + hud_h - cam_y, 0.28 * ts, 0.08 * ts, 0.0, Color::new(0.0, 0.0, 0.0, 0.22 * shade * alpha));
                    draw_a(S_LIFE + sprites_life::VILLAGER + look * 6 + usize::from(back) * 3 + frame, (x - 0.5) * ts - cam_x, y * ts - 20.0 * scale + hud_h - cam_y, left, alpha);
                }
                Obj::Building(b) => {
                    // the site: a dug patch with stakes; once work starts the building rises from the ground inside scaffolding
                    let (sx, sy) = b.site();
                    let (w, _) = b.footprint();
                    let (px, by) = (sx as f32 * ts - cam_x, (sy + 1) as f32 * ts + hud_h - cam_y);
                    let fw = w as f32 * ts;
                    draw_rectangle(px + scale, by - 0.9 * ts, fw - 2.0 * scale, 0.8 * ts, Color::new(0.45, 0.32, 0.2, 0.55));
                    let idx = match bld_pic(b) { Some(p) => S_BLD + p, None => match b { Building::Chest => S_CHEST, Building::Fence => S_FENCE, Building::Beehive => S_BEEHIVE, _ => S_SCARECROW } };
                    let r = rects[idx];
                    if build_progress > 0.0 {
                        let hh = (r.h * build_progress).ceil();
                        draw_texture_ex(atlas, px, by - hh * scale, WHITE, DrawTextureParams {
                            source: Some(Rect::new(r.x, r.y + r.h - hh, r.w, hh)), dest_size: Some(vec2(r.w * scale, hh * scale)), ..Default::default()
                        });
                    }
                    let pole = Color::new(0.5, 0.34, 0.18, 1.0);
                    let top = by - (r.h * build_progress.max(0.25) + 4.0) * scale;
                    for k in 0..=w { draw_rectangle(px + k as f32 * (fw - 2.0 * scale) / w as f32, top, 2.0 * scale, by - top, pole); }
                    if build_progress > 0.0 { draw_rectangle(px - scale, top + 2.0 * scale, fw + 2.0 * scale, 1.5 * scale, pole); }
                    else { draw_line(px, by - 0.5 * ts, px + fw, by - 0.5 * ts, scale * 0.5, Color::new(0.95, 0.95, 0.9, 0.9)); }
                }
                Obj::Stall(i) => {
                    let (x, y) = (square.0 + if i == 0 { -4.5 } else { 2.5 }, square.1 + 1.6);
                    let r = rects[S_BLD + sprites_bld::MARKET];
                    draw(S_BLD + sprites_bld::MARKET, x * ts - cam_x, y * ts + hud_h - cam_y - r.h * scale + 0.4 * ts, false);
                }
                Obj::Reveller(i) => {
                    // villagers dance in a ring round the well, hopping to the music
                    let a = i as f32 / 7.0 * std::f32::consts::TAU + get_time() as f32 * 0.3;
                    let (x, y) = (square.0 + a.cos() * 1.8, square.1 + 2.0 + a.sin() * 1.1);
                    let hop = ((get_time() as f32 * 6.0 + i as f32).sin().abs() * 2.0).round() * scale;
                    let look = i % sprites_life::VILLAGER_LOOKS;
                    draw_ellipse(x * ts - cam_x, y * ts + hud_h - cam_y, 0.28 * ts, 0.08 * ts, 0.0, Color::new(0.0, 0.0, 0.0, 0.2 * shade * dancers));
                    draw_a(S_LIFE + sprites_life::VILLAGER + look * 6 + usize::from(a.sin() < 0.0) * 3 + 1 + (get_time() * 4.0) as usize % 2, (x - 0.5) * ts - cam_x, y * ts - 20.0 * scale + hud_h - cam_y - hop, a.cos() > 0.0, dancers);
                }
                Obj::Snowman => {
                    // a snowman stands by the house all winter
                    let (sx, sy) = ((HOUSE.0 as f32 - 1.2) * ts - cam_x, (HOUSE.1 as f32 + 1.9) * ts + hud_h - cam_y);
                    let snow = Color::new(0.96, 0.98, 1.0, 1.0);
                    draw_ellipse(sx, sy + 0.05 * ts, 0.3 * ts, 0.07 * ts, 0.0, Color::new(0.0, 0.0, 0.0, 0.18));
                    draw_circle(sx, sy - 0.12 * ts, 0.2 * ts, snow);
                    draw_circle(sx, sy - 0.42 * ts, 0.14 * ts, snow);
                    let u = scale;
                    draw_rectangle(sx - 2.0 * u, sy - 0.47 * ts, u, u, Color::new(0.1, 0.1, 0.1, 1.0));
                    draw_rectangle(sx + u, sy - 0.47 * ts, u, u, Color::new(0.1, 0.1, 0.1, 1.0));
                    draw_rectangle(sx - u * 0.5, sy - 0.42 * ts, 3.0 * u, u, Color::new(1.0, 0.5, 0.1, 1.0));
                    draw_rectangle(sx - 3.0 * u, sy - 0.58 * ts, 6.0 * u, u, Color::new(0.2, 0.2, 0.25, 1.0));
                }
            }
        }

        // while the farmer sleeps, little z's float up from the chimney side of the house
        if sleeping_inside {
            let t = get_time() as f32;
            for i in 0..3 {
                let age = (t * 0.5 + i as f32 / 3.0).fract();
                let (zx, zy) = ((HOUSE.0 as f32 + 0.9) * ts - cam_x + (age * 5.0).sin() * 3.0 * scale, HOUSE.1 as f32 * ts + hud_h - cam_y - age * 1.6 * ts);
                let px = (10.0 + age * 12.0) * scale / 2.0 + 10.0;
                draw_text("z", zx, zy, px, Color::new(1.0, 1.0, 1.0, 1.0 - age));
            }
        }

        // fishing line, bobber, and a fish swung up on a catch (no splashes: the water stays calm)
        if let Some(tip) = rod_tip {
            let t = get_time() as f32;
            let to_px = |x: f32, y: f32| vec2(x * ts - cam_x, y * ts + hud_h - cam_y);
            let spot = to_px(DOCK.0 as f32 - 2.5 + (t * 1.3).sin() * 0.05, DOCK.1 as f32 + 0.5 + (t * 2.0).sin() * 0.04);
            let pier_end = to_px(DOCK.0 as f32 - 2.15, DOCK.1 as f32 + 0.75);
            let line = Color::new(0.92, 0.92, 0.9, 0.85);
            let caught = fishing.catch_age(get_time());
            let (end, sag) = match (fv.bobber, caught) {
                (_, Some(age)) => (tip + vec2((age * 9.0).sin() * 1.5 * scale, 6.0 * scale), 0.0),
                (Bobber::Tip, _) => (tip + vec2((t * 3.0).sin() * scale, 4.0 * scale), 0.0),
                (Bobber::Flying(w), _) => (tip.lerp(spot, ease(w)) - vec2(0.0, (w * std::f32::consts::PI).sin() * 1.1 * ts), 0.0),
                (Bobber::Water { pull }, _) => {
                    // a nibble now and then tugs the bobber under; reeling drags it to the pier, the line taut
                    let nibble = if pull == 0.0 && (t * 0.45).fract() < 0.06 { 1.5 * scale } else { 0.0 };
                    let jerk = if pull > 0.0 { vec2((t * 31.0).sin(), (t * 17.0).cos().max(0.0) * 1.5) * scale } else { Vec2::ZERO };
                    (spot.lerp(pier_end, pull) + vec2(0.0, nibble) + jerk, 0.35 * ts * (1.0 - pull))
                }
            };
            // the line sags in a soft curve while it waits
            let mid = (tip + end) * 0.5 + vec2(0.0, sag);
            let mut p = tip;
            for i in 1..=8 {
                let k = i as f32 / 8.0;
                let q = tip * (1.0 - k) * (1.0 - k) + mid * 2.0 * k * (1.0 - k) + end * k * k;
                draw_line(p.x, p.y, q.x, q.y, 1.0, line);
                p = q;
            }
            if let Some(age) = caught {
                // the fish hangs from the hook by its mouth, flapping, then drops into the basket
                let r = rects[S_LIFE + sprites_life::ICON + sprites_life::ICON_FISH];
                let fade = ((CATCH_SHOW as f32 - age) / 0.2).clamp(0.0, 1.0);
                let flap = (age * 22.0).sin() * 0.3;
                // the picture's mouth (2, 7.5) sits on the hook; a quarter turn hangs the body below it
                draw_texture_ex(atlas, end.x - 2.0 * scale, end.y - 7.5 * scale, Color::new(1.0, 1.0, 1.0, fade), DrawTextureParams {
                    source: Some(r), dest_size: Some(vec2(r.w * scale, r.h * scale)), rotation: std::f32::consts::FRAC_PI_2 + flap,
                    pivot: Some(end), ..Default::default()
                });
            } else {
                // red and white float
                draw_rectangle(end.x - scale, end.y - scale, 2.0 * scale, scale, Color::new(0.85, 0.2, 0.2, 1.0));
                draw_rectangle(end.x - scale, end.y, 2.0 * scale, scale, Color::new(0.95, 0.95, 0.92, 1.0));
            }
        }

        // Chimney smoke: thicker while the farmer is home or it is cold; drifts with real time.
        {
            let cold = world.season() == Season::Winter || world.is_night();
            let puffs = if sleeping_inside || cold { 6 } else { 3 };
            let (hx, hy) = ((HOUSE.0 - 1) as f32 * ts + 35.5 * scale - cam_x, (HOUSE.1 + 1) as f32 * ts - 48.0 * scale + hud_h - cam_y);
            for i in 0..puffs {
                let t = ((get_time() as f32 * 0.35) + i as f32 / puffs as f32).fract(); // 0 = chimney, 1 = gone
                let x = hx + (t * 9.0 + i as f32).sin() * 2.0 * scale + t * (2.0 + wind * 16.0) * scale;
                let y = hy - t * 14.0 * scale;
                let r = (1.0 + t * 2.5) * scale;
                draw_circle(x, y, r, Color::new(0.85, 0.85, 0.88, 0.55 * (1.0 - t)));
            }
        }

        // soft cloud shadows drift across the ground on sunny days
        if world.weather == Weather::Sunny && darkness(world.phase()) < 0.2 {
            let t = get_time() as f32;
            for i in 0..5 {
                let h = hash(i, 733) as f32;
                let x = (t * (9.0 + h % 7.0) + h * 5.0) % (screen_width() + 600.0) - 300.0;
                let y = hud_h + (h * 0.37 % 1.0) * (screen_height() - hud_h) * 0.9 + (t * 0.3 + h).sin() * 12.0;
                draw_ellipse(x, y, 130.0 + h % 50.0, 36.0 + h % 14.0, 0.0, Color::new(0.0, 0.05, 0.15, 0.07));
            }
        }

        // season tint and weather over the world
        let (wy, wh) = (hud_h, screen_height() - hud_h);
        let tint = match world.season() {
            Season::Spring => Color::new(1.0, 0.85, 0.9, 0.06),
            Season::Summer => Color::new(1.0, 0.95, 0.6, 0.06),
            Season::Autumn => Color::new(0.9, 0.5, 0.15, 0.06),
            Season::Winter => Color::new(0.92, 0.95, 1.0, 0.10),
        };
        draw_rectangle(0., wy, screen_width(), wh, tint);
        if world.raining_now() || world.weather == Weather::Snow {
            let snow = world.weather == Weather::Snow;
            let n = if world.storm_now() { 260 } else { 120 };
            for i in 0..n {
                let h = hash(i, 17) as f32;
                let fall = (vt as f32 * if snow { 40. } else { 380. } + h) % wh;
                // the wind drives the drops and flakes east, and slants the rain
                let x = (h * 0.37 + vt as f32 * if snow { 6. + wind * 30. } else { 30. + wind * 120. } + (fall * wind * 0.4)).rem_euclid(screen_width());
                if snow { draw_rectangle(x, wy + fall, 3., 3., WHITE); }
                else { draw_line(x, wy + fall, x + 1.0 + wind * 7.0, wy + fall + 9., 1.5, Color::new(0.7, 0.8, 1.0, 0.6)); }
            }
        }

        // winter frost creeps in from the screen edges, thickest at night
        if world.season() == Season::Winter {
            let a = 0.10 + darkness(world.phase()) * 0.12;
            for i in 0..8 {
                let k = i as f32 / 8.0;
                let c = Color::new(0.85, 0.93, 1.0, a * (1.0 - k));
                let d = 3.0 + i as f32 * 5.0 * scale.max(1.0) * 0.5;
                draw_rectangle(0., wy, d, wh, c);
                draw_rectangle(screen_width() - d, wy, d, wh, c);
                draw_rectangle(0., wy, screen_width(), d, c);
                draw_rectangle(0., screen_height() - d, screen_width(), d, c);
            }
        }

        // autumn pumpkins ripen beside the house, with a little stem
        if world.season() == Season::Autumn {
            for i in 0..3 {
                let (px, py) = (HOUSE.0 as f32 - 1.6 + i as f32 * 0.55, HOUSE.1 as f32 + 1.15 + (i % 2) as f32 * 0.12);
                let (sx, sy) = (px * ts - cam_x, py * ts + hud_h - cam_y);
                draw_ellipse(sx, sy, 3.2 * scale, 2.6 * scale, 0.0, Color::new(0.95, 0.5, 0.1, 1.0));
                draw_ellipse(sx, sy, 1.4 * scale, 2.6 * scale, 0.0, Color::new(0.8, 0.38, 0.05, 1.0));
                draw_rectangle(sx - 0.5 * scale, sy - 3.6 * scale, scale, 1.4 * scale, Color::new(0.25, 0.5, 0.15, 1.0));
            }
        }

        // a little red mailbox on a post by the path to the house; its flag goes up on trader days
        {
            let (sx, sy) = ((HOUSE.0 as f32 + 2.9) * ts - cam_x, (HOUSE.1 as f32 + 1.2) * ts + hud_h - cam_y);
            draw_rectangle(sx - 0.5 * scale, sy - 5. * scale, scale, 5. * scale, Color::new(0.4, 0.27, 0.15, 1.0));
            draw_rectangle(sx - 2.5 * scale, sy - 8. * scale, 5. * scale, 3. * scale, Color::new(0.75, 0.15, 0.15, 1.0));
            if world.trader_today() { draw_rectangle(sx + 2.5 * scale, sy - 10. * scale, scale, 4. * scale, Color::new(0.95, 0.85, 0.2, 1.0)); }
        }

        // summer sunflowers stand tall beside the house and turn their faces with the sun
        if world.season() == Season::Summer {
            for i in 0..3 {
                let (px, py) = (HOUSE.0 as f32 + 1.7 + i as f32 * 0.5, HOUSE.1 as f32 + 1.1 + (i % 2) as f32 * 0.1);
                let (sx, sy) = (px * ts - cam_x, py * ts + hud_h - cam_y);
                draw_rectangle(sx - 0.5 * scale, sy - 7. * scale, scale, 7. * scale, Color::new(0.25, 0.5, 0.15, 1.0));
                let lean = (world.phase() as f32 - 0.5) * 2.0 * scale;
                draw_circle(sx + lean, sy - 8. * scale, 3. * scale, Color::new(0.98, 0.78, 0.1, 1.0));
                draw_circle(sx + lean, sy - 8. * scale, 1.4 * scale, Color::new(0.35, 0.2, 0.08, 1.0));
            }
        }

        // spring tulips open beside the house door
        if world.season() == Season::Spring {
            for i in 0..4 {
                let (px, py) = (HOUSE.0 as f32 - 2.4 + i as f32 * 0.4, HOUSE.1 as f32 + 1.2 + (i % 2) as f32 * 0.12);
                let (sx, sy) = (px * ts - cam_x, py * ts + hud_h - cam_y);
                let sway = (get_time() as f32 * 1.5 + i as f32).sin() * 0.4 * scale;
                draw_rectangle(sx - 0.5 * scale, sy - 3. * scale, scale, 3. * scale, Color::new(0.25, 0.55, 0.2, 1.0));
                let col = [Color::new(0.95, 0.25, 0.3, 1.0), Color::new(0.98, 0.85, 0.2, 1.0), Color::new(0.9, 0.4, 0.85, 1.0), Color::new(0.97, 0.6, 0.2, 1.0)][i];
                draw_ellipse(sx + sway, sy - 4. * scale, 1.5 * scale, 2. * scale, 0.0, col);
            }
        }

        // fishing contest day: bunting is strung from the dock to the pond bank, flags rippling
        if world.fishing_festival_today() {
            let (x0, x1) = ((POND.0 as f32) * ts - cam_x, (DOCK.0 as f32 + 1.0) * ts - cam_x);
            let y0 = (DOCK.1 as f32 - 0.3) * ts + hud_h - cam_y;
            let cols = [Color::new(0.9, 0.2, 0.2, 1.0), Color::new(0.95, 0.85, 0.2, 1.0), Color::new(0.2, 0.6, 0.9, 1.0), Color::new(0.3, 0.75, 0.3, 1.0)];
            for i in 0..12 {
                let u = i as f32 / 11.0;
                let (fx, fy) = (x0 + (x1 - x0) * u, y0 + (u * std::f32::consts::PI).sin() * 0.5 * ts);
                let flap = (get_time() as f32 * 3.0 + i as f32).sin() * 0.6 * scale;
                draw_triangle(vec2(fx - 2. * scale, fy), vec2(fx + 2. * scale, fy), vec2(fx + flap, fy + 4. * scale), cols[i % 4]);
            }
        }

        // puddles gleam on the ground while it rains
        if world.raining_now() {
            for i in 0..14 {
                let (tx, ty) = (hash(i, 61) as usize % MAP_W, hash(i, 67) as usize % MAP_H);
                if world.tile(tx, ty) != Tile::Grass { continue; }
                let (px, py) = ((tx as f32 + 0.5) * ts - cam_x, (ty as f32 + 0.7) * ts + hud_h - cam_y);
                draw_ellipse(px, py, 0.3 * ts, 0.11 * ts, 0.0, Color::new(0.55, 0.7, 0.9, 0.4));
                draw_ellipse(px - 0.08 * ts, py - 0.02 * ts, 0.1 * ts, 0.03 * ts, 0.0, Color::new(0.9, 0.95, 1.0, 0.45));
            }
        }

        // rain splashes: tiny rings pop up on random ground tiles and fade
        if world.raining_now() {
            let t = get_time() as f32;
            let n = if world.storm_now() { 40 } else { 18 };
            for i in 0..n {
                let slot = (t * 3.0) as usize + i * 7;
                let age = (t * 3.0).fract();
                let h = hash(slot, i + 91);
                let (x, y) = (h as f32 % screen_width(), wy + (h >> 12) as f32 % wh);
                draw_circle_lines(x, y, (1.0 + age * 3.0) * scale / 2.0, 1.0, Color::new(0.8, 0.9, 1.0, 0.5 * (1.0 - age)));
            }
        }
        // icicles hang from the house eaves in winter, longer on snowy days (the roofs' snow is in the winter art)
        if world.season() == Season::Winter {
            let (hx, hy) = ((HOUSE.0 - 1) as f32 * ts - cam_x, (HOUSE.1 + 1) as f32 * ts - 48.0 * scale + hud_h - cam_y);
            let len = if world.weather == Weather::Snow { 3.0 } else { 2.0 };
            for k in 0..10 {
                let ix = hx + (3.0 + k as f32 * 4.5).round() * scale;
                draw_rectangle(ix, hy + 26.0 * scale, scale, (len - (k % 2) as f32) * scale, Color::new(0.75, 0.9, 1.0, 0.85));
            }
        }
        // heat wave: a hazy yellow veil with shimmering bands
        if world.heat_wave() && p_day_ok(world.phase()) {
            draw_rectangle(0., wy, screen_width(), wh, Color::new(1.0, 0.85, 0.3, 0.10));
            for i in 0..6 {
                let y = wy + wh * (0.55 + 0.07 * i as f32) + (get_time() as f32 * 1.5 + i as f32).sin() * 3.0;
                draw_rectangle(0., y, screen_width(), 2.0, Color::new(1.0, 0.95, 0.6, 0.12));
            }
        }
        // harvest festival: confetti drifts down all day
        if world.festival_today() {
            let t = get_time() as f32;
            for i in 0..60u32 {
                let h = hash(i as usize, 11);
                let x = (h % 1000) as f32 / 1000.0 * screen_width() + (t * 0.7 + i as f32).sin() * 12.0;
                let y = wy + ((t * (20.0 + (h % 30) as f32) + (h >> 8) as f32 % wh) % wh);
                let c = [Color::new(1.0, 0.4, 0.4, 0.9), Color::new(1.0, 0.85, 0.3, 0.9), Color::new(0.4, 0.8, 1.0, 0.9), Color::new(0.5, 1.0, 0.5, 0.9)][(h >> 4) as usize % 4];
                draw_rectangle(x, y, 3.0, 5.0, c);
            }
        }
        let p = world.phase() as f32;
        // a rainbow arches over the field when the sun returns after rain
        if world.raining_now() { last_rain = world.time; }
        {
            let since = (world.time - last_rain) as f32;
            if world.weather == Weather::Sunny && since < DAY as f32 * 0.3 && world.season() != Season::Winter && darkness(world.phase()) < 0.2 {
                let fade = (1.0 - since / (DAY as f32 * 0.3)).min(1.0) * 0.35;
                let (cx, cy) = (screen_width() * 0.62, wy + wh * 0.7);
                let bands = [(1.0, 0.2, 0.2), (1.0, 0.6, 0.1), (1.0, 0.95, 0.2), (0.3, 0.8, 0.3), (0.3, 0.5, 1.0), (0.6, 0.3, 0.9)];
                for (k, (r, g, b)) in bands.iter().enumerate() {
                    let rad = (180.0 - k as f32 * 6.0) * scale;
                    let c = Color::new(*r, *g, *b, fade);
                    let mut prev = (cx - rad, cy);
                    for j in 1..=24 {
                        let ang = std::f32::consts::PI * (1.0 - j as f32 / 24.0);
                        let pt = (cx + rad * ang.cos(), cy - rad * ang.sin() * 0.8);
                        draw_line(prev.0, prev.1, pt.0, pt.1, 1.6 * scale, c);
                        prev = pt;
                    }
                }
            }
        }

        // slanting sunbeams fall through the morning haze on clear spring to autumn days
        {
            let beam = (1.0 - (p - 0.33).abs() / 0.09).max(0.0);
            if beam > 0.0 && world.weather == Weather::Sunny && world.season() != Season::Winter {
                let t = get_time() as f32;
                for i in 0..4 {
                    let x0 = screen_width() * (0.12 + i as f32 * 0.24) + (t * 0.3 + i as f32).sin() * 12.0;
                    let a = (0.05 + 0.02 * (t * 0.5 + i as f32 * 2.0).sin()) * beam;
                    let w = 34.0 * scale;
                    let (x1, y1) = (x0 + wh * 0.35, wy + wh);
                    draw_triangle(vec2(x0, wy), vec2(x0 + w, wy), vec2(x1 + w * 0.6, y1), Color::new(1.0, 0.95, 0.7, a));
                    draw_triangle(vec2(x0, wy), vec2(x1 + w * 0.6, y1), vec2(x1, y1), Color::new(1.0, 0.95, 0.7, a));
                }
            }
        }


        // low mist hangs over the ground at dawn on cool or damp mornings
        {
            let mist = (1.0 - (p - 0.28).abs() / 0.1).max(0.0);
            if mist > 0.0 && (world.weather != Weather::Sunny || matches!(world.season(), Season::Autumn | Season::Winter)) {
                let t = get_time() as f32;
                for i in 0..6 {
                    let y = wy + wh * (0.45 + i as f32 * 0.09);
                    let off = (t * 6.0 + i as f32 * 140.0) % (screen_width() + 300.0) - 150.0;
                    draw_ellipse(off, y, 260.0, 18.0 * scale, 0.0, Color::new(0.92, 0.94, 1.0, 0.10 * mist));
                }
            }
        }

        // light layer: the day's colour veil over the world only, thinned and warmed around lamps and lit windows
        let dark = darkness(world.phase()) + if world.storm_now() { 0.2 } else { 0.0 };
        let mut veil = day_curve(world.phase());
        if world.storm_now() { veil = [veil[0] * 0.5 + 0.05, veil[1] * 0.5 + 0.06, veil[2] * 0.5 + 0.12, (veil[3] + 0.22).min(0.75)]; }
        else if world.raining_now() { veil[3] = (veil[3] + 0.06).min(0.7); }
        let tf = get_time() as f32;
        let flicker = 1.0 + (tf * 11.0).sin() * 0.025 + (tf * 23.0).sin() * 0.02;
        let lit = lit_windows(&world, sleeping_inside);
        let mut lights: Vec<Light> = lit.iter().map(|&(x, y, _, _, k)| Light { x, y, r: 2.4 * k, k: 0.55 * k }).collect();
        if world.has(Building::Lantern) {
            let (lx, ly) = Building::Lantern.site();
            lights.push(Light { x: lx as f32 + 0.5, y: ly as f32 - 0.2, r: 5.5 * flicker, k: 0.95 });
        }
        // with a lantern built the farmer carries a warm glow through the night
        if world.has(Building::Lantern) && !sleeping_inside { lights.push(Light { x: rx, y: ry - 0.3, r: 3.2, k: 0.8 }); }
        // festival bunting: strings of little flags between the village roofs, lit by lanterns after dark
        if world.festival_today() || world.fishing_festival_today() || world.flower_festival_today() {
            let roofs: Vec<(f32, f32)> = village.iter().filter(|v| v.2 < 2).map(|v| (v.0 as f32 + 1.5, v.1 as f32 - 1.6)).collect();
            let flags = [Color::new(0.9, 0.25, 0.2, 1.0), Color::new(0.95, 0.8, 0.2, 1.0), Color::new(0.3, 0.55, 0.9, 1.0), Color::new(0.35, 0.75, 0.35, 1.0)];
            for w2 in roofs.windows(2) {
                let (a, b) = (w2[0], w2[1]);
                let n = 10;
                for k in 0..n {
                    let at = |f: f32| vec2((a.0 + (b.0 - a.0) * f) * ts - cam_x, (a.1 + (b.1 - a.1) * f + (f * std::f32::consts::PI).sin() * 0.6) * ts + hud_h - cam_y);
                    let (p, q) = (at(k as f32 / n as f32), at((k + 1) as f32 / n as f32));
                    draw_line(p.x, p.y, q.x, q.y, scale * 0.5, Color::new(0.3, 0.2, 0.15, 1.0));
                    let m = (p + q) / 2.0;
                    let sway = (get_time() as f32 * 3.0 + k as f32).sin() * wind * 2.0 * scale;
                    draw_triangle(vec2(m.x - 2.0 * scale, m.y), vec2(m.x + 2.0 * scale, m.y), vec2(m.x + sway, m.y + 4.0 * scale), flags[k % 4]);
                    if k % 2 == 0 && darkness(world.phase()) > 0.2 { lights.push(Light { x: (m.x + cam_x) / ts, y: (m.y - hud_h + cam_y) / ts + 1.0, r: 1.6, k: 0.5 }); }
                }
            }
        }
        draw_light_layer(veil, &lights, (cam_x, cam_y), ts, hud_h, screen_width(), screen_height() - hud_h);

        // storms: now and then lightning lights up the whole view
        if world.storm_now() {
            let (slot, f) = ((get_time() / 4.0) as usize, (get_time() as f32 / 4.0).fract());
            if hash(slot, 7).is_multiple_of(3) && f < 0.1 { draw_rectangle(0., wy, screen_width(), wh, Color::new(0.95, 0.95, 1.0, 0.45 * (1.0 - f * 10.0))); }
        }

        // stars twinkle and a moon rides the night sky on clear nights
        if dark > 0.3 && !world.raining_now() && world.weather != Weather::Snow {
            let t = get_time() as f32;
            let fade = ((dark - 0.3) * 3.0).min(1.0);
            for i in 0..40 {
                let h = hash(i, 55);
                let (x, y) = ((h % 1000) as f32 / 1000.0 * screen_width(), wy + ((h >> 10) % 1000) as f32 / 1000.0 * wh * 0.4);
                let tw = ((t * 1.5 + i as f32).sin() * 0.5 + 0.5) * 0.6 + 0.3;
                draw_rectangle(x, y, scale.max(2.0) * 0.6, scale.max(2.0) * 0.6, Color::new(1.0, 1.0, 0.9, tw * fade));
            }
            // now and then a shooting star streaks across the sky
            let (slot, f) = ((t / 6.0) as usize, (t / 6.0).fract());
            if hash(slot, 91).is_multiple_of(4) && f < 0.12 {
                let h = hash(slot, 92);
                let (sx, sy) = ((h % 700) as f32 / 1000.0 * screen_width() + 0.2 * screen_width() * f * 8.0, wy + ((h >> 8) % 300) as f32 / 1000.0 * wh + 90.0 * f * 8.0);
                for k in 0..6 { draw_rectangle(sx - k as f32 * 7.0, sy - k as f32 * 3.5, 3.0, 3.0, Color::new(1.0, 1.0, 0.9, (1.0 - k as f32 / 6.0) * (1.0 - f / 0.12) * fade)); }
            }
            let mx = screen_width() * (0.15 + 0.7 * ((world.phase() as f32 + 0.2) % 1.0 / 0.4).min(1.0));
            draw_circle(mx, wy + wh * 0.12, 5.0 * scale, Color::new(0.95, 0.95, 0.8, 0.85 * fade));
            draw_circle(mx + 2.0 * scale, wy + wh * 0.12 - scale, 4.5 * scale, Color::new(0.02, 0.03, 0.12, 0.9 * fade));
        }

        // autumn leaves drift down on the wind
        if world.season() == Season::Autumn && !world.raining_now() {
            let t = get_time() as f32;
            for i in 0..24 {
                let h = hash(i, 123) as f32;
                let y = wy + (t * (18.0 + h % 13.0) + h) % wh;
                let x = (h * 0.31 + t * (4.0 + wind * 40.0) + (t * 1.7 + h).sin() * 14.0).rem_euclid(screen_width());
                let c = if i % 3 == 0 { Color::new(0.8, 0.3, 0.1, 0.9) } else { Color::new(0.9, 0.6, 0.15, 0.9) };
                draw_rectangle(x, y, 1.5 * scale, 1.0 * scale, c);
            }
        }

        // spring petals drift on the breeze, summer butterflies flutter over the field by day
        if dark < 0.2 && !world.raining_now() {
            let t = get_time() as f32;
            match world.season() {
                Season::Spring => for i in 0..20 {
                    let h = hash(i, 211) as f32;
                    let y = wy + (t * (14.0 + h % 9.0) + h) % wh;
                    let x = (h * 0.29 + t * 20.0 + (t * 1.3 + h).sin() * 10.0).rem_euclid(screen_width());
                    draw_rectangle(x, y, 1.2 * scale, 1.2 * scale, Color::new(1.0, 0.75, 0.85, 0.9));
                },
                Season::Summer => for i in 0..5 {
                    let h = hash(i, 307) as f32;
                    let x = (FIELD_ANCHOR.0 * ts - cam_x) + ((t * 0.4 + h).sin() * 4.0 + (h % 5.0) - 2.0) * ts;
                    let y = (FIELD_ANCHOR.1 * ts + hud_h - cam_y) + ((t * 0.6 + h * 0.7).cos() * 2.5) * ts + (t * 7.0 + h).sin() * 2.0 * scale;
                    let wing = if (t * 9.0 + h) % 2.0 < 1.0 { 1.6 } else { 0.8 } * scale;
                    draw_rectangle(x - wing, y, wing, scale, Color::new(1.0, 0.85, 0.3, 0.95));
                    draw_rectangle(x, y, wing, scale, Color::new(1.0, 0.85, 0.3, 0.95));
                },
                _ => {}
            }
        }

        // ripples spread over the pond; rain makes many, a calm day a few
        {
            let t = get_time() as f32;
            let n = if world.raining_now() { 7 } else { 3 };
            let (px0, py0, pw, ph) = POND;
            for i in 0..n {
                let h = hash(i, 419) as f32;
                let age = (t * 0.5 + h * 0.13).fract();
                let cx = (px0 as f32 + (h % 100.0) / 100.0 * pw as f32) * ts - cam_x;
                let cy = (py0 as f32 + (h * 0.7 % 100.0) / 100.0 * ph as f32) * ts + hud_h - cam_y;
                if world.season() == Season::Winter { break; } // frozen
                draw_circle_lines(cx, cy, age * 0.45 * ts, scale * 0.6, Color::new(0.85, 0.95, 1.0, 0.7 * (1.0 - age)));
            }
        }

        // lily pads float on the pond from spring to autumn; now and then a fish leaps
        if world.season() != Season::Winter {
            let t = get_time() as f32;
            let (px0, py0, pw, ph) = POND;
            let at = |fx: f32, fy: f32| ((px0 as f32 + fx * pw as f32) * ts - cam_x, (py0 as f32 + fy * ph as f32) * ts + hud_h - cam_y);
            for i in 0..5 {
                let h = hash(i, 733) as f32;
                let (cx, cy) = at((h % 90.0) / 100.0 + 0.05, (h * 0.37 % 80.0) / 100.0 + 0.1);
                let bob = (t * 0.8 + h).sin() * 0.4 * scale;
                draw_ellipse(cx, cy + bob, 0.16 * ts, 0.09 * ts, 0.0, Color::new(0.2, 0.55, 0.25, 0.95));
                if i % 2 == 0 && world.season() == Season::Summer { draw_circle(cx + 0.04 * ts, cy + bob - scale, scale * 1.2, Color::new(1.0, 0.7, 0.8, 1.0)); }
            }
            let leap = (t / 9.0).fract() * 9.0 / 0.9; // 0..1 during the first 0.9 s of every 9 s cycle
            if leap < 1.0 && dark < 0.5 {
                let cyc = (t / 9.0) as u32;
                let h = hash(cyc as usize, 911) as f32;
                let (cx, cy) = at((h % 70.0) / 100.0 + 0.15, (h * 0.31 % 60.0) / 100.0 + 0.2);
                let rise = (leap * std::f32::consts::PI).sin();
                draw_ellipse(cx + (leap - 0.5) * 0.5 * ts, cy - rise * 0.5 * ts, 0.1 * ts, 0.045 * ts, 0.0, Color::new(0.8, 0.85, 0.9, 1.0));
                if !(0.15..=0.85).contains(&leap) { draw_circle_lines(cx + (leap - 0.5) * 0.5 * ts, cy, 0.18 * ts, scale * 0.6, Color::new(0.85, 0.95, 1.0, 0.8)); }
            }
        }

        // dark fish shadows glide slowly under the pond surface by day (not under winter ice)
        if world.season() != Season::Winter && dark < 0.4 {
            let t = get_time() as f32;
            let (px0, py0, pw, ph) = POND;
            for i in 0..3 {
                let h = hash(i, 389) as f32;
                let u = (t * (0.03 + i as f32 * 0.01) + h * 0.01).fract(); // 0..1 across the pond
                let cx = (px0 as f32 + (0.1 + 0.8 * u) * pw as f32) * ts - cam_x;
                let cy = (py0 as f32 + (0.25 + (h % 50.0) / 100.0 + (t * 0.5 + h).sin() * 0.04) * ph as f32) * ts + hud_h - cam_y;
                draw_ellipse(cx, cy, 0.14 * ts, 0.05 * ts, 0.0, Color::new(0.02, 0.1, 0.2, 0.28));
                draw_triangle(vec2(cx - 0.12 * ts, cy), vec2(cx - 0.2 * ts, cy - 0.04 * ts), vec2(cx - 0.2 * ts, cy + 0.04 * ts), Color::new(0.02, 0.1, 0.2, 0.28));
            }
        }

        // on clear nights the moon glitters in short silver dashes on the open water
        if dark > 0.3 && world.weather == Weather::Sunny && world.season() != Season::Winter {
            let t = get_time() as f32;
            let fade = ((dark - 0.3) * 3.0).min(1.0);
            let (px0, py0, pw, ph) = POND;
            for i in 0..9 {
                let h = hash(i, 617) as f32;
                let tw = ((t * 1.3 + h).sin() * 0.5 + 0.5).powi(3);
                let cx = (px0 as f32 + (h % 90.0) / 100.0 * pw as f32 + 0.05 * pw as f32) * ts - cam_x;
                let cy = (py0 as f32 + (h * 0.43 % 80.0) / 100.0 * ph as f32 + 0.1 * ph as f32) * ts + hud_h - cam_y;
                draw_rectangle(cx, cy, scale * 3.0, scale * 0.7, Color::new(0.9, 0.95, 1.0, 0.7 * tw * fade));
            }
        }

        // a few birds cross the sky on clear days
        if dark < 0.2 && world.weather == Weather::Sunny {
            let t = get_time() as f32;
            for i in 0..3 {
                let h = hash(i, 523) as f32;
                let x = (t * (30.0 + h % 17.0) + h * 3.0) % (screen_width() + 80.0) - 40.0;
                let y = hud_h + 30.0 + (h % 60.0) + (t * 0.8 + h).sin() * 6.0;
                let flap = (t * 8.0 + h).sin() * 2.5 * scale;
                let c = Color::new(0.1, 0.1, 0.12, 0.8);
                draw_line(x - 4.0 * scale, y + flap, x, y, scale * 0.7, c);
                draw_line(x, y, x + 4.0 * scale, y + flap, scale * 0.7, c);
            }
        }

        // bees circle the hive by day
        if world.has(Building::Beehive) && dark < 0.2 && world.season() != Season::Winter {
            let (bx0, by0) = Building::Beehive.site();
            let (cx, cy) = ((bx0 as f32 + 0.5) * ts - cam_x, (by0 as f32 + 0.4) * ts + hud_h - cam_y);
            let t = get_time() as f32;
            for i in 0..4 {
                let ph = t * (2.0 + i as f32 * 0.7) + i as f32 * 1.9;
                draw_rectangle(cx + ph.cos() * ts * 0.7, cy + (ph * 1.3).sin() * ts * 0.4, scale, scale, Color::new(0.1, 0.07, 0.05, 1.0));
            }
        }

        // in winter the farmer's breath puffs up in little clouds, now and then
        if world.season() == Season::Winter && !sleeping_inside {
            let t = get_time() as f32;
            for k in 0..3 {
                let age = (t * 0.8 + k as f32 / 3.0).fract();
                let (px, py) = (fx + ts * 0.55 + age * ts * 0.4, fy + ts * 0.25 - age * ts * 0.35);
                draw_circle(px, py, scale * (0.6 + age), Color::new(1.0, 1.0, 1.0, 0.45 * (1.0 - age)));
            }
        }
        // dew sparkles on the grass in the cool light of early morning
        if (0.2..0.4).contains(&world.phase()) && world.weather == Weather::Sunny && world.season() != Season::Winter {
            let t = get_time() as f32;
            for i in 0..18 {
                let h = hash(i, 53) as f32;
                let blink = ((t * 1.5 + h).sin() * 0.5 + 0.5).powi(6);
                let (x, y) = (h.rem_euclid(screen_width()), wy + (h * 0.61).rem_euclid(wh));
                draw_rectangle(x, y, scale * 0.8, scale * 0.8, Color::new(1.0, 1.0, 0.9, 0.8 * blink));
            }
        }
        // until a scarecrow stands, two crows hop and peck around the field in the morning
        if world.day() >= CROW_DAY && !world.has(Building::Scarecrow) && (0.22..0.5).contains(&world.phase()) && !world.raining_now() {
            let t = get_time() as f32;
            let ink = Color::new(0.07, 0.07, 0.1, 1.0);
            for i in 0..2 {
                let h = hash(i, 271) as f32;
                let hop = (t * 1.6 + h).sin().max(0.0) * 0.12; // little hops between pecks
                let (gx, gy) = (FIELD_ANCHOR.0 + (h % 5.0) - 2.0 + (t * 0.15 + h).sin() * 0.8, FIELD_ANCHOR.1 + (h * 0.3 % 3.0) - 1.0);
                let (cx, cy) = (gx * ts - cam_x, gy * ts + hud_h - cam_y - hop * ts);
                draw_ellipse(cx, cy, 0.14 * ts, 0.09 * ts, 0.0, ink);
                draw_circle(cx + 0.12 * ts, cy - 0.06 * ts, 0.06 * ts, ink);
                draw_rectangle(cx + 0.17 * ts, cy - 0.06 * ts, 0.07 * ts, scale * 0.8, Color::new(0.9, 0.7, 0.2, 1.0));
            }
        }
        // yellow pollen motes rise from the flower beds on warm, dry days
        if world.agent.beds > 0 && dark < 0.2 && matches!(world.season(), Season::Spring | Season::Summer) && !world.raining_now() {
            let t = get_time() as f32;
            for i in 0..world.agent.beds.min(8) {
                let (bx, by) = bed_site(i);
                let age = (t * 0.3 + hash(i as usize, 41) as f32 * 0.07).fract();
                let (px, py) = ((bx as f32 + 0.5 + (age * 7.0 + i as f32).sin() * 0.25) * ts - cam_x, (by as f32 + 0.4 - age * 0.9) * ts + hud_h - cam_y);
                draw_rectangle(px, py, scale, scale, Color::new(1.0, 0.9, 0.3, 0.8 * (1.0 - age)));
            }
        }
        // on trader days a little covered cart stands beside the market stall
        if world.trader_today() && world.has(Building::Market) && !world.is_night() {
            let (mx, my) = Building::Market.site();
            let (cx0, cy0) = ((mx as f32 + 2.2) * ts - cam_x, (my as f32 + 0.4) * ts + hud_h - cam_y);
            draw_rectangle(cx0, cy0, ts * 0.9, ts * 0.35, Color::new(0.45, 0.28, 0.12, 1.0));
            draw_rectangle(cx0 + ts * 0.05, cy0 - ts * 0.3, ts * 0.8, ts * 0.3, Color::new(0.9, 0.85, 0.7, 1.0));
            draw_circle(cx0 + ts * 0.2, cy0 + ts * 0.38, ts * 0.12, Color::new(0.2, 0.12, 0.05, 1.0));
            draw_circle(cx0 + ts * 0.7, cy0 + ts * 0.38, ts * 0.12, Color::new(0.2, 0.12, 0.05, 1.0));
        }
        // bats flutter across the sky at dusk and dawn on mild evenings
        let ph = world.phase();
        if ((0.76..0.88).contains(&ph) || (0.12..0.22).contains(&ph)) && world.season() != Season::Winter && !world.raining_now() {
            let t = get_time() as f32;
            for i in 0..3 {
                let h = hash(i, 29) as f32;
                let x = (t * (30.0 + h % 20.0) + h * 7.0).rem_euclid(screen_width() + 40.0) - 20.0;
                let y = wy + wh * 0.25 + (h % 50.0) + (t * 3.0 + h).sin() * 14.0;
                let flap = (t * 14.0 + h).sin() * 2.0 * scale / 2.0;
                let c = Color::new(0.08, 0.06, 0.12, 0.9);
                draw_circle(x, y, scale * 0.8, c);
                draw_triangle(vec2(x - 1.0, y), vec2(x - 5.0 * scale / 2.0, y - flap), vec2(x - 2.0, y + 2.0), c);
                draw_triangle(vec2(x + 1.0, y), vec2(x + 5.0 * scale / 2.0, y - flap), vec2(x + 2.0, y + 2.0), c);
            }
        }
        // an owl perches on the market roof on calm nights and blinks now and then
        if dark > 0.4 && !world.raining_now() && world.has(Building::Market) {
            let (mx, my) = Building::Market.site();
            let (ox, oy) = ((mx as f32 + 1.4) * ts - cam_x, (my + 1) as f32 * ts - 29.0 * scale + hud_h - cam_y);
            let t = get_time() as f32;
            let blink = (t * 0.4).fract() < 0.04;
            draw_rectangle(ox, oy - 3.0 * scale, 3.0 * scale, 4.0 * scale, Color::new(0.45, 0.35, 0.25, 1.0));
            draw_rectangle(ox, oy - 4.0 * scale, scale, scale, Color::new(0.45, 0.35, 0.25, 1.0));
            draw_rectangle(ox + 2.0 * scale, oy - 4.0 * scale, scale, scale, Color::new(0.45, 0.35, 0.25, 1.0));
            if !blink {
                draw_rectangle(ox, oy - 3.0 * scale, scale, scale, Color::new(1.0, 0.9, 0.3, 1.0));
                draw_rectangle(ox + 2.0 * scale, oy - 3.0 * scale, scale, scale, Color::new(1.0, 0.9, 0.3, 1.0));
            }
        }
        // a moth circles the lantern flame at night
        if dark > 0.3 && world.has(Building::Lantern) && !world.raining_now() {
            let t = get_time() as f32;
            let (lx, ly) = Building::Lantern.site();
            let (cx, cy) = ((lx as f32 + 0.5) * ts - cam_x, (ly + 1) as f32 * ts - 21.0 * scale + hud_h - cam_y);
            let a = t * 2.6;
            let r = ts * (0.35 + 0.1 * (t * 0.7).sin());
            let (mx, my) = (cx + a.cos() * r, cy + a.sin() * r * 0.6);
            let flap = (t * 30.0).sin().abs() * scale;
            let c = Color::new(0.9, 0.85, 0.7, 0.9);
            draw_rectangle(mx - scale * 0.5, my - scale * 0.5, scale, scale, c);
            draw_rectangle(mx - scale * 1.5, my - flap, scale, scale, c);
            draw_rectangle(mx + scale * 0.5, my - flap, scale, scale, c);
        }
        // frogs sit on the pond bank on warm rainy days and hop now and then
        if world.weather == Weather::Rain && matches!(world.season(), Season::Spring | Season::Summer) {
            let t = get_time() as f32;
            let (px0, py0, _, ph) = POND;
            for i in 0..3 {
                let h = hash(i, 517) as f32;
                let hop = ((t * 0.5 + h).fract() * 3.0).min(1.0);
                let up = (hop * std::f32::consts::PI).sin() * 0.25 * ts * if hop < 1.0 { 1.0 } else { 0.0 };
                let x = (px0 as f32 + 0.4 + (h % 5.0)) * ts - cam_x;
                let y = (py0 + ph) as f32 * ts + hud_h - cam_y - scale - up;
                let g = Color::new(0.25, 0.65, 0.25, 1.0);
                draw_rectangle(x, y, scale * 3.0, scale * 2.0, g);
                draw_rectangle(x, y - scale, scale, scale, g);
                draw_rectangle(x + scale * 2.0, y - scale, scale, scale, g);
            }
        }
        // sun glints sparkle on the snow on clear winter days
        if world.season() == Season::Winter && world.weather == Weather::Sunny && dark < 0.3 {
            let t = get_time() as f32;
            for i in 0..16 {
                let h = hash(i, 613) as f32;
                let tw = ((t * 1.5 + h).sin() * 0.5 + 0.5).powi(6);
                let x = (h * 0.37).rem_euclid(screen_width());
                let y = wy + (h * 0.21).rem_euclid(wh);
                draw_rectangle(x, y, scale, scale, Color::new(1.0, 1.0, 1.0, 0.9 * tw));
            }
        }
        // windfall: a few apples lie in the grass under every bearing apple tree in autumn
        if world.season() == Season::Autumn {
            for i in 0..12u32 {
                let (ox, oy) = orchard_site(i);
                if !matches!(world.tile(ox, oy), Tile::Apple { .. }) { continue; }
                let h = hash(ox, oy);
                for k in 0..2u32 {
                    let hk = h.wrapping_add(k * 7919);
                    let x = (ox as f32 + 0.15 + (hk % 7) as f32 / 10.0) * ts - cam_x;
                    let y = (oy as f32 + 0.8 + (hk / 7 % 2) as f32 / 10.0) * ts + hud_h - cam_y;
                    draw_circle(x, y, scale * 1.1, Color::new(0.8, 0.15, 0.1, 1.0));
                    draw_rectangle(x - scale * 0.2, y - scale * 1.6, scale * 0.4, scale * 0.6, Color::new(0.3, 0.2, 0.1, 1.0));
                }
            }
        }
        // wind streaks sweep across the screen during storms
        if world.storm_now() {
            let t = get_time() as f32;
            for i in 0..10 {
                let h = hash(i, 271) as f32;
                let x = ((t * 420.0 + h * 13.0) % (screen_width() + 160.0)) - 80.0;
                let y = wy + (h * 0.173 + (t * 0.5 + h).sin() * 6.0).rem_euclid(wh);
                draw_line(x, y, x + 36.0 * scale / 2.0, y - 2.0, scale * 0.5, Color::new(1.0, 1.0, 1.0, 0.18));
            }
        }
        // a small bird perches on the scarecrow's arm on calm days once it stands
        if world.has(Building::Scarecrow) && !world.raining_now() && dark < 0.4 && (get_time() / 20.0).fract() < 0.6 {
            let (sx, sy) = Building::Scarecrow.site();
            let hop = if (get_time() * 0.7).fract() < 0.05 { scale } else { 0.0 };
            let (bx, by) = ((sx as f32 + 0.12) * ts - cam_x, (sy as f32 + 0.3) * ts + hud_h - cam_y - hop);
            draw_rectangle(bx, by, scale * 2.0, scale * 1.5, Color::new(0.55, 0.4, 0.3, 1.0));
            draw_rectangle(bx - scale, by - scale * 0.5, scale * 1.2, scale, Color::new(0.55, 0.4, 0.3, 1.0));
            draw_rectangle(bx - scale * 1.4, by - scale * 0.2, scale * 0.5, scale * 0.4, Color::new(0.95, 0.7, 0.2, 1.0));
        }
        // red-capped mushrooms sprout beside the trees on damp autumn grass
        if world.season() == Season::Autumn && world.weather != Weather::Sunny {
            let (c0, c1) = (((cam_x / ts) as usize).saturating_sub(1), ((cam_x + screen_width()) / ts) as usize + 1);
            let (r0, r1) = (((cam_y / ts) as usize).saturating_sub(1), ((cam_y + wh) / ts) as usize + 1);
            for ty in r0..r1.min(MAP_H) {
                for tx in c0..c1.min(MAP_W) {
                    if world.tile(tx, ty) != Tile::Tree || !hash(tx, ty).is_multiple_of(3) { continue; }
                    let (x, y) = ((tx as f32 + 0.75) * ts - cam_x, (ty as f32 + 0.95) * ts + hud_h - cam_y);
                    draw_rectangle(x, y - scale, scale, scale, Color::new(0.9, 0.85, 0.75, 1.0));
                    draw_rectangle(x - scale * 0.5, y - scale * 2.0, scale * 2.0, scale, Color::new(0.85, 0.2, 0.15, 1.0));
                }
            }
        }
        // summer: dandelion fluff drifts on the breeze by day
        if world.season() == Season::Summer && dark < 0.3 && !world.raining_now() {
            let t = get_time() as f32;
            for i in 0..8 {
                let h = hash(i, 313) as f32;
                let x = ((t * 18.0 + h * 7.0) % (screen_width() + 40.0)) - 20.0;
                let y = wy + (h * 0.11 + (t * 0.8 + h).sin() * 8.0 + t * 3.0).rem_euclid(wh);
                draw_circle(x, y, scale * 0.6, Color::new(1.0, 1.0, 0.95, 0.7));
                draw_line(x, y, x - scale * 1.5, y + scale, scale * 0.3, Color::new(1.0, 1.0, 1.0, 0.3));
            }
        }
        // winter: the farmer's breath puffs rise and fade in the cold
        if world.season() == Season::Winter && !matches!(world.agent.task, Some(Task { act: Act::Sleep, .. })) {
            let t = get_time() as f32;
            for k in 0..3 {
                let age = (t * 0.7 + k as f32 / 3.0).fract();
                let (bx, by) = (rx * ts - cam_x + ts * 0.25 + age * 6.0 * scale, ry * ts - ts * 0.55 + hud_h - cam_y - age * 8.0 * scale);
                draw_circle(bx, by, scale * (0.8 + age * 1.6), Color::new(1.0, 1.0, 1.0, 0.35 * (1.0 - age)));
            }
        }
        // dusk: a few bats flit across the sky on warm evenings
        if dark > 0.2 && dark < 0.7 && matches!(world.season(), Season::Summer | Season::Autumn) && world.weather == Weather::Sunny {
            let t = get_time() as f32;
            for i in 0..4 {
                let h = hash(i, 419) as f32;
                let x = ((t * 55.0 + h * 11.0) % (screen_width() + 80.0)) - 40.0;
                let y = wy + wh * 0.25 + (t * 3.0 + h).sin() * 14.0 + (h % 40.0);
                let flap = if (t * 14.0 + h).sin() > 0.0 { scale } else { -scale };
                let c = Color::new(0.08, 0.06, 0.1, 0.9);
                draw_rectangle(x - scale * 0.5, y, scale, scale, c);
                draw_line(x, y, x - scale * 2.5, y - flap, scale * 0.7, c);
                draw_line(x, y, x + scale * 2.5, y - flap, scale * 0.7, c);
            }
        }
        // autumn: a V of geese crosses the sky now and then by day
        if world.season() == Season::Autumn && dark < 0.3 && world.weather == Weather::Sunny {
            let t = get_time() as f32;
            let cyc = (t / 45.0).fract();
            if cyc < 0.5 {
                let hx = cyc * 2.0 * (screen_width() + 200.0) - 100.0;
                for i in 0..7i32 {
                    let k = (i + 1) / 2;
                    let side = if i % 2 == 0 { 1.0 } else { -1.0 };
                    let (x, y) = (hx - k as f32 * 9.0 * scale, wy + wh * 0.18 + k as f32 * 4.0 * scale * side);
                    let flap = if (t * 6.0 + i as f32).sin() > 0.0 { scale } else { -scale * 0.5 };
                    let c = Color::new(0.25, 0.22, 0.2, 0.85);
                    draw_line(x, y, x - scale * 2.0, y - flap, scale * 0.6, c);
                    draw_line(x, y, x - scale * 2.0, y + flap, scale * 0.6, c);
                }
            }
        }
        // an owl sits on the house roof on clear nights and blinks now and then
        if dark > 0.6 && world.weather == Weather::Sunny {
            let (ox, oy) = ((HOUSE.0 as f32 + 0.15) * ts - cam_x, HOUSE.1 as f32 * ts + hud_h - cam_y + scale * 1.5);
            let body = Color::new(0.45, 0.33, 0.22, 1.0);
            draw_rectangle(ox, oy, scale * 3.0, scale * 4.0, body);
            draw_rectangle(ox + scale * 0.4, oy + scale * 0.7, scale * 2.2, scale * 1.0, Color::new(0.8, 0.7, 0.5, 1.0));
            let blink = (get_time() * 0.5).fract() < 0.06;
            let eye = Color::new(1.0, 0.9, 0.3, 1.0);
            if !blink {
                draw_rectangle(ox + scale * 0.5, oy + scale * 0.9, scale * 0.8, scale * 0.8, eye);
                draw_rectangle(ox + scale * 1.8, oy + scale * 0.9, scale * 0.8, scale * 0.8, eye);
            }
        }
        // fireflies drift over the grass on warm nights
        if dark > 0.25 && matches!(world.season(), Season::Spring | Season::Summer) && world.weather != Weather::Rain {
            let t = get_time() as f32;
            for i in 0..14 {
                let h = hash(i, 91) as f32;
                let x = (h * 0.013 + (t * 0.15 + h).sin() * 40.0).rem_euclid(screen_width());
                let y = wy + (h * 0.007 + (t * 0.11 + h * 0.3).cos() * 30.0).rem_euclid(wh);
                let blink = ((t * 2.0 + h).sin() * 0.5 + 0.5).powi(2);
                draw_circle(x, y, 1.5 * scale / 2.0, Color::new(0.9, 1.0, 0.4, 0.8 * blink));
            }
        }

        // lit windows and a soft bloom around the lamps at night
        if dark > 0.05 {
            let glass = Color::new(1.0, 0.85, 0.45, (dark * 2.2).min(0.95));
            for &(_, _, (x, y), (w, h), _) in &lit { draw_rectangle(x * ts - cam_x, y * ts + hud_h - cam_y, w * ts, h * ts, glass); }
            if world.has(Building::Lantern) {
                let (lx, ly) = Building::Lantern.site();
                let (cx, cy) = ((lx as f32 + 0.5) * ts - cam_x, (ly + 1) as f32 * ts - 21.0 * scale + hud_h - cam_y);
                for i in 0..4 { draw_circle(cx, cy, ts * (0.9 - i as f32 * 0.2) * flicker, Color::new(1.0, 0.85, 0.45, dark * 0.16)); }
            }
        }

        // on tour the view gets cinema bars
        if tour {
            let bar = (screen_height() - hud_h) * 0.06;
            draw_rectangle(0., hud_h, screen_width(), bar, BLACK);
            draw_rectangle(0., screen_height() - bar, screen_width(), bar, BLACK);
        }

        // intent bubble
        let intent = a.task.map(|t| t.act.label()).unwrap_or("Düşünüyor");
        let label = if sleeping_inside { "Zzz..." } else { intent };
        let (bx, by) = if sleeping_inside {
            ((HOUSE.0 as f32 + 0.5) * ts - cam_x, HOUSE.1 as f32 * ts + hud_h + 8. - cam_y)
        } else { (fx + ts * 0.5, fy) };
        let tw = measure_text(label, None, 18, 1.0).width;
        draw_rectangle(bx - tw / 2. - 4., by - 18., tw + 8., 18., Color::new(1., 1., 1., 0.85));
        draw_text(label, bx - tw / 2., by - 4., 18., BLACK);

        let active = [!paused && speed == 1., !paused && speed == 4., !paused && speed == 16., !paused && speed == 64., paused, show_diary, fullscreen];
        let icon = |i: usize, x: f32, y: f32, size: f32| {
            draw_texture_ex(&art.atlas[1], x, y, WHITE, DrawTextureParams { source: Some(art.rects[S_LIFE + sprites_life::ICON + i]), dest_size: Some(vec2(size, size)), ..Default::default() });
        };
        if hud_slide > 0.0 { draw_hud(&world, speed, paused, active, ui, HUD_H * (1.0 - hud_slide), &icon); }
        draw_hud_tab(tab, hud_open);
        // a banner fades in and out over the world at the start of every day
        if banner.0 != world.day() { banner = (world.day(), get_time()); }
        let shown = (get_time() - banner.1) as f32;
        if shown < 3.0 && speed <= 4.0 {
            let alpha = (shown.min(3.0 - shown) * 2.0).clamp(0.0, 1.0);
            let text = format!("Yıl {}  Gün {} - {}", world.year(), world.day(), world.season().label());
            let size = if screen_width() >= 768.0 { 48.0 } else { 24.0 }; // only pre-warmed font sizes
            let dims = measure_text(&text, None, size as u16, 1.0);
            let (bx, by) = ((screen_width() - dims.width) / 2.0, hud_h + (screen_height() - hud_h) * 0.3);
            draw_text(&text, bx + 2.0, by + 2.0, size, Color::new(0.0, 0.0, 0.0, alpha * 0.6));
            draw_text(&text, bx, by, size, Color::new(1.0, 0.95, 0.75, alpha));
            // a new year also says how the last one went
            if let Some(sum) = &world.year_summary {
                let small = if screen_width() >= 768.0 { 24.0 } else { 16.0 };
                let d = measure_text(sum, None, small as u16, 1.0);
                let (sx, sy) = ((screen_width() - d.width) / 2.0, by + size * 0.9);
                draw_text(sum, sx + 1.0, sy + 1.0, small, Color::new(0.0, 0.0, 0.0, alpha * 0.6));
                draw_text(sum, sx, sy, small, Color::new(1.0, 0.95, 0.75, alpha));
            }
        }

        if show_diary {
            let (x, y, w, h) = (40., hud_h + 20., screen_width() - 80., screen_height() - hud_h - 40.);
            draw_rectangle(x, y, w, h, Color::from_rgba(245, 232, 200, 240));
            draw_rectangle_lines(x, y, w, h, 3., Color::from_rgba(120, 80, 50, 255));
            draw_text("Çiftçinin Günlüğü", x + 16., y + 30., 26., Color::from_rgba(90, 50, 30, 255));
            let lines = ((h - 60.) / 22.) as usize;
            let start = world.diary.len().saturating_sub(lines);
            if world.diary.is_empty() { draw_text("Henüz bir şey yazmadı. İlk günün sonunu bekle.", x + 16., y + 64., 18., DARKGRAY); }
            for (i, d) in world.diary[start..].iter().enumerate() {
                draw_text(d, x + 16., y + 64. + i as f32 * 22., 18., Color::from_rgba(60, 40, 30, 255));
            }
        }

        // Telemetry for offline review: daily stats row, event log, and a noon screenshot.
        if let Some(row) = world.report.take() {
            if platform::FILES { append(&stats_path, &row); }
            if feedback::available() && feedback::consent() == 1 { feedback::send(&row); }
        }
        if !world.new_events.is_empty() {
            let lines = std::mem::take(&mut world.new_events).join("
");
            if platform::FILES { append(&format!("{LOG_DIR}/events.log"), &lines); }
        }
        // screenshots need a disk; the web build has none
        if platform::FILES && !guest && world.phase() > 0.5 && world.day() != shot_day && !show_diary {
            shot_day = world.day();
            get_screen_data().export_png(&format!("{LOG_DIR}/shots/day_{:04}.png", shot_day));
            if shot_day > KEEP_SHOTS {
                let _ = std::fs::remove_file(format!("{LOG_DIR}/shots/day_{:04}.png", shot_day - KEEP_SHOTS));
            }
        }

        // first visit on the web: ask once whether anonymous daily summaries may be sent
        if feedback::available() && feedback::consent() == 0 {
            draw_rectangle(0., 0., screen_width(), screen_height(), Color::new(0., 0., 0., 0.75));
            let (cx, cy) = (screen_width() / 2., screen_height() / 2.);
            for (i, l) in ["Geliştirmeye yardım etmek ister misin?", "Her oyun günü sonunda anonim bir sayı satırı gönderilir", "(zaman dağılımı, tokluk, bayılma). Kişisel veri yok.", "", "[E] Evet, gönder      [H] Hayır"].iter().enumerate() {
                let w = measure_text(l, None, 28, 1.0).width;
                draw_text(l, cx - w / 2., cy - 60. + i as f32 * 34., 28., WHITE);
            }
            // a tap on the left half means yes, on the right half no
            let tap = is_mouse_button_pressed(MouseButton::Left).then(|| mouse_position().0 < cx);
            if is_key_pressed(KeyCode::E) || tap == Some(true) { feedback::set_consent(1); }
            if is_key_pressed(KeyCode::H) || tap == Some(false) { feedback::set_consent(2); }
        } else if welcome {
            draw_rectangle(0., 0., screen_width(), screen_height(), Color::new(0., 0., 0., 0.7));
            let size = if screen_width() >= 900. { 28. } else { 16. };
            let lines = ["Cozy Farm", "", "Bu çiftçi kendi kendine yaşar: eker, balık tutar, ev yapar.",
                "Sen sadece izle. Üst paneldeki puanlar neden o işi seçtiğini gösterir.", "",
                "1x-64x: hız    Durdur    Günlük: çiftçinin günlüğü", "Çiftlik her gün kendiliğinden kaydedilir.", "",
                "Başlamak için dokun ya da bir tuşa bas"];
            for (i, l) in lines.iter().enumerate() {
                let s = if i == 0 { size + 20. } else { size };
                let w = measure_text(l, None, s as u16, 1.0).width;
                draw_text(l, (screen_width() - w) / 2., screen_height() * 0.3 + i as f32 * size * 1.3, s, if i == 0 { GOLD } else { WHITE });
            }
        }
        next_frame().await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Atlas indices in main.rs must point at real sprites, and none may be left unused at the end.
    #[test]
    fn atlas_indices_match_the_sheet() {
        let sheet = sprites::sheet();
        assert_eq!(S_BARN, S_DECOR + DECOR.len());
        assert_eq!(sheet.len(), S_SWAY + (SWAY_APPLE + 2) * sprites_gen::SWAYS.len(), "the sway frames must be the last sprites");
        for i in [S_GRASS, S_POTATO, S_WATER + 1, S_HOUSE_UP + 2, S_PATH, S_DOG, S_APPLE_RIPE, S_WINDMILL_B] {
            assert!(i < sheet.len());
        }
    }

    /// At dusk villagers never blink out on the road: each walks home and fades out through their own cottage door.
    #[test]
    fn villagers_walk_home_at_dusk_and_go_in_at_their_door() {
        for seed in [7u32, 1, 42] {
            let homes: Vec<_> = sim::terrain::village_spots(seed).into_iter().filter(|v| v.2 < 2).collect();
            for i in 0..sprites_life::VILLAGER_LOOKS + 1 {
                let mut v = Villager::new(seed, i);
                let door = (homes[i % homes.len()].0 as f32 + 1.5, homes[i % homes.len()].1 as f32 + 1.2);
                assert!((v.route[0].0 - door.0).abs() < 0.01 && (v.route[0].1 - door.1).abs() < 0.01);
                // try dusk falling at every point of the villager's day
                let cycle = v.cycle();
                let mut t = 0.0;
                while t < cycle {
                    v.s = t;
                    let mut last = v.at(0.0);
                    for _ in 0..20_000 {
                        v.advance(0.05, true);
                        let now = v.at(0.0);
                        if let (Some(a), None) = (last, now) {
                            // gone only at the door, already faded
                            assert!((a.0 - door.0).hypot(a.1 - door.1) < 0.2 && a.5 < 0.2, "seed {seed} villager {i} vanished at {:?}", (a.0, a.1));
                        }
                        if let (Some(a), Some(b)) = (last, now) { assert!((a.0 - b.0).hypot(a.1 - b.1) < 0.2, "jumped"); }
                        last = now;
                    }
                    assert!(v.at(0.0).is_none(), "seed {seed} villager {i} still out at night: s {} walk {} total {} start {t}", v.s, v.walk(), v.total);
                    t += 3.7;
                }
            }
        }
    }

    /// Every tile kind has a minimap colour that is opaque.
    #[test]
    fn top_scores_match_a_stable_sort() {
        let v: Vec<(Act, f32)> = ALL_ACTS.iter().enumerate().map(|(i, &a)| (a, ((i * 7) % 5) as f32 * 0.1)).collect();
        let mut sorted: Vec<&(Act, f32)> = v.iter().collect();
        sorted.sort_by(|x, y| y.1.total_cmp(&x.1));
        let got: Vec<_> = top_scores(&v).iter().flatten().map(|e| e.0).collect();
        let want: Vec<_> = sorted.iter().take(4).map(|e| e.0).collect();
        assert_eq!(got, want);
        assert_eq!(top_scores(&v[..2]).iter().flatten().count(), 2);
    }

    #[test]
    fn minimap_colours_are_opaque() {
        for t in [Tile::Grass, Tile::Soil, Tile::Tree, Tile::Rock, Tile::Pond, Tile::Path, Tile::Fence, Tile::House, Tile::Wall, Tile::Apple { ripe: true }] {
            assert_eq!(minimap_color(t).a, 1.0);
        }
    }

    /// A fishing job reads as cast, wait, reel in at any speed; a catch holds the next cast back while it shows.
    #[test]
    fn fishing_animation_casts_waits_and_reels_in() {
        use sprites_life::{CAST_BACK, CAST_OUT, REEL};
        for speed in [1.0f32, 4.0, 16.0, 64.0] {
            let pace = speed * sim::TIME_SCALE;
            let work = 8.0f32; // sim seconds of one fishing job
            let mut f = Fishing::default();
            let mut poses = Vec::new();
            let (mut now, dt) = (10.0f64, 1.0 / 60.0);
            let mut left = work;
            while left > 0.0 {
                f.update(Some(left), 0, pace, now);
                let v = f.view(now, pace);
                let tag = match v.pose { Some(CAST_BACK) => 'b', Some(CAST_OUT) => 'o', Some(p) if p >= REEL => 'r', _ => 'w' };
                if poses.last() != Some(&tag) { poses.push(tag); }
                now += dt; left -= dt as f32 * pace;
            }
            assert_eq!(poses.iter().collect::<String>(), "bowr", "speed {speed}");
        }
        // a fish caught at the end of a job is shown before the next cast starts
        let mut f = Fishing::default();
        f.update(Some(1.0), 0, 0.25, 5.0);
        f.update(None, 1, 0.25, 5.1);
        assert!(f.catch_age(5.3).is_some());
        f.update(Some(8.0), 1, 0.25, 5.2);
        assert_eq!(f.view(5.3, 0.25).bobber, Bobber::Tip);
        assert_eq!(f.view(5.3, 0.25).pose, None);
        assert_eq!(f.view(5.1 + CATCH_SHOW + 0.05, 0.25).pose, Some(CAST_BACK));
    }
}
