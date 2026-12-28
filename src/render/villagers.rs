//! The valley's people on the map (render-only): each walks to where their day has them (`World::stop_now`, sim/village.rs),
//! works there, and goes in at their own door. A scene with lines for them calls them over (`World::called_to`).

use crate::*;
use sim::village::{door_step, pace, ring_spot, Doing, RING};
use sprites_folk::{ARM_DOWN, ARM_OUT, ARM_UP, BACK, FRONT, SIDEWAYS};

/// How far one step goes, tiles.
pub(crate) const STEP: f32 = 0.45;

/// Rows from the top of a person's picture to the spot they stand on (their feet reach a little past it).
pub(crate) const FOOT: f32 = 24.0;

/// Which side of someone we see when they walk along (dx, dy).
pub(crate) fn heading(dx: f32, dy: f32) -> usize { if dx.abs() >= dy.abs() { SIDEWAYS } else if dy < 0.0 { BACK } else { FRONT } }

/// Tiles an hour of the game's clock is per second of animation time (real time x game speed).
const HOURS: f32 = (sim::TIME_SCALE as f64 / sim::DAY * 24.0) as f32;
/// A scene closer than this is walked to; further off they fade out where they are and in where they are needed.
const CLOSE: f32 = 4.0;

pub(crate) struct Walker {
    pub(crate) soul: Soul,
    pub(crate) pos: (f32, f32),
    /// The way still to go, last spot first.
    way: Vec<(f32, f32)>,
    goal: (f32, f32),
    pub(crate) doing: Doing,
    /// How well we see them: fades going in and out through a door.
    pub(crate) seen: f32,
    /// Fading out to appear at the goal, which no road leads to.
    lift: bool,
    /// Steps walked (None while standing), the side we see, and whether they face left.
    steps: f32,
    pub(crate) walking: bool,
    pub(crate) view: usize,
    pub(crate) left: bool,
    /// In the valley at all (met, not away).
    here: bool,
}

impl Walker {
    /// Someone where the clock has them right now: a farm opened at noon finds them at work, at night in bed.
    pub(crate) fn new(world: &World, soul: Soul) -> Walker {
        let mut w = Walker { soul, pos: world.door_of(soul), way: Vec::new(), goal: world.door_of(soul), doing: Doing::Indoors, seen: 0.0, lift: false, steps: 0.0, walking: false, view: FRONT, left: false, here: false };
        if let Some(s) = world.stop_now(soul) {
            (w.pos, w.goal, w.doing, w.here) = (s.spot, s.spot, s.doing, true);
            w.seen = if s.doing == Doing::Indoors { 0.0 } else { 1.0 };
        }
        w
    }

    /// Indoors, out of sight.
    pub(crate) fn inside(&self) -> bool { self.here && self.doing == Doing::Indoors && self.seen <= 0.0 }
    /// Working at their spot (not on the way there).
    pub(crate) fn at_work(&self) -> bool { !self.walking && !self.lift && self.seen >= 1.0 }
    /// The step before the door they are going through right now.
    pub(crate) fn at_door(&self, world: &World) -> Option<(f32, f32)> {
        let d = world.door_of(self.soul);
        (self.here && !self.lift && self.seen > 0.0 && self.seen < 1.0 && (d.0 - self.pos.0).hypot(d.1 - self.pos.1) < 0.6).then_some(d)
    }

