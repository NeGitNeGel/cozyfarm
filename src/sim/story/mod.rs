//! Wren's story: scenes as data (`scenes_y1.rs`), a runner that plays them as speech bubbles and cards, and the
//! small state the save keeps. Later years add scene tables in the same format; ids are append-only.

use super::*;

mod scenes_atlas;
mod scenes_y1;
mod scenes_y2;
pub mod wind;
pub use scenes_atlas::ATLAS_SCENES;
pub use scenes_y1::SCENES;
pub use scenes_y2::SCENES_Y2;

/// Who says a line. Wren and Biscuit speak above their sprites; everyone not on the map yet speaks in the
/// caption bar; `Card` is a letter or note shown on paper; `Act` is a stage direction in the caption bar.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Who { Wren, Biscuit, Pell, Ezra, Card, Act, Tobias, Bea, Pip, Rosalind, Hollis, Nell, Marisol, Theo, Agnes, June }

impl Who {
    /// The speaker's name, shown on every line they say (none for cards and stage directions).
    pub fn name(self) -> Option<&'static str> {
        match self {
            Who::Wren => Some("Wren"), Who::Biscuit => Some("Biscuit"), Who::Ezra => Some("Ezra, the postman"),
            Who::Pell => Some("Pell, the cart driver"), Who::Tobias => Some("Tobias"), Who::Bea => Some("Bea"),
            Who::Pip => Some("Pip"), Who::Rosalind => Some("Rosalind, the baker"), Who::Hollis => Some("Hollis"),
            Who::Nell => Some("Nell"), Who::Marisol => Some("Marisol"), Who::Theo => Some("Theo, Pip's dad"), Who::Agnes => Some("Agnes Thorne"), Who::June => Some("June"), Who::Card | Who::Act => None,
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
    /// The reeds on Stillwater's north shore, with Nell's brother's old boat (the atlas's first new page).
    NorthShore,
    /// Mira's old well at the end of her walk behind the farm.
    OldWell,
}

/// What must hold for a scene to start. All of a scene's conditions must hold.
/// None may read the wind (gusts, trust): a story with no gusts must still reach the finale (see wind.rs).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Cond {
    /// Another scene has played.
    After(u16),
    /// This day of the game or later, counting on through the years.
    FromAbsDay(u32),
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
    /// What Wren is doing right now (their first time with the hoe, say).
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
    /// Rain (or a storm) is falling.
    Rainy,
    /// Wren has left food by Biscuit's bench on at least this many evenings.
    FedEvenings(u32),
    /// The village's Saturday: every seventh day of the year.
    Saturday,
    /// Wren has brought in at least this many harvests.
    Harvested(u32),
    /// The air moves at least this much (0-1): a windy day in a valley that rarely breathes.
    Windy(f32),
    /// At least this many days since another scene played (that scene must have played).
    DaysAfter(u16, u32),
    /// A villager's bond with Wren (one of `FOLK`) is at least this.
    FolkBond(Who, u8),
    /// Biscuit's bond with Wren is at least this.
    BiscuitBond(u8),
    /// Wren has found at least this many of the Whistler's five gears.
    Gears(u32),
    /// Wren has fished at least this many times (practice).
    Fished(u32),
    /// A storm day, or this day of the year or later (a summer without a storm still gets its storm night).
    StormyOrFromDay(u32),
    /// The village's Sunday: the day after its Saturday.
    Sunday,
    /// The air is calm: the wind is at most this much (0-1), for work that can't be done up a ladder in a breeze.
    Calm(f32),
    /// The stores hold this much wood and stone, or it is this day of the year or later (the village lends a hand).
    Stocked(u32, u32, u32),
    /// At least this much wheat in the barn, or this day of the year or later.
    WheatOrFromDay(u32, u32),
}

