//! Game simulation: the world and a self-driven farmer agent.
//! Pure logic with no rendering, so it can be tested headlessly.
//!
//! The agent uses utility AI: every free moment it scores each possible action
//! from its needs and the world state, picks the best one, walks to the target
//! tile and performs it.

use std::collections::VecDeque;

pub const MAP_W: usize = 24;
pub const MAP_H: usize = 14;
pub const DAY: f64 = 120.0; // sim seconds per in-game day
pub const GROW_SECS: f64 = 8.0; // per growth stage; ripe after 2 stages
pub const HOUSE: (usize, usize) = (3, 3);
const FIELD_ANCHOR: (f32, f32) = (9.5, 7.5);
const WALK_SPEED: f32 = 3.0; // tiles per second

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tile { Grass, Flower, Soil, Crop { planted: f64 }, House }

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Act { Eat, Sleep, Harvest, Plant, Till, Forage, Wander }

impl Act {
    pub fn label(self) -> &'static str {
        match self {
            Act::Eat => "Yemek yiyor",
            Act::Sleep => "Uyuyor",
            Act::Harvest => "Hasat ediyor",
            Act::Plant => "Tohum ekiyor",
            Act::Till => "Toprak kaziyor",
            Act::Forage => "Tohum topluyor",
            Act::Wander => "Dolasiyor",
        }
    }
    /// Seconds of work once the agent reaches the target.
    fn work_time(self) -> f32 {
        match self {
            Act::Eat => 1.5, Act::Harvest => 1.0, Act::Plant => 1.0,
            Act::Till => 2.0, Act::Forage => 1.5, Act::Wander => 0.5,
            Act::Sleep => f32::INFINITY, // ends when rested and it is day
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Task { pub act: Act, pub target: (usize, usize), pub work: f32 }

pub struct Agent {
    pub x: f32, pub y: f32, // position in tiles
    pub food: f32, pub energy: f32, pub health: f32, // 0..100
    pub seeds: u32, pub carrots: u32, pub harvested: u32, pub faints: u32,
    pub task: Option<Task>,
    pub moving: bool, pub flip: bool,
    pub scores: Vec<(Act, f32)>, // last decision, for the HUD
}

pub struct World {
    pub map: Vec<Tile>,
    pub time: f64,
    pub agent: Agent,
    pub log: VecDeque<String>,
    rng: u32,
    last_day: u32,
}

pub fn hash(x: usize, y: usize) -> u32 {
    let mut h = (x as u32).wrapping_mul(374761393) ^ (y as u32).wrapping_mul(668265263);
    h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    h ^ (h >> 16)
}

fn dist(ax: f32, ay: f32, (tx, ty): (usize, usize)) -> f32 {
    ((tx as f32 + 0.5 - ax).powi(2) + (ty as f32 + 0.5 - ay).powi(2)).sqrt()
}

impl World {
    pub fn new(seed: u32) -> Self {
        let map = (0..MAP_W * MAP_H)
            .map(|i| {
                let (x, y) = (i % MAP_W, i / MAP_W);
                if (x, y) == HOUSE { Tile::House }
                else if hash(x ^ seed as usize, y) % 11 == 0 { Tile::Flower }
                else { Tile::Grass }
            })
            .collect();
        let agent = Agent {
            x: HOUSE.0 as f32 + 0.5, y: HOUSE.1 as f32 + 1.5,
            food: 70.0, energy: 90.0, health: 100.0,
            seeds: 3, carrots: 1, harvested: 0, faints: 0,
            task: None, moving: false, flip: false, scores: Vec::new(),
        };
        let mut w = World { map, time: DAY * 0.25, agent, log: VecDeque::new(), rng: seed | 1, last_day: 0 };
        w.say("Yeni bir hayata basladi. 3 tohum, 1 havuc.");
        w
    }

    pub fn day(&self) -> u32 { (self.time / DAY) as u32 + 1 }
    /// 0..1 through the day; 0.25 = morning, 0.75 = dusk.
    pub fn phase(&self) -> f64 { (self.time / DAY).fract() }
    pub fn is_night(&self) -> bool { let p = self.phase(); p > 0.8 || p < 0.2 }

    pub fn tile(&self, x: usize, y: usize) -> Tile { self.map[y * MAP_W + x] }
    fn set(&mut self, (x, y): (usize, usize), t: Tile) { self.map[y * MAP_W + x] = t; }

    pub fn is_ripe(&self, t: Tile) -> bool {
        matches!(t, Tile::Crop { planted } if self.time - planted >= GROW_SECS * 2.0)
    }

    fn rand(&mut self) -> u32 {
        self.rng ^= self.rng << 13; self.rng ^= self.rng >> 17; self.rng ^= self.rng << 5; self.rng
    }

    fn say(&mut self, msg: &str) {
        let line = format!("Gun {}: {}", self.day(), msg);
        self.log.push_front(line);
        self.log.truncate(6);
    }

    fn count(&self, f: impl Fn(Tile) -> bool) -> usize { self.map.iter().filter(|t| f(**t)).count() }

    /// Nearest tile to (fx, fy) matching the predicate.
    fn nearest(&self, fx: f32, fy: f32, f: impl Fn(&World, Tile, usize, usize) -> bool) -> Option<(usize, usize)> {
        let mut best: Option<((usize, usize), f32)> = None;
        for y in 0..MAP_H {
            for x in 0..MAP_W {
                if f(self, self.tile(x, y), x, y) {
                    let d = dist(fx, fy, (x, y));
                    if best.map_or(true, |(_, bd)| d < bd) { best = Some(((x, y), d)); }
                }
            }
        }
        best.map(|(p, _)| p)
    }

    /// The field grows as the farmer gets more experienced.
    pub fn field_goal(&self) -> usize { (4 + self.agent.harvested as usize / 2).min(40) }

    /// Utility AI: score every action, return the best with its target tile.
    fn decide(&mut self) -> Task {
        let a = &self.agent;
        let (ax, ay) = (a.x, a.y);
        let here = (ax as usize, ay as usize);
        let hunger = 1.0 - a.food / 100.0;
        let tired = 1.0 - a.energy / 100.0;
        let night = if self.is_night() { 1.0 } else { 0.0 };
        let field = self.count(|t| matches!(t, Tile::Soil | Tile::Crop { .. }));

        let ripe = self.nearest(ax, ay, |w, t, _, _| w.is_ripe(t));
        let empty_soil = self.nearest(ax, ay, |_, t, _, _| t == Tile::Soil);
        let flower = self.nearest(ax, ay, |_, t, _, _| t == Tile::Flower);
        let grass = self.nearest(FIELD_ANCHOR.0, FIELD_ANCHOR.1, |_, t, x, y| {
            t == Tile::Grass && dist(HOUSE.0 as f32 + 0.5, HOUSE.1 as f32 + 0.5, (x, y)) > 2.0
        });

        let mut opts: Vec<(Act, f32, Option<(usize, usize)>)> = vec![
            (Act::Eat, if a.carrots > 0 { hunger * hunger * 1.6 + if a.food < 25.0 { 0.6 } else { 0.0 } } else { 0.0 }, Some(here)),
            (Act::Sleep, tired * tired * 1.2 + night * 0.7, Some(HOUSE)),
            (Act::Harvest, if ripe.is_some() { 0.65 } else { 0.0 }, ripe),
            (Act::Plant, if a.seeds > 0 && empty_soil.is_some() { 0.5 } else { 0.0 }, empty_soil),
            (Act::Till, if field < self.field_goal() && (a.seeds as usize) + 1 > self.count(|t| t == Tile::Soil) { 0.35 + 0.5 * (1.0 - field as f32 / self.field_goal() as f32) } else { 0.0 }, grass),
            (Act::Forage, if flower.is_some() { if a.seeds == 0 { 0.55 } else { 0.15 } } else { 0.0 }, flower),
            (Act::Wander, 0.05, Some(((self.rand() as usize) % MAP_W, (self.rand() as usize) % MAP_H))),
        ];
        // Low energy slows everything except rest.
        for o in opts.iter_mut().filter(|o| o.0 != Act::Sleep && o.0 != Act::Eat) { o.1 *= 1.0 - tired * 0.5; }

        self.agent.scores = opts.iter().map(|o| (o.0, o.1)).collect();
        let (act, _, target) = opts.into_iter()
            .filter(|o| o.2.is_some())
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .unwrap();
        Task { act, target: target.unwrap(), work: act.work_time() }
    }

    /// Apply the effect of a finished action.
    fn perform(&mut self, task: Task) {
        let t = self.tile(task.target.0, task.target.1);
        match task.act {
            Act::Eat if self.agent.carrots > 0 => {
                self.agent.carrots -= 1;
                self.agent.food = (self.agent.food + 40.0).min(100.0);
            }
            Act::Harvest if self.is_ripe(t) => {
                self.set(task.target, Tile::Soil);
                let bonus = if self.rand() % 3 == 0 { 2 } else { 1 };
                self.agent.carrots += 1;
                self.agent.seeds += bonus;
                self.agent.harvested += 1;
                let n = self.agent.harvested;
                if n == 1 { self.say("Ilk havucunu hasat etti!"); }
                else if [10, 25, 50, 100, 200, 500].contains(&n) { self.say(&format!("{n}. hasat!")); }
            }
            Act::Plant if t == Tile::Soil && self.agent.seeds > 0 => {
                self.agent.seeds -= 1;
                self.set(task.target, Tile::Crop { planted: self.time });
            }
            Act::Till if t == Tile::Grass => {
                self.set(task.target, Tile::Soil);
                let field = self.count(|t| matches!(t, Tile::Soil | Tile::Crop { .. }));
                if field % 5 == 0 { self.say(&format!("Tarlayi {field} kareye buyuttu.")); }
            }
            Act::Forage if t == Tile::Flower => {
                self.set(task.target, Tile::Grass);
                self.agent.seeds += 1;
            }
            _ => {} // target changed meanwhile; just re-decide
        }
    }

    pub fn step(&mut self, dt: f32) {
        self.time += dt as f64;

        // New day: flowers spread a little.
        if self.day() != self.last_day {
            self.last_day = self.day();
            for _ in 0..3 {
                let (x, y) = ((self.rand() as usize) % MAP_W, (self.rand() as usize) % MAP_H);
                if self.tile(x, y) == Tile::Grass { self.set((x, y), Tile::Flower); }
            }
        }

        let sleeping = matches!(self.agent.task, Some(Task { act: Act::Sleep, .. }))
            && dist(self.agent.x, self.agent.y, HOUSE) < 0.2;

        // Needs
        let a = &mut self.agent;
        a.food = (a.food - dt * 100.0 / (DAY as f32 * 1.3)).max(0.0);
        if sleeping { a.energy = (a.energy + dt * 100.0 / (DAY as f32 * 0.25)).min(100.0); }
        else { a.energy = (a.energy - dt * 100.0 / (DAY as f32 * 0.9)).max(0.0); }
        if a.food <= 0.0 || a.energy <= 0.0 { a.health -= dt * 3.0; } else { a.health = (a.health + dt * 0.5).min(100.0); }
        if a.health <= 0.0 {
            a.faints += 1; a.health = 40.0; a.food = 30.0; a.energy = 50.0; a.task = None;
            a.x = HOUSE.0 as f32 + 0.5; a.y = HOUSE.1 as f32 + 1.5;
            self.say("Bayildi! Evde kendine geldi.");
        }

        // Emergency: starving with food in pocket interrupts the current task.
        let a = &self.agent;
        if a.food < 15.0 && a.carrots > 0 && !matches!(a.task, Some(Task { act: Act::Eat, .. })) {
            self.agent.task = None;
        }

        let mut task = match self.agent.task { Some(t) => t, None => self.decide() };
        let a = &mut self.agent;
        let (tx, ty) = (task.target.0 as f32 + 0.5, task.target.1 as f32 + 0.5);
        let (dx, dy) = (tx - a.x, ty - a.y);
        let d = (dx * dx + dy * dy).sqrt();
        a.moving = d > 0.05;
        if a.moving {
            let step = (WALK_SPEED * dt).min(d);
            a.x += dx / d * step;
            a.y += dy / d * step;
            if dx.abs() > 0.01 { a.flip = dx < 0.0; }
            self.agent.task = Some(task);
            return;
        }

        if task.act == Act::Sleep {
            let done = a.energy >= 99.0 && !self.is_night();
            self.agent.task = if done { None } else { Some(task) };
            return;
        }
        task.work -= dt;
        if task.work <= 0.0 {
            self.agent.task = None;
            self.perform(task);
        } else {
            self.agent.task = Some(task);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Run 10 in-game days with no input; the farmer must survive and grow the farm.
    #[test]
    fn survives_and_grows_alone() {
        let mut w = World::new(7);
        let dt = 0.05;
        for _ in 0..(DAY * 10.0 / dt as f64) as usize {
            w.step(dt);
        }
        let field = w.count(|t| matches!(t, Tile::Soil | Tile::Crop { .. }));
        println!("day={} harvested={} field={} seeds={} carrots={} faints={}",
            w.day(), w.agent.harvested, field, w.agent.seeds, w.agent.carrots, w.agent.faints);
        for l in w.log.iter() { println!("  {l}"); }
        assert!(w.agent.harvested >= 10, "should keep harvesting");
        assert!(field > 4, "field should grow");
        assert_eq!(w.agent.faints, 0, "should never collapse");
    }
}