    /// Moves someone's day on by `dt` seconds of animation time; `ring` turns the festival's dance.
    pub(crate) fn advance(&mut self, world: &World, dt: f32, ring: f32) {
        let called = world.called_to(self.soul);
        let (goal, doing) = match (called, world.stop_now(self.soul)) {
            (Some(p), _) => (p, Doing::Stand),
            (None, Some(s)) => (s.spot, s.doing),
            // gone from the valley, or not met yet
            (None, None) => { self.walking = false; self.lift = false; self.seen = (self.seen - dt * 1.5).max(0.0); if self.seen <= 0.0 { self.here = false; } return; }
        };
        if !self.here {
            // first seen where their scene has them
            (self.here, self.pos, self.goal, self.doing, self.lift) = (true, goal, goal, doing, false);
            self.way.clear();
        }
        let off = |a: (f32, f32), b: (f32, f32)| (a.0 - b.0).hypot(a.1 - b.1);
        self.doing = doing;
        if off(goal, self.goal) > 0.02 {
            self.goal = goal;
            let far = off(goal, self.pos);
            self.way.clear();
            if called.is_some() {
                // beside Wren: a few steps if near, else they are simply there
                if far < CLOSE && !self.lift && self.seen > 0.0 { self.way.push(goal); } else { self.lift = true; }
            } else if let Some(mut way) = world.folk_route(self.pos, goal) { way.reverse(); self.way = way; self.lift = false; } else { self.lift = true; }
        }
        if self.lift {
            self.walking = false;
            self.seen -= dt * 2.5;
            if self.seen <= 0.0 { (self.seen, self.pos, self.lift) = (0.0, self.goal, false); self.way.clear(); }
            return;
        }
        // the dancers' ring turns: whoever has come to it goes round with it
        let dance = match doing { Doing::Dance(i) if self.way.is_empty() => Some(i), _ => None };
        // through the door: out before walking off, in once arrived
        let going_in = doing == Doing::Indoors && self.way.is_empty();
        self.seen = if going_in { (self.seen - dt * 1.5).max(0.0) } else { (self.seen + dt * 1.5).min(1.0) };
        if going_in { self.view = BACK; }
        let mut left = dt * HOURS * pace(self.soul) * if called.is_some() { 2.0 } else { 1.0 };
        self.walking = false;
        if let Some(i) = dance {
            let wells = sim::terrain::village_spots(world.seed)[6];
            let to = ring_spot((wells.0 as f32, wells.1 as f32), ring + i as f32 / RING as f32 * std::f32::consts::TAU);
            let (dx, dy) = (to.0 - self.pos.0, to.1 - self.pos.1);
            let f = (left / dx.hypot(dy).max(1e-4)).min(1.0);
            self.pos = (self.pos.0 + dx * f, self.pos.1 + dy * f);
            (self.view, self.left) = (heading(dx, dy), dx < 0.0);
            return;
        }
        // stepping out of the door, or in at it: not off before they can be seen
        if self.seen < 0.5 { return; }
        while let Some(&to) = self.way.last() {
            let (dx, dy) = (to.0 - self.pos.0, to.1 - self.pos.1);
            let d = dx.hypot(dy);
            if d > 0.02 { (self.view, self.left, self.walking) = (heading(dx, dy), dx < 0.0, true); }
            let go = d.min(left);
            self.steps += go / STEP;
            if d <= left { self.pos = to; self.way.pop(); left -= d; } else { self.pos = (self.pos.0 + dx / d * go, self.pos.1 + dy / d * go); break; }
        }
    }

    /// The picture to draw, how far it is raised (px), and the tool in the hand with its swing and where the hand is.
    pub(crate) fn pose(&self, vt: f64) -> (usize, f32, Option<Held>) {
        let look = soul_look(self.soul);
        if self.walking { let (f, rise) = sprites_folk::gait(self.steps); return (folk_pic(look, self.view, f), rise, None); }
        if !self.at_work() { return (folk_pic(look, self.view, 0), 0.0, None); }
        // each in their own time
        let t = vt as f32 + look as f32 * 0.37;
        let swung = |tool: usize, pace: f32| {
            // a stroke, and a rest every few strokes
            let k = t * pace;
            let swing = if (k as u32) % 6 < 4 { -0.9 + 1.5 * (1.0 - k.fract()).powi(2) } else { 0.35 };
            let arm = if swing < -0.35 { ARM_UP } else if swing < 0.25 { ARM_OUT } else { ARM_DOWN };
            (tool, swing, arm)
        };
        use sprites_life as l;
        let (tool, swing, arm) = match self.doing {
            Doing::Chop => swung(l::AXE, 1.1), Doing::Mend => swung(l::HAMMER, 1.7), Doing::Hoe => swung(l::HOE, 1.0),
            Doing::Water => (l::CAN, 0.7 + (t * 2.0).sin() * 0.1, ARM_OUT),
            Doing::Fish => (l::ROD, 0.35, ARM_OUT),
            Doing::Turned => return (folk_pic(look, BACK, 0), 0.0, None),
            Doing::Dance(_) => return (folk_pic(look, self.view, 1 + (vt * 4.0) as usize % 2), ((t * 6.0).sin().abs() * 2.0).round(), None),
            _ => return (standing_pic(look, vt), 0.0, None),
        };
        (work_pic(look, arm), 0.0, Some(Held { tool, swing, hand: sprites_folk::HAND[arm] }))
    }

