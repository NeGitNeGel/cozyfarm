//! Wren's story: scenes as data (`scenes_y1.rs`), a runner that plays them as speech bubbles and cards, and the
//! small state the save keeps. Later years add scene tables in the same format; ids are append-only.

use super::*;

mod scenes_y1;
pub use scenes_y1::SCENES;

/// Who says a line. Wren and Biscuit speak above their sprites; everyone not on the map yet speaks in the
/// caption bar; `Card` is a letter or note shown on paper; `Act` is a stage direction in the caption bar.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Who { Wren, Biscuit, Pell, Ezra, Card, Act }

impl Who {
    /// The name shown before a caption line (none for Wren, Biscuit, cards and stage directions).
    pub fn name(self) -> Option<&'static str> {
        match self { Who::Pell => Some("Pell"), Who::Ezra => Some("Ezra"), _ => None }
    }
}

/// Wren's two voices: A rested, curious or close; B tired, shy or joking. `Both` lines play either way.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Voice { Both, A, B }

pub struct Line { pub who: Who, pub voice: Voice, pub text: &'static str }

/// Story places. Until the Windmere map exists they map onto today's farm and village.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Place { PostOffice, Bench }

/// What must hold for a scene to start. All of a scene's conditions must hold.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Cond {
    /// Another scene has played.
    After(u16),
    /// Wren is within this many tiles of a place (and walks there by day while the scene waits).
    Near(Place, f32),
    /// The time of day (0 midnight .. 1) is past this, until dawn.
    FromPhase(f64),
}

/// What a finished scene changes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Effect {
    /// Biscuit's bond with Wren rises by this much.
    Bond(u8),
    /// Wren starts leaving food by Biscuit's bench each evening.
    FeedBiscuit,
}

pub struct Scene {
    /// Stable id: the scene's number in the script (saves keep it, never reuse one).
    pub id: u16,
    pub title: &'static str,
    pub when: &'static [Cond],
    pub lines: &'static [Line],
    pub effects: &'static [Effect],
    /// Journal line for the day, in voice A and voice B.
    pub journal: (&'static str, &'static str),
}

/// The last scene this build plays; later ones wait for their part of the story.
pub const STORY_UNTIL: u16 = 3;

/// Sim seconds a line stays up: about five real seconds at 1x for a short line, longer for a letter.
pub fn line_secs(l: &Line) -> f32 { if l.who == Who::Card { 2.0 + l.text.len() as f32 * 0.012 } else { 0.8 + l.text.len() as f32 * 0.012 } }

/// The story's saved state.
#[derive(Clone, Debug, Default)]
pub struct Story {
    /// Off for saves from before the story (Classic farm): nothing here runs or shows.
    pub on: bool,
    /// Played scenes, one bit per scene id.
    pub done: [u32; 4],
    /// The scene playing now: id, line index, seconds left on that line, voice A?
    pub active: Option<(u16, usize, f32, bool)>,
    /// Biscuit: bond with Wren (0-10), evenings Wren left food, the last day food was left.
    pub bond: u8, pub fed: u32, pub fed_day: u32, pub feeding: bool,
    /// Today's plan, said at dawn and written first in the journal.
    pub today: String,
    /// The day's story lines for the journal (not saved: written each night).
    pub journal: Vec<String>,
    /// A short line Wren says outside scenes (the morning plan), with seconds left.
    pub musing: Option<(String, f32)>,
    /// The day the morning plan was said (not saved: a loaded game says it again).
    pub said_day: u32,
}

impl Story {
    pub fn played(&self, id: u16) -> bool { self.done.get(id as usize / 32).is_some_and(|w| w & (1 << (id % 32)) != 0) }
    fn mark(&mut self, id: u16) { if let Some(w) = self.done.get_mut(id as usize / 32) { *w |= 1 << (id % 32); } }