/// Lasting marks the story leaves (bits of `Story::flags`); append-only like scene ids.
pub const FLAG_FROST_SENSE: u32 = 1; // Biscuit curls by the stove before a frost
pub const FLAG_FROST_BOOK: u32 = 2; // Tobias's Frost Book: Wren reads the cold more closely
/// Squares of the Community Quilt (bits of `Story::quilt`).
pub const QUILT_TOBIAS: u32 = 1; // Tobias's snowflake
pub const QUILT_PIP: u32 = 2; // Pip's kite
pub const QUILT_ROSALIND: u32 = 4; // Rosalind's ear of wheat
pub const QUILT_NELL: u32 = 8; // Nell's bottle
// the winter evening at the Kettle
pub const QUILT_HOLLIS: u32 = 16; // Hollis's gear
pub const QUILT_EZRA: u32 = 32; // Ezra's envelope
pub const QUILT_BEA: u32 = 64; // Bea's teapot
pub const QUILT_WREN: u32 = 128; // a compass rose with a small paw print
pub const QUILT_THORNE: u32 = 256; // Nell keeps a square for the Thornes
pub const FLAG_ORCHARD: u32 = 65536; // Wren has grafted the old orchard across the river
pub const FLAG_GUSTPUP: u32 = 131072; // Pip's puppy, Gust, goes where Pip goes
pub const QUILT_MARISOL: u32 = 512; // Marisol's wind rose
pub const QUILT_ABE: u32 = 1024; // Abe's boat, stitched by June
pub const FLAG_MARBLE: u32 = 4; // Pip's marble, for the Seed Swap
pub const FLAG_FOLLOWS: u32 = 8; // Biscuit has decided Wren is his: he follows her everywhere
pub const FLAG_SCENT: u32 = 16; // Biscuit's nose finds the atlas's new places first (the Scent trail)
pub const FLAG_GAUGE: u32 = 32; // Marisol's wind gauge shows on the panel
pub const FLAG_DIG: u32 = 64; // Biscuit digs where something's buried (Fetch and dig)
pub const FLAG_GUARD: u32 = 128; // Biscuit keeps the crows off the field (Field guard)
pub const FLAG_MILL_OPEN: u32 = 256; // Hollis unlocked the Whistler's door
pub const FLAG_BOAT: u32 = 8192; // Abe's boat floats again
pub const FLAG_APPRENTICE: u32 = 16384; // Pip learns the mill on Saturdays
pub const FLAG_BRIDGE: u32 = 32768; // Two-Penny Bridge stands again
pub const FLAG_MILL_SPUN: u32 = 512; // the sails turned, a second or two, with all five gears in
pub const FLAG_FISHPAL: u32 = 1024; // Biscuit wags at the water when something special is close (Fishing friend)
pub const FLAG_LOAF: u32 = 4096; // Rosalind's mother's recipe, baked again: the Millbrook Loaf
pub const FLAG_HERD: u32 = 2048; // Biscuit herds the chickens in before a storm (a first taste of Herding)
/// Rumor-board jobs (bit numbers in `Story::board`).
pub const JOB_MITTEN: u8 = 0; // Lost: one blue mitten. Probably the goat's fault. - Pip

/// The scene in which Wren meets someone of the valley: from then on they are about on the map.
pub fn first_scene(who: Who) -> Option<u16> {
    Some(match who {
        Who::Ezra => 2, Who::Tobias => 4, Who::Bea => 5, Who::Rosalind | Who::Pip => 6, Who::Hollis => 7, Who::Nell => 8, Who::Marisol => 14,
        Who::Agnes => ACROSS, Who::June => 97, _ => return None,
    })
}

/// Millbrook's people, in the order their bond is packed in `Story::folk` (4 bits each).
pub const FOLK: [Who; 7] = [Who::Ezra, Who::Bea, Who::Rosalind, Who::Pip, Who::Hollis, Who::Nell, Who::Marisol];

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
    /// Pins a job on the rumor board (`JOB_*`).
    PostJob(u8),
    /// Wren finishes a rumor-board job: its note comes down.
    DoneJob(u8),
    /// A villager (one of `FOLK`) warms to Wren by this much.
    Friend(Who, u8),
    /// Adds a quilt square.
    Quilt(u32),
    /// A new page in Mira's atlas (counted in `Story::atlas`).
    AtlasPage,
    /// The greenhouse ruin is mended and stands again.
    RepairGreenhouse,
    /// One of the Whistler's five gears is found.
    Gear,
    /// The mill's repair takes this much wood and stone from the stores (what is there, if less).
    Spend(u32, u32),
    /// Flour from the Whistler's stones.
    Flour(u32),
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
pub const STORY_UNTIL: u16 = 42;

/// Year 2's scenes (`scenes_y2.rs`), up to the last one this build plays.
pub const YEAR2_FIRST: u16 = 80;
pub const YEAR2_UNTIL: u16 = 102;