    /// Whether they face left as drawn: at work and in the ring by the job, standing towards Wren.
    pub(crate) fn faces_left(&self, wren_x: f32) -> bool {
        if self.walking || !self.at_work() { return self.left; }
        match self.doing { Doing::Dance(_) => self.left, Doing::Stand => self.pos.0 > wren_x, _ => false }
    }
}

/// A tool in somebody's hand: which, how it is turned, and where the hand is (px in their picture).
pub(crate) struct Held { pub(crate) tool: usize, pub(crate) swing: f32, pub(crate) hand: (f32, f32) }

/// Where someone of the story is on the map now (not indoors), and how well we see them.
pub(crate) fn seen_at(folk: &[Walker], who: story::Who) -> Option<(f32, f32, f32)> {
    folk.iter().find(|w| w.soul == Soul::Named(who) && w.seen > 0.0).map(|w| (w.pos.0, w.pos.1, w.seen))
}

/// The cottages with somebody at home, to light their windows. One whose people Wren has not met yet counts as lived in.
pub(crate) fn lived_in(world: &World, folk: &[Walker]) -> Vec<(f32, f32, f64)> {
    let mut lit: Vec<_> = world.cottages().into_iter().enumerate().filter_map(|(i, (x, y))| {
        let mut own = folk.iter().filter(|w| w.here && world.home_of(w.soul) == Some(i)).peekable();
        // the bakery is up long before light
        let wakes = if world.story.on && i == 2 { 4.3 } else { 5.6 + (i * 3 % 4) as f64 * 0.12 } / 24.0;
        (own.peek().is_none() || own.any(Walker::inside)).then_some((x as f32, y as f32, wakes))
    }).collect();
    // Agnes's, over the river
    if folk.iter().any(|w| world.home_of(w.soul).is_none() && (w.inside() || world.story.on && !w.here)) { let (x, y) = world.door_of(Soul::Named(story::Who::Agnes)); lit.push((x - 2.5, y - 1.2, 5.8 / 24.0)); }
    lit
}

/// Whether the cottage at (x, y) has its door open for one of `doors`.
pub(crate) fn door_open(doors: &[(f32, f32)], at: (usize, usize)) -> bool { let d = door_step(at); doors.iter().any(|o| (o.0 - d.0).abs() < 0.1 && (o.1 - d.1).abs() < 0.1) }

#[cfg(test)]
mod tests {
    use super::*;
    use sim::village::SOULS;

    fn valley(seed: u32, day: f64, weather: Weather) -> World {
        let mut w = World::new(seed);
        w.story.done = [u32::MAX; 4];
        w.place(Building::Market);
        w.time = (day - 1.0) * sim::DAY;
        w.weather = weather;
        w
    }

    /// A farm opened at any hour finds everyone where their day has them: at night nobody is out.
    #[test]
    fn a_farm_opened_at_night_finds_everyone_at_home() {
        for soul in SOULS {
            assert!(Walker::new(&valley(7, 133.0, Weather::Sunny), soul).inside(), "{soul:?}");
            assert!(!Walker::new(&valley(7, 133.4, Weather::Sunny), soul).inside(), "{soul:?}");
        }
    }