    /// The line on screen now, if any: a scene line, else the morning musing (as Wren).
    pub fn showing(&self) -> Option<(Who, &str)> {
        if let Some((id, i, _, _)) = self.active {
            return scene(id).and_then(|s| s.lines.get(i)).map(|l| (l.who, l.text));
        }
        self.musing.as_ref().map(|(t, _)| (Who::Wren, t.as_str()))
    }

    /// Save tail: version, field count, then u32 fields; new fields go at the end.
    pub(super) fn write(&self, out: &mut Vec<u8>) {
        out.extend_from_slice(b"STRY");
        out.push(1);
        let act = self.active.map_or([0; 3], |(id, i, t, a)| [(id as u32 + 1) | ((a as u32) << 16), i as u32, t.to_bits()]);
        let fields = [self.done[0], self.done[1], self.done[2], self.done[3], act[0], act[1], act[2],
            self.bond as u32, self.fed, self.fed_day, self.feeding as u32];
        out.push(fields.len() as u8);
        for v in fields { out.extend_from_slice(&v.to_le_bytes()); }
    }

    /// Read a save tail written by `write`; `None` if it is not one.
    pub(super) fn read(bytes: &[u8]) -> Option<Story> {
        let rest = bytes.strip_prefix(b"STRY")?;
        let (&_version, rest) = rest.split_first()?;
        let (&n, rest) = rest.split_first()?;
        if rest.len() != n as usize * 4 { return None; }
        let mut s = Story { on: true, ..Story::default() };
        for (i, c) in rest.chunks_exact(4).enumerate() {
            let v = u32::from_le_bytes(c.try_into().ok()?);
            match i {
                0..=3 => s.done[i] = v,
                4 => if v & 0xffff != 0 { s.active = Some(((v & 0xffff) as u16 - 1, 0, 0.0, v >> 16 != 0)) },
                5 => if let Some(a) = s.active.as_mut() { a.1 = v as usize },
                6 => if let Some(a) = s.active.as_mut() { a.2 = f32::from_bits(v) },
                7 => s.bond = v as u8, 8 => s.fed = v, 9 => s.fed_day = v, 10 => s.feeding = v != 0,
                _ => {}
            }
        }
        // a scene this build doesn't know (a newer save) is simply dropped
        if s.active.is_some_and(|a| scene(a.0).is_none()) { s.active = None; }
        Some(s)
    }
}

pub fn scene(id: u16) -> Option<&'static Scene> { SCENES.iter().find(|s| s.id == id) }

impl World {
    /// Where a story place is on today's map.
    pub fn place_xy(&self, p: Place) -> (usize, usize) {
        match p {
            // the signpost at the village gate stands in for the post office until the Windmere map
            Place::PostOffice => { let (x, y, _) = terrain::village_spots(self.seed)[0]; (x + 1, y + 1) }
            Place::Bench => { let (x, y) = decor_site(0); (x, y + 1) }
        }
    }

    /// Biscuit's spot: on the bench until he decides Wren is his.
    pub fn biscuit_xy(&self) -> (f32, f32) { let (x, y) = decor_site(0); (x as f32 + 0.5, y as f32 + 0.6) }

    fn cond_ok(&self, c: Cond) -> bool {
        match c {
            Cond::After(id) => self.story.played(id),
            Cond::Near(p, r) => { let (x, y) = self.place_xy(p); dist(self.agent.x, self.agent.y, (x, y)) <= r }
            Cond::FromPhase(f) => { let p = self.phase(); p >= f || p < 0.2 }
        }
    }