/// Weekly Atlas pages (`scenes_atlas.rs`) have ids from `ATLAS_FIRST`; this many are open in this build, in
/// order. Each Saturday update adds one scene and raises this by one.
pub const ATLAS_FIRST: u16 = 64;
pub const ATLAS_OPEN: u16 = 0;

/// Every scene this build knows: the story, then the Atlas pages.
pub fn all_scenes() -> impl Iterator<Item = &'static Scene> { SCENES.iter().chain(SCENES_Y2).chain(ATLAS_SCENES) }

/// Whether this build plays the scene yet: the story up to `STORY_UNTIL`, and the Atlas pages opened so far.
// ATLAS_OPEN is zero until the first weekly page is written
#[allow(clippy::absurd_extreme_comparisons)]
pub(crate) fn scene_open(id: u16) -> bool {
    let id = SECOND_DAYS.iter().find(|h| h.0 == id).map_or(id, |h| h.1);
    id <= STORY_UNTIL || (YEAR2_FIRST..=YEAR2_UNTIL).contains(&id) || (id >= ATLAS_FIRST && id - ATLAS_FIRST < ATLAS_OPEN)
}

/// A script scene that runs over two days is two scenes: its second day gets an id from 48 (id, the scene's
/// number), and opens with it.
pub const SECOND_DAYS: &[(u16, u16)] = &[(48, 20), (49, 24), (50, 24), (51, 24), (52, 24), (53, 31), (54, 38), (55, 42)];
/// The finale on the mill hill: the Wind Song, the first morning of the second year.
pub const WIND_SONG: u16 = 55;

/// The second half of Across the Water plays on the Thorne bank: Wren is put there for it and rows back after.
pub const ACROSS: u16 = 53;
/// Every scene that is played over the river (the boat takes Wren there and back).
pub fn over_the_river(id: u16) -> bool { matches!(id, ACROSS | 54 | 81..=83 | 86 | 87 | 90 | 91) }

/// Scene days the save keeps (the newest), for `Cond::DaysAfter`.
pub const DAY_SLOTS: usize = 16;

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
    /// The rumor board: jobs pinned (low 16 bits) and done (high 16 bits).
    pub board: u32,
    /// Bonds with `FOLK`, 4 bits each.
    pub folk: u32,
    /// Pages of Mira's atlas Wren has drawn or found.
    pub atlas: u32,
    /// The Whistler's gears found (of five).
    pub gears: u32,
    /// Fleeces traded from Agnes (Wool for Flour, weekly).
    pub wool: u32,
    /// The day each of the last few scenes played (id, day), newest last, for `Cond::DaysAfter`.
    pub days: Vec<(u16, u32)>,
    /// The wind: gusts Wren has followed (her trust in it), and today's gusts used (on `gust_day`).
    pub trust: u32, pub gust_day: u32, pub gusts_used: u32,
    /// The day Wren last followed a gust (scenes that day start in her lighter voice) and wrote of the wind.
    pub wind_day: u32, pub wind_note_day: u32,
    /// Where the last gust blew (tiles), for the swirl on screen. Not saved.
    pub last_gust: Option<(f32, f32)>,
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
    /// Jobs on the board now: pinned and not yet done.
    pub fn open_jobs(&self) -> u32 { (self.board & 0xffff & !(self.board >> 16)).count_ones() }
    /// A villager's bond with Wren (0-10).
    pub fn friend(&self, who: Who) -> u8 { FOLK.iter().position(|w| *w == who).map_or(0, |i| ((self.folk >> (i * 4)) & 15) as u8) }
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
            self.bond as u32, self.fed, self.fed_day, self.feeding as u32, self.tobias as u32, self.flags, self.quilt, self.board, self.folk, self.atlas, self.trust, self.gust_day, self.gusts_used, self.wind_day, self.gears];
        // then DAY_SLOTS scene days (id << 16 | day, 0 when empty)
        let days = (0..DAY_SLOTS).map(|i| self.days.get(i).map_or(0, |&(id, d)| (id as u32) << 16 | d.min(0xffff)));
        let all: Vec<u32> = fields.into_iter().chain(days).chain([self.wool]).collect(); // 38: wool
        out.push(all.len() as u8);
        for v in all { out.extend_from_slice(&v.to_le_bytes()); }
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
                11 => s.tobias = v as u8, 12 => s.flags = v, 13 => s.quilt = v, 14 => s.board = v, 15 => s.folk = v, 16 => s.atlas = v, 17 => s.trust = v, 18 => s.gust_day = v, 19 => s.gusts_used = v, 20 => s.wind_day = v, 21 => s.gears = v,
                38 => s.wool = v,
                22..=37 if v != 0 => s.days.push(((v >> 16) as u16, v & 0xffff)),
                _ => {}
            }
        }
        // a scene this build doesn't know (a newer save) is simply dropped
        if s.active.is_some_and(|a| scene(a.0).is_none()) { s.active = None; }
        Some(s)
    }
}