    /// A whole day on screen, at any speed: nobody jumps, nobody is lost from sight except at their own door, everybody
    /// is out by day and in by dark. A storm at noon sends all of them home the same way.
    #[test]
    fn people_walk_through_their_day_and_only_vanish_at_their_door() {
        for (day, weather, dt) in [(133.0, Weather::Sunny, 0.1f32), (134.0, Weather::Sunny, 1.0), (140.0, Weather::Storm, 0.1), (127.0, Weather::Sunny, 0.1)] {
            let mut world = valley(7, day, weather);
            let mut folk: Vec<Walker> = SOULS.iter().map(|s| Walker::new(&world, *s)).collect();
            let (mut out, mut ring) = ([false; SOULS.len()], 0.0);
            let end = world.time + sim::DAY;
            while world.time < end {
                world.time += dt as f64 * sim::TIME_SCALE as f64;
                ring += dt * 0.3;
                for (i, w) in folk.iter_mut().enumerate() {
                    let (was, seen) = (w.pos, w.seen);
                    w.advance(&world, dt, ring);
                    let d = (w.pos.0 - was.0).hypot(w.pos.1 - was.1);
                    assert!(d <= dt * HOURS * pace(w.soul) + 0.03, "{:?} jumped {d}", w.soul);
                    if seen > 0.0 && w.seen <= 0.0 {
                        let door = world.door_of(w.soul);
                        assert!((door.0 - w.pos.0).hypot(door.1 - w.pos.1) < 0.1, "{:?} vanished at {:?}", w.soul, w.pos);
                    }
                    out[i] |= w.at_work();
                    if world.phase() > 0.82 || world.phase() < 0.17 { assert!(w.inside(), "day {day}: {:?} is out at {:.1} h", w.soul, world.phase() * 24.0); }
                }
                if world.storm_now() && world.phase() > 0.56 { assert!(folk.iter().all(Walker::inside), "out in the storm at {:.1} h", world.phase() * 24.0); }
            }
            assert!(out.iter().all(|o| *o), "day {day}: somebody never came out: {out:?}");
        }
    }

    /// A scene calls its people to Wren wherever they are, and afterwards they walk back into their day.
    #[test]
    fn a_scene_calls_its_people_and_lets_them_go() {
        let mut world = valley(7, 133.45, Weather::Sunny);
        let soul = Soul::Named(story::Who::Bea);
        let mut w = Walker::new(&world, soul);
        world.story.waiting = Some((19, 0.0));
        let spot = world.called_to(soul).expect("Bea has lines in scene 19");
        for _ in 0..40 { w.advance(&world, 0.1, 0.0); }
        assert!((w.pos.0 - spot.0).hypot(w.pos.1 - spot.1) < 0.1 && w.seen >= 1.0);
        world.story.waiting = None;
        for _ in 0..40 { w.advance(&world, 0.1, 0.0); }
        assert!(w.walking && w.seen >= 1.0, "walks back from the scene");
    }

    /// Windows are lit where somebody is in: the bakery first in the morning, nobody's while they are all out.
    #[test]
    fn a_window_is_lit_because_somebody_is_in() {
        let night = valley(7, 133.0, Weather::Sunny);
        let folk = |w: &World| SOULS.iter().map(|s| Walker::new(w, *s)).collect::<Vec<_>>();
        let homes = lived_in(&night, &folk(&night));
        assert_eq!(homes.len(), night.cottages().len() + 1, "everyone's, and Agnes's over the river");
        assert!(homes.iter().all(|h| h.2 >= homes[2].2));
        let noon = valley(7, 133.4, Weather::Sunny);
        assert!(lived_in(&noon, &folk(&noon)).is_empty());
        // a housemate who is away (or not met yet) does not light the window
        let mut south = folk(&noon);
        for w in &mut south { if w.soul == Soul::Named(story::Who::Marisol) { w.here = false; } }
        assert!(lived_in(&noon, &south).is_empty());
    }
}
