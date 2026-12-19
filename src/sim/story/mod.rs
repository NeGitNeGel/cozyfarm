//! Wren's story: scenes as data (`scenes_y1.rs`), a runner that plays them as speech bubbles and cards, and the
//! small state the save keeps. Later years add scene tables in the same format; ids are append-only.

use super::*;

mod scenes_y1;
pub use scenes_y1::SCENES;

/// Who says a line. Wren and Biscuit speak above their sprites; everyone not on the map yet speaks in the
/// caption bar; `Card` is a letter or note shown on paper; `Act` is a stage direction in the caption bar.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Who { Wren, Biscuit, Pell, Ezra, Card, Act, Tobias, Bea, Pip }

impl Who {
    /// The speaker's name, shown on every line they say (none for cards and stage directions).
    pub fn name(self) -> Option<&'static str> {
        match self {
            Who::Wren => Some("Wren"), Who::Biscuit => Some("Biscuit"), Who::Ezra => Some("Ezra, the postman"),
            Who::Pell => Some("Pell, the cart driver"), Who::Tobias => Some("Tobias"), Who::Bea => Some("Bea"),
            Who::Pip => Some("Pip"), Who::Card | Who::Act => None,
        }
    }
}

/// Wren's two voices: A rested, curious or close; B tired, shy or joking. `Both` lines play either way.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Voice { Both, A, B }

pub struct Line { pub who: Who, pub voice: Voice, pub text: &'static str }

/// Story places on the Windmere map (`terrain`): where scenes meet and Wren walks to.
// the Windmere places wait for the scenes of Parts 4-16 (tests already check each one)
#[cfg_attr(not(test), allow(dead_code))]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Place {
    PostOffice, Bench,
    /// In front of Wren's house (Mira's farm).
    House,
    /// Windmere's places (the map since Part 3); later scenes meet here.
    TobiasDoor, Kettle, WarmCrust, RumorBoard, Whistler, StillwaterDock, TwoPenny, GreenhouseRuin,
}

/// What must hold for a scene to start. All of a scene's conditions must hold.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Cond {
    /// Another scene has played.
    After(u16),
    /// Wren is within this many tiles of a place (and walks there by day while the scene waits).
    Near(Place, f32),
    /// The time of day (0 midnight .. 1) is past this, until dawn.
    FromPhase(f64),
    /// Working hours (the morning to late afternoon).
    Daytime,
    /// Evening, from late afternoon until bedtime (not after midnight).
    Evening,
    /// The time of day is before this (from dawn): a scene for the next morning, not the same evening.
    BeforePhase(f64),
    /// What Wren is doing right now (her first time with the hoe, say).
    Doing(Act),
    /// This day of the year (a festival).
    DayOfYear(u32),
    /// This day of the year or later.
    FromDay(u32),
    InSeason(Season),
    /// A clear day: no rain, storm or snow.
    Clear,
    /// A clear sky and a forecast low under this many degrees tonight: a night Tobias's knees call frost.
    ColdClearNight(f32),
    /// Tobias's bond with Wren is at least this.
    TobiasBond(u8),
}

/// Lasting marks the story leaves (bits of `Story::flags`); append-only like scene ids.
pub const FLAG_FROST_SENSE: u32 = 1; // Biscuit curls by the stove before a frost
pub const FLAG_FROST_BOOK: u32 = 2; // Tobias's Frost Book: Wren reads the cold more closely
/// Squares of the Community Quilt (bits of `Story::quilt`).
pub const QUILT_TOBIAS: u32 = 1; // Tobias's snowflake

/// What a finished scene changes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Effect {
    /// Biscuit's bond with Wren rises by this much.
    Bond(u8),
    /// Wren starts leaving food by Biscuit's bench each evening.
    FeedBiscuit,
    /// Tobias warms to Wren: his bond rises by this much.
    Warms(u8),
    /// A gift of seeds left at the door.
    Seeds(u32),
    /// Tonight's seedlings are covered: tonight's frost takes none of them.
    CoverCrops,
    /// Sets a `FLAG_*` mark.
    Flag(u32),
    /// Adds a quilt square.
    Quilt(u32),
    /// The greenhouse ruin is mended and stands again.
    RepairGreenhouse,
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
pub const STORY_UNTIL: u16 = 12;