pub fn scene(id: u16) -> Option<&'static Scene> { all_scenes().find(|s| s.id == id) }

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
            Place::TobiasDoor => (terrain::TOBIAS.0 + HOUSE_WIDE / 2, terrain::TOBIAS.1 + 1),
            Place::NorthShore => terrain::NORTH_SHORE,
            Place::Whistler => (terrain::WHISTLER.0 + 1, terrain::WHISTLER.1 + 1),
            Place::StillwaterDock => (terrain::STILL_DOCK.0, terrain::STILL_DOCK.1 - 1),
            Place::TwoPenny => ((terrain::river_x(terrain::TWO_PENNY_Y, self.seed) - 2.5) as usize, terrain::TWO_PENNY_Y),
            Place::GreenhouseRuin => { let (x, y) = Building::Greenhouse.site(); (x + 1, y) }
            Place::OldWell => (terrain::OLD_WELL.0, terrain::OLD_WELL.1 + 1),
        }
    }

    /// The tile in front of a Millbrook cottage's door (`village_spots` index).
    fn shop_door(&self, i: usize) -> (usize, usize) {
        let (x, y, _) = terrain::village_spots(self.seed)[i];
        (x + HOUSE_WIDE / 2, y + 1)
    }

    /// The scene waiting or playing, if any.
    pub fn scene_now(&self) -> Option<u16> { self.story.active.map(|a| a.0).or(self.story.waiting.map(|w| w.0)) }

    /// Marisol is in the south: from the swallows' leaving until spring of the second year.
    pub(crate) fn marisol_away(&self) -> bool {
        self.story.played(52) && !self.story.played(85) && self.scene_now() != Some(85) && !(self.scene_now() == Some(52) && self.story_has(Who::Marisol))
    }

    /// Where a scene finds one of Millbrook's people (their walks through an ordinary day are in village.rs): at their post by day once Wren has met them, and for any scene of
    /// theirs, wherever it is. Indoors (None) at night and in storms. Each has a home door and a day spot.
    pub fn folk_xy(&self, who: Who) -> Option<(f32, f32)> {
        if !self.story.on { return None; }
        if !FOLK.contains(&who) { return None; }
        let first = first_scene(who)?;
        // Marisol leaves with the swallows (scene 52) and is back in spring, in the second year
        if who == Who::Marisol && self.marisol_away() { return None; }
        // the others stay on the near bank while Wren is over the river
        // (in Year 2 those who cross with Wren speak beside her)
        if self.scene_now().is_some_and(|s| over_the_river(s) && !(s >= YEAR2_FIRST && self.story_has(who))) { return None; }
        let meeting = self.scene_now() == Some(first) && self.story_has(who);
        // Seed Swap: Bea and Pip run the tables on the square
        if self.scene_now() == Some(10) && self.story_has(who) && matches!(who, Who::Bea | Who::Pip) {
            let (x, y, _) = terrain::village_spots(self.seed)[6];
            return Some((x as f32 + if who == Who::Bea { -1.2 } else { 1.8 }, y as f32 + 0.8));
        }
        // a later scene of theirs (out at the Whistler, the dock, Wren's field): they stand by Wren, each in their spot
        if !meeting && self.story_has(who) && self.story.played(first) {
            let (dx, dy) = match who {
                Who::Ezra => (2.0, 0.4), Who::Bea => (-2.4, 0.6), Who::Rosalind => (2.6, 1.0), Who::Pip => (-0.6, 1.4),
                Who::Hollis => (2.2, -0.6), Who::Nell => (-2.2, -0.6), _ => (0.8, 1.3),
            };
            return Some(self.beside_wren(dx, dy));
        }
        // Marisol flies her kite over Wren's field when she first comes
        if meeting && who == Who::Marisol { return Some(self.beside_wren(1.6, 0.2)); }
        if !meeting && (!self.story.played(first) || !self.daytime() || self.storm_now()) { return None; }
        let (x, y) = match who {
            Who::Pip if self.mill_day() => self.place_xy(Place::Whistler),
            Who::Ezra => self.place_xy(Place::PostOffice),
            Who::Bea => self.place_xy(Place::Kettle),
            Who::Rosalind | Who::Pip => self.place_xy(Place::WarmCrust),
            Who::Hollis => self.place_xy(Place::Whistler),
            // Marisol lodges at Bea's inn
            Who::Marisol => self.place_xy(Place::Kettle),
            _ => self.place_xy(Place::StillwaterDock),
        };
        let (dx, dy) = match who {
            Who::Ezra | Who::Bea => (1.7, 0.8), Who::Rosalind => (-0.7, 0.8), Who::Pip => (1.7, 0.9),
            Who::Hollis => (2.6, 0.6), Who::Marisol => (-1.0, 1.2), _ => (0.5, 1.4),
        };
        Some((x as f32 + dx, y as f32 + dy))
    }

    /// The last plank: the river tiles on the old bridge's row become road, for good (the map is saved).
    pub(crate) fn mend_two_penny(&mut self) {
        self.story.flags |= FLAG_BRIDGE;
        let y = terrain::TWO_PENNY_Y;
        let mid = terrain::river_x(y, self.seed) as usize;
        for x in mid.saturating_sub(4)..(mid + 5).min(MAP_W) {
            if self.tile(x, y) == Tile::Pond { self.map[y * MAP_W + x] = Tile::Path; }
        }
    }

    /// The Thorne bank, just short of the fog, where Agnes waits.
    pub fn far_bank(&self) -> (f32, f32) {
        let y = terrain::THORNE_Y - 4;
        (terrain::river_x(y, self.seed) + 5.0, y as f32)
    }

    /// Where Agnes Thorne is: on her own bank by day once Wren has crossed.
    pub fn agnes_xy(&self) -> Option<(f32, f32)> {
        if !self.story.on { return None; }
        if self.scene_now() == Some(WIND_SONG) { return Some(self.beside_wren(2.8, -0.8)); }
        let out = self.story_has(Who::Agnes) || (self.story.played(ACROSS) && self.daytime() && !self.storm_now());
        // the summer fair brings her to the square
        if matches!(self.scene_now(), Some(92 | 96 | 102)) { return Some(self.beside_wren(-2.0, 0.8)); }
        out.then(|| self.far_bank())
    }

    /// Where Tobias is: beside Wren for a scene of his, else in his field by day; indoors at night (None).
    pub fn tobias_xy(&self) -> Option<(f32, f32)> {
        if !self.story.on { return None; }
        if self.story_has(Who::Tobias) { return Some(self.beside_wren(1.4, 0.0)); }
        if !self.daytime() || self.storm_now() || !self.story.played(4) { return None; }
        let f = terrain::TOBIAS_FIELD;
        Some((f.0 as f32 + f.2 as f32 * 0.5, (f.1 + f.3) as f32 + 0.6))
    }

    /// June, Abe's granddaughter: beside Wren when she has lines, then at Nell's dock by day.
    pub fn june_xy(&self) -> Option<(f32, f32)> {
        if !self.story.on { return None; }
        if self.story_has(Who::June) { return Some(self.beside_wren(1.8, 0.3)); }
        if !self.story.played(97) || !self.daytime() || self.storm_now() { return None; }
        let (x, y) = self.place_xy(Place::StillwaterDock);
        Some((x as f32 - 1.4, y as f32 + 1.4))
    }

    /// Biscuit has decided Wren is his (after the first rain) and goes where she goes.
    pub fn biscuit_follows(&self) -> bool { self.story.on && self.story.flag(FLAG_FOLLOWS) }

    /// Biscuit's spot: on the bench until he decides Wren is his (he follows her up to the Whistler for scene 7).
    pub fn biscuit_xy(&self) -> (f32, f32) {
        // he will not get in the boat: he waits on the north shore
        // he stays on the jetty the first time; later he rides along, eyes shut
        if self.scene_now() == Some(ACROSS) { let (x, y) = terrain::NORTH_SHORE; return (x as f32 + 1.4, y as f32 + 0.6); }
        // up the hill after Wren (scene 7), and out ahead of her to the north shore (scene 13)
        if self.scene_now() == Some(7) { return self.beside_wren(-1.4, 0.3); }
        if self.scene_now() == Some(13) { let (x, y) = terrain::NORTH_SHORE; return (x as f32 + 1.4, y as f32 + 0.6); }
        if self.biscuit_follows() { return self.beside_wren(-1.4, 0.3); }
        let (x, y) = decor_site(0);
        (x as f32 + 0.5, y as f32 + 0.6)
    }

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
            Cond::FromAbsDay(d) => self.day() >= d,
            Cond::InSeason(s) => self.season() == s,
            Cond::Clear => self.weather == Weather::Sunny,
            Cond::ColdClearNight(t) => {
                // the coldest hour, just before tomorrow's dawn
                let dawn = (self.time / DAY).floor() * DAY + DAY * if self.phase() < 0.2 { 0.2 } else { 1.2 };
                self.weather == Weather::Sunny && self.forecast_temp(dawn - DAY * 0.05) < t
            }
            Cond::TobiasBond(n) => self.story.tobias >= n,
            Cond::Rainy => self.raining_now(),
            Cond::FedEvenings(n) => self.story.fed >= n,
            Cond::Saturday => self.day_of_year().is_multiple_of(7),
            Cond::Harvested(n) => self.agent.harvested >= n,
            Cond::Windy(w) => self.wind >= w,
            Cond::DaysAfter(id, n) => self.story.days.iter().any(|&(s, d)| s == id && self.day() >= d + n),
            Cond::FolkBond(who, n) => self.story.friend(who) >= n,
            Cond::BiscuitBond(n) => self.story.bond >= n,
            Cond::Gears(n) => self.story.gears >= n,
            Cond::Fished(n) => self.agent.fish_xp >= n as f32,
            Cond::Sunday => self.day_of_year() % 7 == 1,
            Cond::Calm(w) => self.wind <= w,
            Cond::Stocked(wood, stone, d) => (self.agent.wood >= wood && self.agent.stone >= stone) || self.day_of_year() >= d,
            Cond::WheatOrFromDay(n, d) => self.agent.wheat >= n || self.day_of_year() >= d,
            Cond::StormyOrFromDay(d) => self.weather == Weather::Storm || self.day_of_year() >= d,
        }
    }

    /// Scenes still to play whose moment has come: everything but their place holds. One with a fixed day (a
    /// festival) comes first, since it can't wait; the rest go in script order.
    fn due_scenes(&self) -> Vec<&'static Scene> {
        let mut due: Vec<_> = all_scenes().filter(|s| scene_open(s.id) && !self.story.played(s.id)
            && s.when.iter().all(|&c| matches!(c, Cond::Near(..)) || self.cond_ok(c))).collect();
        due.sort_by_key(|s| !s.when.iter().any(|c| matches!(c, Cond::DayOfYear(_))));
        due
    }

    /// The scene Wren walks toward: the first due one that has a place.
    fn next_scene(&self) -> Option<&'static Scene> {
        self.due_scenes().into_iter().find(|s| s.when.iter().any(|c| matches!(c, Cond::Near(..))))
    }

    /// Where Wren wants to walk for the story today, if anywhere: the place of the next scene, once its time has come.
    pub(super) fn story_goal(&self) -> Option<(usize, usize)> {
        if !self.story.on || self.story.active.is_some() || self.story.waiting.is_some() { return None; }
        let s = self.next_scene()?;
        s.when.iter().find_map(|&c| if let Cond::Near(p, _) = c { Some(self.place_xy(p)) } else { None })
    }

    /// Wren's voice for a scene starting now: A when rested and fed, B when tired or hungry.
    /// (A gust Wren followed today makes it more likely: the wind put her in a lighter mood.)
    fn voice_a(&self) -> bool { self.agent.energy >= 50.0 && self.agent.food >= 40.0 || (self.story.wind_day == self.day() && self.story.trust > 0 && self.agent.energy >= 30.0) }

    /// Today's plan, written at dawn: the story's errand if one waits, else the work most likely to fill the day.
    fn plan_today(&mut self) {
        let plan = if self.story.played(WIND_SONG) && self.day().is_multiple_of(3) { "Morning, wind." }
            else if self.story.feeding && self.story.bond < 3 { "Today: chores, then food by the bench for Biscuit." }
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
            // winter mornings Wren carries Tobias's wood over (only from a comfortable pile)
            if self.story.played(33) && self.season() == Season::Winter && self.agent.wood > 12 { self.agent.wood -= 1; }
            // Hollis's apprentice grinds a sack on Saturdays
            if self.story.flag(FLAG_APPRENTICE) && self.day_of_year().is_multiple_of(7) && self.agent.wheat > 0 { self.agent.wheat -= 1; self.agent.flour += 1; }
            // Wool for Flour: every Saturday after the crossing, two sacks go over and three fleeces come back
            if self.story.played(ACROSS) && self.day_of_year().is_multiple_of(7) {
                self.agent.flour -= self.agent.flour.min(2);
                self.story.wool += 3;
            }
        }
        if self.story.active.is_some() { self.story_tick(dt); return; }
        if let Some((id, t)) = self.story.waiting {
            let t = t - dt;
            if t <= 0.0 { self.story_begin(); } else { self.story.waiting = Some((id, t)); }
            return;
        }
        let ready = self.due_scenes().into_iter().find(|s| s.when.iter().all(|&c| self.cond_ok(c)));
        if let Some(s) = ready {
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
        if id == 42 { self.mend_two_penny(); }
        if over_the_river(id) { let (x, y) = self.far_bank(); (self.agent.x, self.agent.y) = (x - 1.6, y); }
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
            Who::Tobias => self.tobias_xy(),
            Who::Ezra | Who::Bea | Who::Rosalind | Who::Pip | Who::Hollis | Who::Nell | Who::Marisol => self.folk_xy(who),
            Who::Agnes => self.agnes_xy(),
            Who::June => self.june_xy(),
            Who::Pell | Who::Theo | Who::Card | Who::Act => None,
        }
    }

    fn finish_scene(&mut self, s: &Scene, a: bool) {
        self.story.active = None;
        // the wind is recognised in every game; only the tone differs
        if s.id == WIND_SONG { self.wind_journal(if self.story.trust >= 40 { "I knew it. I think I always knew." } else { "All year I thought it was just weather." }); }
        // row home: never leave Wren on the far bank, where no road leads back
        if over_the_river(s.id) { let (x, y) = self.place_xy(if s.id >= YEAR2_FIRST { Place::TwoPenny } else { Place::NorthShore }); (self.agent.x, self.agent.y) = (x as f32, y as f32); self.agent.task = None; }
        self.story.mark(s.id);
        self.story.days.push((s.id, self.day()));
        if self.story.days.len() > DAY_SLOTS { self.story.days.remove(0); }
        for e in s.effects {
            match *e {
                Effect::Bond(n) => self.story.bond = (self.story.bond + n).min(10),
                Effect::FeedBiscuit => { self.story.feeding = true; self.story.fed_day = self.day(); self.story.fed += 1; }
                Effect::Warms(n) => self.story.tobias = (self.story.tobias + n).min(10),
                Effect::Seeds(n) => self.agent.seeds += n,
                // the frost check runs once per day number: the night after midnight belongs to tomorrow
                Effect::CoverCrops => self.frost_day = self.day() + u32::from(self.phase() >= 0.5),
                Effect::Flag(f) => self.story.flags |= f,
                Effect::PostJob(j) => self.story.board |= 1 << j,
                Effect::DoneJob(j) => self.story.board |= 1 << (16 + j),
                Effect::Friend(who, n) => if let Some(i) = FOLK.iter().position(|w| *w == who) {
                    let b = (self.story.friend(who) + n).min(10) as u32;
                    self.story.folk = self.story.folk & !(15 << (i * 4)) | b << (i * 4);
                },
                Effect::Quilt(q) => self.story.quilt |= q,
                Effect::AtlasPage => self.story.atlas += 1,
                Effect::Gear => self.story.gears = (self.story.gears + 1).min(5),
                Effect::Spend(wood, stone) => { self.agent.wood = self.agent.wood.saturating_sub(wood); self.agent.stone = self.agent.stone.saturating_sub(stone); }
                Effect::Flour(n) => self.agent.flour += n,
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
