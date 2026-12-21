//! The viewer is the valley's returning wind. A few gusts a day (more as the valley's Breath grows): each one
//! nudges, never orders. Wren may notice a gust and walk over to see, or be too tired or busy and let it go.
//! A gust never harms, never undoes Wren's work, never locks a scene: it only makes things a little earlier, a
//! little warmer (Wren's lighter voice), and slowly teaches Wren that the wind is someone.
//!
//! Rule for every part: no main scene or story progress depends on a gust. With no gusts at all the story still
//! reaches the finale. Where the Year 1 script lets a gust trigger something, build its fallback with it:
//! - 14 Marisol's kite: no gust -> the first windy day of summer.
//! - 24 fifth gear, sails turn a moment: no gust -> the next windy day.
//! - 27 sails turn for good: Hollis's brake lever starts them anyway; a gust only adds the flour cloud.
//! - 35-37 the journal's stage 3 (about 40 followed gusts) and the Frost Book page: only text changes, both
//!   paths stay in the script; trust never gates a scene, the finale included.
//! - 42 and the scenes where gusts are locked (the storm, Tobias's silence, Ezra's letter, Agnes's first step)
//!   need nothing from the viewer.
//! - 17 the bottle reaches the far shore sooner, 18 the atlas page turns to Thorne Side, 19 the hearth for Bea's song
//!   and 21 Kite Day's doubled gusts: each is flavour on a scene that plays the same without it.
//! - 24 Marisol's gauge needs no gust; 25 First Flour waits for a windy day (the gust only adds the flour cloud);
//!   26 the recipe page turns the same day or the next; 27 the loaf's smell reaches Tobias, or Wren takes him a slice.

use super::*;

/// How far from Wren a gust can be and still be noticed (tiles); Biscuit, who sees the wind, widens it.
pub const NOTICE: f32 = 14.0;
pub const NOTICE_WITH_BISCUIT: f32 = 24.0;
/// Followed gusts at which Wren starts to suspect the wind means something, and then listens on purpose.
pub const SUSPECT: u32 = 15;
pub const TRUST: u32 = 40;

/// What came of a gust.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Gust {
    /// No gusts left today (they come back at dawn).
    NoneLeft,
    /// Too far from Wren to be noticed: it scatters into the valley.
    Unnoticed,
    /// Wren noticed but let it go (tired, hungry or busy) and says so in the journal.
    Ignored,
    /// Wren went to see where it blew.
    Followed,
    /// It blew through a scene that is playing: the rest of it is spoken in the lighter voice.
    Warmed,
    /// A storm is louder than the wind: nothing is spent and nothing is sent.
    Drowned,
}

impl World {
    /// The valley's Breath (0-5): rises with each community repair later in the story.
    pub fn breath(&self) -> u32 { u32::from(self.story.played(21)) + u32::from(self.story.played(25)) + u32::from(self.story.played(30)) + u32::from(self.story.played(37)) + u32::from(self.story.played(42)) }

    /// Gusts the wind has left today (1 at Breath 0, one more per level).
    pub fn gusts_left(&self) -> u32 {
        if !self.story.on { return 0; }
        let used = if self.story.gust_day == self.day() { self.story.gusts_used } else { 0 };
        (1 + self.breath()).saturating_sub(used)
    }

    /// How Wren sees the wind so far (1-3): ordinary weather, a suspicion, trust.
    pub fn awareness(&self) -> u8 {
        if self.story.trust >= TRUST { 3 } else if self.story.trust >= SUSPECT { 2 } else { 1 }
    }

    /// The viewer sends a gust to (x, y) in tiles.
    pub fn gust(&mut self, x: f32, y: f32) -> Gust {
        if self.gusts_left() == 0 { return Gust::NoneLeft; }
        // Tobias's story, Mira's last letter and Agnes's first step are left to silence: nothing is spent
        if matches!(self.scene_now(), Some(36 | 40 | 42 | 84 | 86 | 97 | 99 | 102)) { return Gust::Drowned; }
        if self.storm_now() { self.wind_journal("The storm drowned out the little wind."); return Gust::Drowned; }
        let day = self.day();
        if self.story.gust_day != day { self.story.gust_day = day; self.story.gusts_used = 0; }
        self.story.gusts_used += 1;
        self.story.last_gust = Some((x, y));
        // through a scene that is playing: the rest of it in Wren's lighter voice
        if let Some(a) = self.story.active.as_mut() { a.3 = true; self.story.wind_day = day; return Gust::Warmed; }
        let reach = if self.biscuit_follows() { NOTICE_WITH_BISCUIT } else { NOTICE };
        if dist(self.agent.x, self.agent.y, (x.max(0.0) as usize, y.max(0.0) as usize)) > reach { return Gust::Unnoticed; }
        let a = &self.agent;
        let busy = self.story.waiting.is_some() || matches!(a.task, Some(Task { act: Act::Sleep | Act::Eat | Act::Shelter, .. }));
        if busy || a.energy < 35.0 || a.food < 25.0 {
            self.wind_journal("The wind kept tugging at something today. Not today, wind.");
            return Gust::Ignored;
        }
        let spot = ((x.max(0.0) as usize).min(MAP_W - 1), (y.max(0.0) as usize).min(MAP_H - 1));
        let target = self.stand_near(spot);
        self.agent.task = Some(Task { act: Act::Wander, target, work: Act::Wander.work_time() * 2.0 });
        self.story.trust += 1;
        self.story.wind_day = day;
        let (said, wrote) = match self.awareness() {
            1 => ("Huh. The wind?", "Odd breeze today. I followed it for a bit."),
            2 => ("The wind again. Showing me something?", "The wind keeps turning my head the same way. I'm starting to think it wants something."),
            _ => ("All right, wind. Lead on.", "Biscuit's ears went one way, the wind went the same way. So did I."),
        };
        self.story.musing = Some((said.into(), 1.2));
        self.wind_journal(wrote);
        Gust::Followed
    }

    /// One wind line a day in the journal, at most.
    pub(super) fn wind_journal(&mut self, line: &str) {
        if self.story.wind_note_day != self.day() || self.story.journal.is_empty() {
            self.story.wind_note_day = self.day();
            self.story.journal.push(line.into());
        }
    }
}