/// Sim seconds a ready scene waits for the viewer before it starts by itself.
pub const WAIT_SECS: f32 = 4.0;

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
    /// A scene whose moment has come, waiting for the viewer (a tap, or Wren in view) with sim seconds left
    /// before it starts anyway. Wren waits on the spot. Not saved: a loaded game finds it again.
    pub waiting: Option<(u16, f32)>,
    /// Biscuit: bond with Wren (0-10), evenings Wren left food, the last day food was left.
    pub bond: u8, pub fed: u32, pub fed_day: u32, pub feeding: bool,
    /// Tobias: bond with Wren (0-10).
    pub tobias: u8,
    /// `FLAG_*` marks and quilt squares.
    pub flags: u32, pub quilt: u32,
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
    pub fn flag(&self, f: u32) -> bool { self.flags & f != 0 }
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
            self.bond as u32, self.fed, self.fed_day, self.feeding as u32, self.tobias as u32, self.flags, self.quilt];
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
        for (i, c) in rest.as_chunks::<4>().0.iter().enumerate() {
            let v = u32::from_le_bytes(*c);
            match i {
                0..=3 => s.done[i] = v,
                4 => if v & 0xffff != 0 { s.active = Some(((v & 0xffff) as u16 - 1, 0, 0.0, v >> 16 != 0)) },
                5 => if let Some(a) = s.active.as_mut() { a.1 = v as usize },
                6 => if let Some(a) = s.active.as_mut() { a.2 = f32::from_bits(v) },
                7 => s.bond = v as u8, 8 => s.fed = v, 9 => s.fed_day = v, 10 => s.feeding = v != 0,
                11 => s.tobias = v as u8, 12 => s.flags = v, 13 => s.quilt = v,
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
            Place::PostOffice => self.shop_door(1),
            Place::Kettle => self.shop_door(2),
            Place::WarmCrust => self.shop_door(3),
            Place::RumorBoard => { let (x, y, _) = *terrain::village_spots(self.seed).last().unwrap_or(&(0, 0, 0)); (x, y + 1) }
            Place::Bench => { let (x, y) = decor_site(0); (x, y + 1) }
            Place::House => (HOUSE.0, HOUSE.1 + 1),
            Place::TobiasDoor => (terrain::TOBIAS.0 + 1, terrain::TOBIAS.1 + 1),
            Place::Whistler => (terrain::WHISTLER.0, terrain::WHISTLER.1 + 1),
            Place::StillwaterDock => (terrain::STILL_DOCK.0, terrain::STILL_DOCK.1 - 1),
            Place::TwoPenny => ((terrain::river_x(terrain::TWO_PENNY_Y, self.seed) - 2.5) as usize, terrain::TWO_PENNY_Y),
            Place::GreenhouseRuin => { let (x, y) = Building::Greenhouse.site(); (x + 1, y) }
        }
    }

    /// The tile in front of a Millbrook cottage's door (`village_spots` index).
    fn shop_door(&self, i: usize) -> (usize, usize) {
        let (x, y, _) = terrain::village_spots(self.seed)[i];
        (x + 1, y + 1)
    }

    /// Where Tobias is: beside Wren for a scene of his, else in his field by day; indoors at night (None).
    pub fn tobias_xy(&self) -> Option<(f32, f32)> {
        if !self.story.on { return None; }
        if self.story_has(Who::Tobias) { return Some((self.agent.x + 1.4, self.agent.y)); }
        if !self.daytime() || self.storm_now() || !self.story.played(4) { return None; }
        let f = terrain::TOBIAS_FIELD;
        Some((f.0 as f32 + f.2 as f32 * 0.5, (f.1 + f.3) as f32 + 0.6))
    }

    /// Biscuit's spot: on the bench until he decides Wren is his.
    pub fn biscuit_xy(&self) -> (f32, f32) { let (x, y) = decor_site(0); (x as f32 + 0.5, y as f32 + 0.6) }

    fn cond_ok(&self, c: Cond) -> bool {
        match c {
            Cond::After(id) => self.story.played(id),
            Cond::Near(p, r) => { let (x, y) = self.place_xy(p); dist(self.agent.x, self.agent.y, (x, y)) <= r }
            Cond::FromPhase(f) => { let p = self.phase(); p >= f || p < 0.2 }
            Cond::Daytime => self.daytime(),
            Cond::Evening => (0.6..0.95).contains(&self.phase()),
            Cond::BeforePhase(f) => (0.2..f).contains(&self.phase()),
            Cond::Doing(act) => self.agent.task.is_some_and(|t| t.act == act),
            Cond::DayOfYear(d) => self.day_of_year() == d,
            Cond::FromDay(d) => self.day_of_year() >= d,
            Cond::InSeason(s) => self.season() == s,
            Cond::Clear => self.weather == Weather::Sunny,
            Cond::ColdClearNight(t) => {
                // the coldest hour, just before tomorrow's dawn
                let dawn = (self.time / DAY).floor() * DAY + DAY * if self.phase() < 0.2 { 0.2 } else { 1.2 };
                self.weather == Weather::Sunny && self.forecast_temp(dawn - DAY * 0.05) < t
            }
            Cond::TobiasBond(n) => self.story.tobias >= n,
        }
    }

    /// The next scene still to play whose earlier scenes have played (its place may still be far).
    fn next_scene(&self) -> Option<&'static Scene> {
        SCENES.iter().filter(|s| s.id <= STORY_UNTIL && !self.story.played(s.id))
            .find(|s| s.when.iter().all(|&c| !matches!(c, Cond::After(_)) || self.cond_ok(c)))
    }

    /// Where Wren wants to walk for the story today, if anywhere: the place of the next scene, once its time has come.
    pub(super) fn story_goal(&self) -> Option<(usize, usize)> {
        if !self.story.on || self.story.active.is_some() || self.story.waiting.is_some() { return None; }
        let s = self.next_scene()?;
        // its moment has come: everything but the place holds
        if !s.when.iter().all(|&c| matches!(c, Cond::Near(..) | Cond::After(_)) || self.cond_ok(c)) { return None; }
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
        if self.story.active.is_some() { self.story_tick(dt); return; }
        if let Some((id, t)) = self.story.waiting {
            let t = t - dt;
            if t <= 0.0 { self.story_begin(); } else { self.story.waiting = Some((id, t)); }
            return;
        }
        if let Some(s) = self.next_scene().filter(|s| s.when.iter().all(|&c| self.cond_ok(c))) {
            self.story.musing = None;
            self.story.waiting = Some((s.id, WAIT_SECS));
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

    /// Counts down the line on screen and moves on once it has been read. The game calls this with real time while
    /// a scene holds the clock still; headless runs get it through `step_story`.
    pub fn story_tick(&mut self, dt: f32) {
        let Some((id, i, t, a)) = self.story.active else { return };
        let t = t - dt;
        if t > 0.0 { self.story.active = Some((id, i, t, a)); } else { self.story_next(); }
    }

    /// Whether `who` speaks in the scene waiting or playing (the renderer puts them on the map for it).
    pub fn story_has(&self, who: Who) -> bool {
        let id = self.story.active.map(|a| a.0).or(self.story.waiting.map(|w| w.0));
        id.and_then(scene).is_some_and(|s| s.lines.iter().any(|l| l.who == who))
    }

    /// Starts the waiting scene now (the viewer tapped its name, or Wren is in view).
    pub fn story_begin(&mut self) {
        let Some((id, _)) = self.story.waiting.take() else { return };
        let Some(s) = scene(id) else { return };
        let a = self.voice_a();
        match next_line(s, 0, a) {
            Some(j) => self.story.active = Some((s.id, j, line_secs(&s.lines[j]), a)),
            None => self.finish_scene(s, a),
        }
    }

    /// The next line of the scene playing (the viewer tapped Next, or the line was read); the last one ends it.
    pub fn story_next(&mut self) {
        let Some((id, i, _, a)) = self.story.active else { return };
        let Some(s) = scene(id) else { self.story.active = None; return };
        match next_line(s, i + 1, a) {
            Some(j) => self.story.active = Some((id, j, line_secs(&s.lines[j]), a)),
            None => self.finish_scene(s, a),
        }
    }

    /// Skips the rest of the scene playing: it still counts as played and goes in the journal.
    pub fn story_skip(&mut self) {
        if let Some((id, _, _, a)) = self.story.active { if let Some(s) = scene(id) { self.finish_scene(s, a); } }
    }

    /// The scene waiting or playing, for the edge marker: its first speaker with a name.
    pub fn story_speaker(&self) -> Option<Who> {
        let id = self.story.active.map(|a| a.0).or(self.story.waiting.map(|w| w.0))?;
        scene(id)?.lines.iter().map(|l| l.who).find(|w| w.name().is_some())
    }

    /// Where a speaker stands on the map (tile units), if they are on it.
    pub fn speaker_xy(&self, who: Who) -> Option<(f32, f32)> {
        match who {
            Who::Wren => Some((self.agent.x, self.agent.y)),
            Who::Biscuit => Some(self.biscuit_xy()),
            Who::Ezra => { let (x, y) = self.place_xy(Place::PostOffice); Some((x as f32 + 1.7, y as f32 + 0.8)) }
            Who::Tobias => self.tobias_xy(),
            // Millbrook's people gather by the well on the square
            Who::Bea | Who::Pip => {
                let (x, y, _) = terrain::village_spots(self.seed)[6];
                Some((x as f32 + if who == Who::Bea { -1.2 } else { 1.8 }, y as f32 + 0.8))
            }
            Who::Pell | Who::Card | Who::Act => None,
        }
    }

    fn finish_scene(&mut self, s: &Scene, a: bool) {
        self.story.active = None;
        self.story.mark(s.id);
        for e in s.effects {
            match *e {
                Effect::Bond(n) => self.story.bond = (self.story.bond + n).min(10),
                Effect::FeedBiscuit => { self.story.feeding = true; self.story.fed_day = self.day(); self.story.fed += 1; }
                Effect::Warms(n) => self.story.tobias = (self.story.tobias + n).min(10),
                Effect::Seeds(n) => self.agent.seeds += n,
                // the frost check runs once per day number: the night after midnight belongs to tomorrow
                Effect::CoverCrops => self.frost_day = self.day() + u32::from(self.phase() >= 0.5),
                Effect::Flag(f) => self.story.flags |= f,
                Effect::Quilt(q) => self.story.quilt |= q,
                Effect::RepairGreenhouse => if !self.has(Building::Greenhouse) {
                    self.place(Building::Greenhouse);
                    self.say("The greenhouse stands again. Tender crops can grow here on cold days.");
                },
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