    /// The next scene still to play whose earlier scenes have played (its place may still be far).
    fn next_scene(&self) -> Option<&'static Scene> {
        SCENES.iter().filter(|s| s.id <= STORY_UNTIL && !self.story.played(s.id))
            .find(|s| s.when.iter().all(|&c| !matches!(c, Cond::After(_)) || self.cond_ok(c)))
    }

    /// Where Wren wants to walk for the story today, if anywhere: the place of the next scene, once its time has come.
    pub(super) fn story_goal(&self) -> Option<(usize, usize)> {
        if !self.story.on || self.story.active.is_some() { return None; }
        let s = self.next_scene()?;
        if !s.when.iter().all(|&c| !matches!(c, Cond::FromPhase(_)) || self.cond_ok(c)) { return None; }
        s.when.iter().find_map(|&c| if let Cond::Near(p, _) = c { Some(self.place_xy(p)) } else { None })
    }

    /// Wren's voice for a scene starting now: A when rested and fed, B when tired or hungry.
    fn voice_a(&self) -> bool { self.agent.energy >= 50.0 && self.agent.food >= 40.0 }

    /// Today's plan, written at dawn: the story's errand if one waits, else the work most likely to fill the day.
    fn plan_today(&mut self) {
        let plan = if self.story.feeding && self.story.bond < 3 { "Today: chores, then food by the bench for Biscuit." }
            else if !self.story.played(2) { "Today: find the post office in the village." }
            else { match self.season() {
                Season::Spring => "Today: soil, seeds and patience.",
                Season::Summer => "Today: water, weeds and maybe the lake.",
                Season::Autumn => "Today: bring the harvest in.",
                Season::Winter => "Today: wood for the stove, and the greenhouse.",
            } };
        self.story.today = plan.into();
        self.story.musing = Some((plan.into(), 1.6));
    }

    /// Story tick: start a scene when its conditions hold, advance the one playing, feed Biscuit in the evening.
    pub(super) fn step_story(&mut self, dt: f32) {
        if !self.story.on { return; }
        if let Some((_, t)) = self.story.musing.as_mut() { *t -= dt; if *t <= 0.0 { self.story.musing = None; } }
        if self.story.said_day != self.day() && self.daytime() && !matches!(self.agent.task, Some(Task { act: Act::Sleep, .. })) {
            self.story.said_day = self.day();
            self.plan_today();
        }
        if let Some((id, i, t, a)) = self.story.active {
            let Some(s) = scene(id) else { self.story.active = None; return };
            let t = t - dt;
            if t > 0.0 { self.story.active = Some((id, i, t, a)); return; }
            match next_line(s, i + 1, a) {
                Some(j) => self.story.active = Some((id, j, line_secs(&s.lines[j]), a)),
                None => self.finish_scene(s, a),
            }
            return;
        }
        if let Some(s) = self.next_scene().filter(|s| s.when.iter().all(|&c| self.cond_ok(c))) {
            let a = self.voice_a();
            self.story.musing = None;
            match next_line(s, 0, a) {
                Some(j) => self.story.active = Some((s.id, j, line_secs(&s.lines[j]), a)),
                None => self.finish_scene(s, a),
            }
            return;
        }
        // evening: food in the bowl by the bench, once a day
        let day = self.day();
        if self.story.feeding && self.story.fed_day != day && self.phase() >= EVENING.start
            && dist(self.agent.x, self.agent.y, self.place_xy(Place::Bench)) < 4.0 {
            self.story.fed_day = day;
            self.story.fed += 1;
            if self.story.fed.is_multiple_of(3) && self.story.bond < 2 { self.story.bond += 1; }
        }
    }

    fn finish_scene(&mut self, s: &Scene, a: bool) {
        self.story.active = None;
        self.story.mark(s.id);
        for e in s.effects {
            match *e {
                Effect::Bond(n) => self.story.bond = (self.story.bond + n).min(10),
                Effect::FeedBiscuit => { self.story.feeding = true; self.story.fed_day = self.day(); self.story.fed += 1; }
            }
        }
        let j = if a { s.journal.0 } else { s.journal.1 };
        self.story.journal.push(j.into());
        let title = s.title;
        self.say(&format!("Story: {title}."));
    }
}

/// The next line at or after `i` that plays in this voice.
fn next_line(s: &Scene, i: usize, a: bool) -> Option<usize> {
    (i..s.lines.len()).find(|&j| match s.lines[j].voice { Voice::Both => true, Voice::A => a, Voice::B => !a })
}
