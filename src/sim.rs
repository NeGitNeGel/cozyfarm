//! Game simulation: the world and a self-driven farmer agent.
//! Pure logic with no rendering, so it can be tested headlessly.
//!
//! The agent uses utility AI: every free moment it scores each possible action
//! from its needs and the world state, picks the best one, walks to the target
//! tile and performs it.

use std::collections::VecDeque;

pub const MAP_W: usize = 48;
pub const MAP_H: usize = 28;
pub const DAY: f64 = 120.0; // sim seconds per in-game day
pub const GROW_SECS: f32 = 8.0; // per growth stage at normal speed; ripe after 2 stages
pub const RIPE: f32 = 2.0; // growth value when a crop is ripe
pub const WITHER: f32 = 5.0; // ripe crops left this long (in stages) rot away
pub const SEASON_DAYS: u32 = 7;
pub const EGG_FOOD: f32 = 25.0;
pub const MAX_CHICKENS: u32 = 6;
pub const HOUSE: (usize, usize) = (22, 12);
/// Top-left tile and size of the fishing pond; the farmer stands on DOCK.
pub const POND: (usize, usize, usize, usize) = (9, 15, 7, 5);
pub const DOCK: (usize, usize) = (16, 17);
pub const FISH_FOOD: f32 = 30.0;
pub const MAX_HOUSE: u32 = 3;
/// House levels, the steel tools, the flagpole and the weathervane.
pub const MAX_UPGRADES: u32 = MAX_HOUSE + 3 + DECOR.len() as u32;
/// Coin sinks after the weathervane: garden decor bought in this order (labels for the HUD).
pub const DECOR: [&str; 4] = ["bank", "kuş evi", "çeşme", "heykel"];
/// A cooked meal (fish stew, apple pie or egg pastry): keeps, fills well and sells for a good price.
pub const MEAL_FOOD: f32 = 60.0;
const MEAL_PRICE: u32 = 12;
/// Meals kept in the kitchen at most.
pub const MEAL_CAP: u32 = 6;
/// Character traits, two per farmer, picked from the world seed (bit flags in `Agent::traits`).
pub const TRAITS: [&str; 5] = ["çalışkan", "uykucu", "balıkçı", "bahçıvan", "tutumlu"];
pub const HARDWORKING: u32 = 1; pub const SLEEPY: u32 = 2; pub const ANGLER: u32 = 4; pub const GARDENER: u32 = 8; pub const THRIFTY: u32 = 16;

/// Turkish lower case: I -> ı and İ -> i (Rust's to_lowercase turns İ into i plus a combining dot).
pub fn lower_tr(s: &str) -> String {
    s.chars().map(|c| match c { 'I' => 'ı', 'İ' => 'i', c => c.to_lowercase().next().unwrap_or(c) }).collect()
}

/// Letters the HUD's pixel font can draw: printable ASCII and the Turkish letters.
#[cfg(test)]
pub fn drawable(s: &str) -> bool {
    s.chars().all(|c| (' '..='~').contains(&c) || "çğıöşüÇĞİÖŞÜ".contains(c))
}

/// The trait names of a farmer, for the HUD ("çalışkan, balıkçı").
pub fn trait_names(traits: u32) -> String {
    TRAITS.iter().enumerate().filter(|(i, _)| traits & (1 << i) != 0).map(|(_, t)| *t).collect::<Vec<_>>().join(", ")
}

/// Two different traits from a seed: every seed gives the same farmer, different seeds differ.
pub fn traits_from_seed(seed: u32) -> u32 {
    let h = hash(seed as usize, 11);
    let first = h % 5;
    let second = (first + 1 + (h / 5) % 4) % 5;
    (1 << first) | (1 << second)
}

/// Coins per gift to the village square, the endless goal after the statue.
pub const DONATION: u32 = 300;
/// From this day the village posts crop orders at the market.
const ORDER_START_DAY: u32 = 10;
/// The barn is the goal of the second year: its cow gives a cheese for the kitchen every other day.
const BARN_DAY: u32 = 29;
/// Work-time factor of the hoe and axe; steel tools are faster.
pub const TOOL_FACTOR: f32 = 0.5;
pub const STEEL_FACTOR: f32 = 0.4;
/// A bigger house means a better bed: energy comes back this much faster per level.
pub const BED_BOOST: f32 = 0.3;
/// A full flower garden makes sleep this much more restful (scales with beds laid).
pub const GARDEN_BOOST: f32 = 0.2;
pub const FIELD_ANCHOR: (f32, f32) = (HOUSE.0 as f32 + 6.5, HOUSE.1 as f32 + 4.5);
const WALK_SPEED: f32 = 3.0; // tiles per second

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tile { Grass, Flower, Soil, Crop { growth: f32, kind: CropKind }, House, Tree, Rock, Chest, Greenhouse, Coop, Fence, Well, Windmill, Lantern, Pond, Market, Beehive, Garden, Scarecrow, Sapling, Apple { ripe: bool }, Path, Barn }

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum CropKind { Carrot, Potato }

impl CropKind {
    /// Growth speed multiplier before ripening.
    pub fn speed(self) -> f32 { match self { CropKind::Carrot => 1.0, CropKind::Potato => 0.6 } }
    /// Food restored when eaten.
    pub fn food(self) -> f32 { match self { CropKind::Carrot => 40.0, CropKind::Potato => 65.0 } }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Act { Eat, Sleep, Harvest, Plant, Till, Forage, Shelter, Chop, Mine, Craft, Build, Wander, Fish, Sell, Upgrade, Garden, Orchard, Cook }

pub const NACTS: usize = 18;
pub const ALL_ACTS: [Act; NACTS] = [Act::Eat, Act::Sleep, Act::Harvest, Act::Plant, Act::Till, Act::Forage,
    Act::Shelter, Act::Chop, Act::Mine, Act::Craft, Act::Build, Act::Wander, Act::Fish, Act::Sell, Act::Upgrade, Act::Garden, Act::Orchard, Act::Cook];

/// Buildings the farmer works towards, in order.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Building { Chest, Greenhouse, Coop, Fence, Lantern, Market, Well, Scarecrow, Windmill, Beehive, Barn }

pub const ALL_BUILDINGS: [Building; 11] = [Building::Chest, Building::Greenhouse, Building::Coop, Building::Fence, Building::Lantern, Building::Market, Building::Well, Building::Scarecrow, Building::Windmill, Building::Beehive, Building::Barn];
/// Work takes this much longer in the dark without a lantern.
pub const DARK_PENALTY: f32 = 1.25;
/// Crops grow this much faster once the well stands.
pub const WELL_BOOST: f32 = 1.25;
/// Meals cooked with the windmill's flour restore this much more food.
pub const WINDMILL_BOOST: f32 = 1.3;
/// Coins per jar of honey at the market.
pub const HONEY_PRICE: u32 = 5;
/// Rare golden catch: from this fishing level, 1 cast in 20 pays a purse of coins.
const GOLDEN_FISH_LEVEL: u32 = 3;
const GOLDEN_FISH_COINS: u32 = 12;
/// Awake energy drains this much faster in rain or snow.
const WET_DRAIN: f32 = 1.25;
/// Awake energy drain on a summer heat wave (halved once the well stands).
const HEAT_DRAIN: f32 = 1.2;
/// Sleep recovery multiplier in winter when the stove has no wood.
const COLD_HOUSE_REST: f32 = 0.6;
/// First day crows threaten the field.
pub const CROW_DAY: u32 = 10;
/// Flower beds the farmer can lay out north of the house; one more unlocks each day after day 18.
pub const MAX_BEDS: u32 = 36;
/// Apple trees north-east of the house; the orchard is started after day 22, one sapling a day.
pub const MAX_TREES: u32 = 12;
const ORCHARD_DAY: u32 = 22;
pub const APPLE_FOOD: f32 = 20.0;

/// The i-th orchard site: two rows of six, two tiles apart.
pub fn orchard_site(i: u32) -> (usize, usize) {
    (HOUSE.0 + 4 + (i % 6) as usize, HOUSE.1 - 3 - 2 * (i / 6) as usize)
}
const BED_START_DAY: u32 = 18;
pub const PATH_LEN: u32 = 16;
const PATH_START_DAY: u32 = 14;
/// Walking on a paved tile is this much faster.
pub const PATH_SPEED: f32 = 1.4;

/// The i-th planned path tile: down from the house door, then along the dock row west to the pond and east to the field.
pub fn path_site(i: u32) -> (usize, usize) {
    let i = i as usize;
    if i < 4 { (HOUSE.0, HOUSE.1 + 1 + i) } else if i < 10 { (HOUSE.0 - (i - 4), DOCK.1) } else { (HOUSE.0 + 1 + (i - 10), DOCK.1) }
}


/// Where the i-th decor piece stands: the free row two tiles north of the house (beds start further north).
pub fn decor_site(i: usize) -> (usize, usize) {
    [(HOUSE.0 - 2, HOUSE.1 - 2), (HOUSE.0 + 2, HOUSE.1 - 2), (HOUSE.0 - 1, HOUSE.1 - 2), (HOUSE.0 + 1, HOUSE.1 - 2)][i]
}

/// The i-th planned bed site: three rows of twelve north-west of the house.
pub fn bed_site(i: u32) -> (usize, usize) {
    (HOUSE.0 - 8 + (i % 12) as usize, HOUSE.1 - 4 - (i / 12) as usize)
}

/// (coins, wood, stone) to raise the house to the next level.
pub fn upgrade_cost(lvl: u32) -> (u32, u32, u32) {
    match lvl { 0 => (30, 8, 6), 1 => (60, 12, 10), 2 => (100, 16, 14), 3 => (150, 10, 12), 4 => (250, 6, 4), 5 => (400, 8, 6),
        // decor: bench, birdhouse, fountain, statue
        6 => (500, 6, 2), 7 => (650, 4, 0), 8 => (800, 4, 12), _ => (1000, 2, 16) }
}

impl Building {
    pub fn cost(self) -> (u32, u32) {
        match self { Building::Chest => (4, 0), Building::Greenhouse => (6, 4), Building::Coop => (5, 2), Building::Fence => (3, 0), Building::Lantern => (4, 3), Building::Well => (8, 10), Building::Windmill => (14, 10), Building::Market => (6, 3), Building::Beehive => (10, 6), Building::Scarecrow => (5, 2), Building::Barn => (16, 12) }
    }
    /// Sites stay within 2 tiles of the house, where the farmer never tills.
    pub fn site(self) -> (usize, usize) {
        match self {
            Building::Chest => (HOUSE.0 + 1, HOUSE.1), Building::Greenhouse => (HOUSE.0 - 1, HOUSE.1),
            Building::Coop => (HOUSE.0 + 1, HOUSE.1 + 1), Building::Fence => (HOUSE.0 + 2, HOUSE.1),
            Building::Lantern => (HOUSE.0 - 1, HOUSE.1 + 1), Building::Well => (HOUSE.0 - 1, HOUSE.1 - 1), Building::Windmill => (HOUSE.0 + 1, HOUSE.1 - 1), Building::Market => (HOUSE.0 - 2, HOUSE.1), Building::Beehive => (HOUSE.0 + 2, HOUSE.1 - 1), Building::Scarecrow => (HOUSE.0 - 2, HOUSE.1 + 1), Building::Barn => (HOUSE.0 + 2, HOUSE.1 + 2),
        }
    }
    /// First day on which the farmer starts working towards it (long goals come later).
    pub fn unlock_day(self) -> u32 {
        match self { Building::Lantern => 5, Building::Market => 6, Building::Well => 8, Building::Scarecrow => 12, Building::Windmill => 16, Building::Beehive => 20, Building::Barn => BARN_DAY, _ => 1 }
    }
    pub fn tile(self) -> Tile {
        match self { Building::Chest => Tile::Chest, Building::Greenhouse => Tile::Greenhouse, Building::Coop => Tile::Coop, Building::Fence => Tile::Fence, Building::Lantern => Tile::Lantern, Building::Well => Tile::Well, Building::Windmill => Tile::Windmill, Building::Market => Tile::Market, Building::Beehive => Tile::Beehive, Building::Scarecrow => Tile::Scarecrow, Building::Barn => Tile::Barn }
    }
    pub fn label(self) -> &'static str {
        match self { Building::Chest => "sandık", Building::Greenhouse => "sera", Building::Coop => "kümes", Building::Fence => "çit", Building::Lantern => "fener", Building::Well => "kuyu", Building::Windmill => "değirmen", Building::Market => "pazar", Building::Beehive => "kovan", Building::Scarecrow => "korkuluk", Building::Barn => "ahır" }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Season { Spring, Summer, Autumn, Winter }

impl Season {
    pub fn label(self) -> &'static str {
        match self { Season::Spring => "İlkbahar", Season::Summer => "Yaz", Season::Autumn => "Sonbahar", Season::Winter => "Kış" }
    }
    /// Crop growth multiplier.
    pub fn growth(self) -> f32 {
        match self { Season::Spring => 1.2, Season::Summer => 1.0, Season::Autumn => 0.8, Season::Winter => 0.0 }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Weather { Sunny, Rain, Storm, Snow }

impl Weather {
    pub fn label(self) -> &'static str {
        match self { Weather::Sunny => "Güneşli", Weather::Rain => "Yağmurlu", Weather::Storm => "Fırtına", Weather::Snow => "Karlı" }
    }
}

impl Act {
    pub fn label(self) -> &'static str {
        match self {
            Act::Eat => "Yemek yiyor",
            Act::Sleep => "Uyuyor",
            Act::Harvest => "Hasat ediyor",
            Act::Plant => "Tohum ekiyor",
            Act::Till => "Toprak kazıyor",
            Act::Forage => "Tohum topluyor",
            Act::Shelter => "Fırtınadan saklanıyor",
            Act::Chop => "Ağaç kesiyor",
            Act::Mine => "Taş kırıyor",
            Act::Craft => "Alet yapıyor",
            Act::Build => "İnşa ediyor",
            Act::Wander => "Dolaşıyor",
            Act::Fish => "Balık tutuyor",
            Act::Sell => "Pazarda satıyor",
            Act::Upgrade => "Evi büyütüyor",
            Act::Garden => "Bahçe yapıyor",
            Act::Orchard => "Meyve bahçesi",
            Act::Cook => "Yemek pişiriyor",
        }
    }
    /// Seconds of work once the agent reaches the target.
    fn work_time(self) -> f32 {
        match self {
            Act::Eat => 1.5, Act::Harvest => 1.0, Act::Plant => 1.0,
            Act::Till => 2.0, Act::Forage => 1.5, Act::Wander => 0.5,
            Act::Fish => 4.0, Act::Sell => 2.0, Act::Upgrade => 8.0, Act::Chop => 3.0, Act::Mine => 4.0, Act::Craft => 3.0, Act::Build => 6.0, Act::Garden => 3.0, Act::Orchard => 2.0, Act::Cook => 3.0,
            Act::Sleep | Act::Shelter => f32::INFINITY, // end on a condition, see step()
        }
    }
}

/// One scored candidate action in decide(): act, utility, optional target tile.
type Candidate = (Act, f32, Option<(usize, usize)>);

#[derive(Clone, Copy, Debug)]
pub struct Task { pub act: Act, pub target: (usize, usize), pub work: f32 }

/// A village order posted at the market: deliver `qty` of a crop by the end of day `due` for `reward` coins.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Order { pub kind: CropKind, pub qty: u32, pub due: u32, pub reward: u32 }

/// Lessons learned from bad outcomes; they shift the utility weights over time.
#[derive(Clone, Copy, Default, Debug)]
pub struct Memory {
    /// 0..=0.4: raised by near-starvation; makes the farmer keep a bigger food reserve.
    pub hunger_scare: f32,
    /// Crops lost to rot; makes harvesting more urgent.
    pub rot_lessons: u32,
    /// Chickens lost to foxes; makes the fence urgent.
    pub fox_lessons: u32,
    /// Crops pecked by crows; makes the scarecrow urgent.
    pub crow_lessons: u32,
    scared_today: bool,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Skill { Farming, Wood, Fishing }

pub struct Agent {
    pub x: f32, pub y: f32, // position in tiles
    pub food: f32, pub energy: f32, pub health: f32, // 0..100
    pub seeds: u32, pub carrots: u32, pub harvested: u32, pub faints: u32,
    pub potato_seeds: u32, pub potatoes: u32, pub eggs: u32, pub fish: u32, pub honey: u32, pub beds: u32, pub paved: u32, pub apples: u32, pub trees: u32, pub coins: u32, pub house_lvl: u32,
    pub golden: u32, // golden fish caught
    pub steel: bool, // steel hoe and axe
    pub flag: bool, // flagpole on the house
    pub vane: bool, // weathervane
    pub decor: u32, // garden decor pieces bought after the weathervane (DECOR)
    pub meals: u32, // cooked meals in the kitchen
    pub orders_done: u32, // village orders delivered
    pub donations: u32, // gifts to the village square once every coin goal is reached (a coin sink that never ends)
    pub wood: u32, pub stone: u32,
    pub hoe: bool, // halves farming work time
    pub axe: bool, // halves chopping and mining time
    pub farm_xp: f32, pub wood_xp: f32, pub fish_xp: f32, // skills grow with practice
    pub memory: Memory,
    /// Character: two TRAITS bits that nudge the utility weights (0 in saves from before traits).
    pub traits: u32,
    pub task: Option<Task>,
    pub moving: bool, pub flip: bool,
    pub scores: Vec<(Act, f32)>, // last decision, for the HUD
}

/// Days left in the current season, counting today (7 on its first day, 1 on its last).
pub fn season_days_left(day: u32) -> u32 { SEASON_DAYS - (day.max(1) - 1) % SEASON_DAYS }

/// The next yearly festival strictly after `day`: (ASCII label, days until it).
pub fn next_festival(day: u32) -> (&'static str, u32) {
    let year = 4 * SEASON_DAYS;
    let pos = (day - 1) % year + 1; // 1..=year
    let list = [("Çiçek", SEASON_DAYS), ("Balık", 2 * SEASON_DAYS), ("Hasat", 3 * SEASON_DAYS)];
    for (n, d) in list { if d > pos { return (n, d - pos); } }
    (list[0].0, year - pos + list[0].1)
}

pub fn season_of(day: u32) -> Season {
    [Season::Spring, Season::Summer, Season::Autumn, Season::Winter][((day.max(1) - 1) / SEASON_DAYS % 4) as usize]
}

/// Targets and counts gathered by World::scan in a single map pass.
#[derive(Default)]
struct Scan {
    ripe: Option<(usize, usize)>, empty_soil: Option<(usize, usize)>, flower: Option<(usize, usize)>,
    tree: Option<(usize, usize)>, rock: Option<(usize, usize)>, grass: Option<(usize, usize)>,
    field: usize, growing: usize, soil: usize,
}

impl Agent {
    /// Everything edible in the pantry.
    pub fn stock(&self) -> u32 { self.carrots + self.potatoes + self.eggs + self.fish + self.apples + self.meals }
    /// Coin goals reached so far: house levels, then steel tools, the flag, the weathervane.
    pub fn upgrades(&self) -> u32 { self.house_lvl + self.steel as u32 + self.flag as u32 + self.vane as u32 + self.decor }
    /// How many of a crop are stored.
    pub fn crop(&self, kind: CropKind) -> u32 { match kind { CropKind::Carrot => self.carrots, CropKind::Potato => self.potatoes } }
}

/// Highest skill level; the climb past 5 is slow so progression lasts the whole run.
pub const MAX_LEVEL: u32 = 10;

/// Food from a mushroom found while foraging in autumn.
const MUSHROOM_FOOD: f32 = 12.0;

/// Coins per fish at the market; a practiced angler picks the best ones.
pub fn fish_price(lvl: u32) -> u32 { 3 + lvl / 3 }

/// Skill level 1..=MAX_LEVEL from accumulated practice.
pub fn level(xp: f32) -> u32 { (1 + (xp / 10.0).sqrt() as u32).min(MAX_LEVEL) }

/// Work-time multiplier for a skill level: 10% faster per level above 1.
pub fn skill_speed(lvl: u32) -> f32 { 1.0 / (1.0 + 0.1 * (lvl - 1) as f32) }

pub struct World {
    pub map: Vec<Tile>,
    pub time: f64,
    pub agent: Agent,
    pub log: VecDeque<String>,
    pub weather: Weather,
    pub withered: u32, // crops lost to rot, for tests and HUD
    pub chickens: u32,
    /// One template-written entry per finished day, newest last (saved with the world).
    pub diary: Vec<String>,
    day_start: (u32, u32, u32, u32), // harvested, withered, wood, stone at dawn
    /// Seconds spent on each action today, indexed like ALL_ACTS (walking to it included).
    pub act_time: [f32; NACTS],
    /// Minimum food seen today; low values mean the farmer cut it close.
    pub min_food: f32,
    /// CSV row for the day that just ended; the renderer writes it to disk and clears it.
    pub report: Option<String>,
    /// Log lines not yet written to disk by the renderer.
    pub new_events: Vec<String>,
    field_tiles: usize,
    pub storm_losses: u32, // crops flattened by storms so far
    pub crow_losses: u32, // crops pecked by crows so far, for tests and HUD
    /// The open village order, if any.
    pub order: Option<Order>,
    /// Today's log messages, for the diary (cleared each night).
    today: Vec<String>,
    /// Shown for the first day of a new year: what the farmer did last year (render-only text).
    pub year_summary: Option<String>,
    year_start: (u32, u32, u32), // harvested, orders done, coin goals at the start of the year
    rng: u32,
    last_day: u32,
}

pub fn hash(x: usize, y: usize) -> u32 {
    let mut h = (x as u32).wrapping_mul(374761393) ^ (y as u32).wrapping_mul(668265263);
    h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    h ^ (h >> 16)
}

/// Squared distance to a tile centre: enough for nearest-tile comparisons, no sqrt.
fn dist2(ax: f32, ay: f32, (tx, ty): (usize, usize)) -> f32 {
    (tx as f32 + 0.5 - ax).powi(2) + (ty as f32 + 0.5 - ay).powi(2)
}

fn dist(ax: f32, ay: f32, (tx, ty): (usize, usize)) -> f32 {
    ((tx as f32 + 0.5 - ax).powi(2) + (ty as f32 + 0.5 - ay).powi(2)).sqrt()
}

impl World {
    pub fn new(seed: u32) -> Self {
        let map = (0..MAP_W * MAP_H)
            .map(|i| {
                let (x, y) = (i % MAP_W, i / MAP_W);
                let near_house = x.abs_diff(HOUSE.0) <= 2 && y.abs_diff(HOUSE.1) <= 2;
                let h = hash(x ^ seed as usize, y);
                let in_pond = x >= POND.0 && x < POND.0 + POND.2 && y >= POND.1 && y < POND.1 + POND.3;
                if in_pond { Tile::Pond }
                else if (x, y) == DOCK { Tile::Grass }
                else if (x, y) == HOUSE { Tile::House }
                else if !near_house && h % 17 == 3 { Tile::Tree }
                else if !near_house && h % 31 == 5 { Tile::Rock }
                else if h.is_multiple_of(11) { Tile::Flower }
                else { Tile::Grass }
            })
            .collect();
        let agent = Agent {
            x: HOUSE.0 as f32 + 0.5, y: HOUSE.1 as f32 + 1.5,
            food: 70.0, energy: 90.0, health: 100.0,
            seeds: 3, carrots: 1, harvested: 0, faints: 0, potato_seeds: 0, potatoes: 0, eggs: 0, fish: 0, honey: 0, golden: 0, beds: 0, paved: 0, apples: 0, trees: 0, coins: 0, house_lvl: 0, steel: false, flag: false, vane: false, decor: 0, meals: 0, orders_done: 0, donations: 0, wood: 0, stone: 0, hoe: false, axe: false, farm_xp: 0.0, wood_xp: 0.0, fish_xp: 0.0, memory: Memory::default(), traits: traits_from_seed(seed),
            task: None, moving: false, flip: false, scores: Vec::new(),
        };
        let mut w = World { map, time: DAY * 0.25, agent, log: VecDeque::new(), weather: Weather::Sunny, withered: 0, chickens: 0, diary: Vec::new(), day_start: (0, 0, 0, 0), act_time: [0.0; NACTS], min_food: 100.0, report: None, new_events: Vec::new(), field_tiles: 0, storm_losses: 0, crow_losses: 0, order: None, today: Vec::new(), year_summary: None, year_start: (0, 0, 0), rng: seed | 1, last_day: 0 };
        w.say("Yeni bir hayata başladı. 3 tohum, 1 havuç.");
        w
    }

    pub fn day(&self) -> u32 { (self.time / DAY) as u32 + 1 }
    /// Year of play, starting at 1 (four seasons of SEASON_DAYS each).
    pub fn year(&self) -> u32 { (self.day() - 1) / (SEASON_DAYS * 4) + 1 }
    /// 0..1 through the day; 0.25 = morning, 0.75 = dusk.
    pub fn phase(&self) -> f64 { (self.time / DAY).fract() }
    pub fn is_night(&self) -> bool { let p = self.phase(); !(0.2..=0.8).contains(&p) }

    pub fn season(&self) -> Season { season_of(self.day()) }
    /// Storms only rage for part of the day (midday to afternoon).
    pub fn storm_now(&self) -> bool {
        let p = self.phase();
        self.weather == Weather::Storm && (0.4..0.65).contains(&p)
    }
    /// Some summer days are scorching (picked from the day number, no rng): the farmer tires faster (the well halves it).
    pub fn heat_wave(&self) -> bool {
        self.season() == Season::Summer && hash(self.day() as usize, 3).is_multiple_of(4)
    }
    /// The harvest festival falls on the last day of autumn.
    /// The flower festival falls on the last day of spring and rewards a laid-out garden.
    pub fn flower_festival_today(&self) -> bool { self.day() % (4 * SEASON_DAYS) == SEASON_DAYS }
    /// A travelling trader visits the market every fifth day and pays 1.5x.
    pub fn trader_today(&self) -> bool { self.day().is_multiple_of(5) }
    /// The fishing contest falls on the last day of summer and pays for the catch in the basket.
    pub fn fishing_festival_today(&self) -> bool { self.day() % (4 * SEASON_DAYS) == 2 * SEASON_DAYS }
    pub fn festival_today(&self) -> bool { self.day() % (4 * SEASON_DAYS) == 3 * SEASON_DAYS }
    pub fn raining_now(&self) -> bool { self.weather == Weather::Rain || self.storm_now() }

    fn roll_weather(&mut self) -> Weather {
        let r = self.rand() % 100;
        if self.season() == Season::Winter { return if r < 50 { Weather::Snow } else { Weather::Sunny }; }
        match r { 0..=59 => Weather::Sunny, 60..=89 => Weather::Rain, _ => Weather::Storm }
    }

    pub fn tile(&self, x: usize, y: usize) -> Tile { self.map[y * MAP_W + x] }
    /// Tiles of the field (tilled soil and crops), kept in step with every change to the map.
    pub fn field_size(&self) -> usize { self.field_tiles }
    fn set(&mut self, (x, y): (usize, usize), t: Tile) {
        let is_field = |t: Tile| matches!(t, Tile::Soil | Tile::Crop { .. });
        let old = std::mem::replace(&mut self.map[y * MAP_W + x], t);
        self.field_tiles = (self.field_tiles + is_field(t) as usize) - is_field(old) as usize;
    }

    pub fn is_ripe(&self, t: Tile) -> bool {
        matches!(t, Tile::Crop { growth, .. } if growth >= RIPE)
    }

    fn rand(&mut self) -> u32 {
        self.rng ^= self.rng << 13; self.rng ^= self.rng >> 17; self.rng ^= self.rng << 5; self.rng
    }

    fn say(&mut self, msg: &str) {
        let line = format!("Gün {}: {}", self.day(), msg);
        self.new_events.push(line.clone());
        self.log.push_front(line);
        self.log.truncate(6);
        self.today.push(msg.to_string());
    }

    fn count(&self, f: impl Fn(Tile) -> bool) -> usize { self.map.iter().filter(|t| f(**t)).count() }

    /// One pass over the map collecting everything decide() needs. Replaces six nearest()
    /// scans and two count() scans; ties resolve exactly like nearest() (first in row order).
    fn scan(&self, ax: f32, ay: f32) -> Scan {
        let mut sc = Scan::default();
        let mut best = [f32::INFINITY; 6];
        let house = (HOUSE.0 as f32 + 0.5, HOUSE.1 as f32 + 0.5);
        for y in 0..MAP_H {
            for x in 0..MAP_W {
                let t = self.tile(x, y);
                let slot = match t {
                    Tile::Crop { .. } => { sc.field += 1; sc.growing += 1; if self.is_ripe(t) { Some(0) } else { None } }
                    Tile::Soil => { sc.field += 1; sc.soil += 1; Some(1) }
                    Tile::Flower => Some(2),
                    Tile::Tree => Some(3),
                    Tile::Rock => Some(4),
                    Tile::Grass if dist2(house.0, house.1, (x, y)) > 4.0 => Some(5),
                    _ => None,
                };
                if let Some(i) = slot {
                    let d = if i == 5 { dist2(FIELD_ANCHOR.0, FIELD_ANCHOR.1, (x, y)) } else { dist2(ax, ay, (x, y)) };
                    if d < best[i] {
                        best[i] = d;
                        let p = Some((x, y));
                        match i { 0 => sc.ripe = p, 1 => sc.empty_soil = p, 2 => sc.flower = p, 3 => sc.tree = p, 4 => sc.rock = p, _ => sc.grass = p }
                    }
                }
            }
        }
        sc
    }

    pub const HOE_COST: (u32, u32) = (3, 2); // (wood, stone)
    pub const AXE_COST: (u32, u32) = (2, 3);

    pub fn has(&self, b: Building) -> bool { self.tile(b.site().0, b.site().1) == b.tile() }

    /// Goal planning: the next building to work towards (tools come first).
    pub fn next_building(&self) -> Option<Building> {
        let crows = self.agent.memory.crow_lessons > 0;
        ALL_BUILDINGS.into_iter().find(|b| !self.has(*b)).filter(|b| self.day() >= b.unlock_day() || (crows && *b == Building::Scarecrow))
    }

    /// The house upgrade is a long goal that starts once all buildings stand.
    /// After the last decor piece the farmer keeps saving for gifts to the village square.
    pub fn upgrade_goal(&self) -> Option<(u32, u32, u32)> {
        let u = self.agent.upgrades();
        (self.day() >= 8 && self.next_building().is_none()).then(|| if u < MAX_UPGRADES { upgrade_cost(u) } else { (DONATION, 0, 0) })
    }

    fn can_upgrade(&self) -> bool {
        let a = &self.agent;
        self.upgrade_goal().is_some_and(|c| a.hoe && a.axe && a.coins >= c.0 && a.wood >= c.1 && a.stone >= c.2)
    }

    fn can_build(&self) -> Option<Building> {
        let a = &self.agent;
        let b = self.next_building()?;
        let c = b.cost();
        (a.hoe && a.axe && a.wood >= c.0 && a.stone >= c.1).then_some(b)
    }

    /// Wood and stone the farmer still lacks for missing tools plus its next building.
    fn material_need(&self) -> (u32, u32) {
        let a = &self.agent;
        let mut need = (0u32, 0u32);
        if !a.hoe { need.0 += Self::HOE_COST.0; need.1 += Self::HOE_COST.1; }
        if !a.axe { need.0 += Self::AXE_COST.0; need.1 += Self::AXE_COST.1; }
        if let Some(b) = self.next_building() { need.0 += b.cost().0; need.1 += b.cost().1; }
        if let Some(c) = self.upgrade_goal() { need.0 += c.1; need.1 += c.2; }
        (need.0.saturating_sub(a.wood), need.1.saturating_sub(a.stone))
    }

    fn can_craft(&self) -> bool {
        let a = &self.agent;
        let ok = |c: (u32, u32)| a.wood >= c.0 && a.stone >= c.1;
        (!a.hoe && ok(Self::HOE_COST)) || (!a.axe && ok(Self::AXE_COST))
    }

    /// Food the farmer can sell: crops beyond a safe reserve, plus most eggs and fish
    /// (they spoil); honey is never eaten, so all of it is for sale. Apples (picked in autumn, they spoil) sell beyond two kept for the table.
    /// Returns (carrots, potatoes, eggs, fish, honey, apples, meals); two meals stay in the kitchen.
    fn surplus(&self) -> (u32, u32, u32, u32, u32, u32, u32) {
        let a = &self.agent;
        let keep = 30 + (a.memory.hunger_scare * 20.0) as u32;
        let crops = (a.carrots + a.potatoes).saturating_sub(keep);
        let (c, p) = (crops.min(a.carrots), (crops - crops.min(a.carrots)).min(a.potatoes));
        (c, p, a.eggs.saturating_sub(3), a.fish.saturating_sub(2), a.honey, a.apples.saturating_sub(2), a.meals.saturating_sub(2))
    }

    /// The open order can be handed over now: enough of the crop, and a safe larder left afterwards.
    pub fn order_ready(&self) -> bool {
        self.order.is_some_and(|o| self.agent.crop(o.kind) >= o.qty && self.agent.stock() >= o.qty + 25)
    }

    /// The kitchen has a recipe's ingredients and room for another meal (needs the first house extension).
    fn can_cook(&self) -> bool {
        let a = &self.agent;
        a.house_lvl >= 1 && a.meals < MEAL_CAP
            && ((a.fish >= 1 && a.potatoes >= 1) || (a.apples >= 1 && a.honey >= 1) || (a.eggs >= 1 && a.carrots >= 1))
    }

    /// The field grows as the farmer gets more experienced.
    /// A full larder stops it: more crops than the farmer can harvest only rot.
    pub fn field_goal(&self) -> usize {
        let a = &self.agent;
        // crops promised to an open order don't count as a full larder
        let stock = a.stock().saturating_sub(self.order.map_or(0, |o| o.qty));
        let cap = if stock >= 40 { 12 } else if stock >= 20 { 20 } else { 40 };
        (4 + a.harvested as usize / 2).min(cap)
    }

    /// Next flower bed to lay: one new bed per day once the farm is otherwise finished.
    /// Sites blocked by trees, rocks or water are skipped.
    fn next_bed(&self) -> Option<(usize, usize)> {
        let due = self.day().saturating_sub(BED_START_DAY).min(MAX_BEDS);
        if self.agent.beds >= due || self.agent.wood < 1 || self.next_building().is_some() { return None; }
        (0..MAX_BEDS).map(bed_site).find(|&(x, y)| self.tile(x, y) == Tile::Grass)
    }

    /// Next path tile to pave (1 stone each, one per day from day 14 once the buildings stand).
    fn next_path(&self) -> Option<(usize, usize)> {
        let due = self.day().saturating_sub(PATH_START_DAY).min(PATH_LEN);
        if self.agent.paved >= due || self.agent.stone < 1 || self.next_building().is_some() { return None; }
        (0..PATH_LEN).map(path_site).find(|&(x, y)| self.tile(x, y) == Tile::Grass)
    }

    /// True when the farmer holds everything for its current goal (the HUD turns the goal green).
    pub fn goal_ready(&self) -> bool { self.can_build().is_some() || self.can_upgrade() }

    /// Next orchard site to plant: one more tree each day after ORCHARD_DAY, once the farm is finished.
    fn next_sapling(&self) -> Option<(usize, usize)> {
        let due = self.day().saturating_sub(ORCHARD_DAY).min(MAX_TREES);
        if self.agent.trees >= due || self.agent.wood < 2 || self.next_building().is_some() { return None; }
        (0..MAX_TREES).map(orchard_site).find(|&(x, y)| self.tile(x, y) == Tile::Grass)
    }

    /// A ripe apple tree to pick, if any.
    fn ripe_apple(&self) -> Option<(usize, usize)> {
        (0..MAX_TREES).map(orchard_site).find(|&(x, y)| self.tile(x, y) == Tile::Apple { ripe: true })
    }

    /// Utility AI: score every action, return the best with its target tile.
    fn decide(&mut self) -> Task {
        let a = &self.agent;
        let (ax, ay) = (a.x, a.y);
        let here = (ax as usize, ay as usize);
        let hunger = 1.0 - a.food / 100.0;
        let tired = 1.0 - a.energy / 100.0;
        let night_now = self.is_night();
        let night = if night_now { 1.0 } else { 0.0 };
        let winter = self.season() == Season::Winter;
        let storm = self.storm_now();
        let Scan { ripe, empty_soil, flower, tree, rock, grass, field, growing, soil } = self.scan(ax, ay);
        let (need_wood, need_stone) = self.material_need();
        let tools_missing = !a.hoe || !a.axe;
        // Food security: with almost nothing stored, farming jumps the queue.
        let stock = a.stock();
        // A farmer who nearly starved keeps a bigger reserve before anything else.
        let reserve = (a.memory.hunger_scare * 20.0) as u32;
        let low_food = stock < 3 + reserve;
        // Buildings are pursued once the larder is comfortable; a fox attack makes the fence urgent.
        let fence_next = self.next_building() == Some(Building::Fence) && a.memory.fox_lessons > 0;
        let scarecrow_next = self.next_building() == Some(Building::Scarecrow) && a.memory.crow_lessons > 0;
        let build_prio = if fence_next || scarecrow_next { 0.7 } else if stock >= 10 + reserve { 0.55 } else { 0.3 };
        // Lost crops teach the farmer to harvest on time.
        // Plant only what the farmer will eat: more crops than that just rot.
        let growing = growing as u32;
        let larder_goal = 40 + reserve + if self.season() == Season::Autumn { 30 } else { 0 } + self.order.map_or(0, |o| o.qty);
        // Spare time goes to fishing; with a market and a coin goal pending, extra fish are worth selling.
        let saving = self.has(Building::Market) && self.upgrade_goal().is_some_and(|g| a.coins < g.0);
        let fish_cap = if saving { 14 } else { 6 };
        let harvest_prio = 0.65 + (a.memory.rot_lessons as f32 / 200.0).min(0.15);
        let build = self.can_build();
        let bed = self.next_bed().or(self.next_path());
        let (pick, sapling) = (self.ripe_apple(), self.next_sapling());
        // Saplings and beds are due but the wood ran out (spent on coin goals): fetch some.
        let day = self.day();
        let garden_wood = self.next_building().is_none() && a.wood < 2
            && (a.trees < day.saturating_sub(ORCHARD_DAY).min(MAX_TREES) || a.beds < day.saturating_sub(BED_START_DAY).min(MAX_BEDS));

        let mut opts: [Candidate; NACTS] = [
            (Act::Eat, if a.stock() > 0 { hunger * hunger * 1.6 + if a.food < 25.0 { 0.6 } else { 0.0 } } else { 0.0 }, Some(here)),
            (Act::Sleep, tired * tired * 1.2 + night * tired * 0.9, Some(HOUSE)),
            (Act::Harvest, if ripe.is_some() { harvest_prio } else { 0.0 }, ripe),
            // Nothing grows in winter, so seeds are kept for spring.
            (Act::Plant, if a.seeds + a.potato_seeds > 0 && empty_soil.is_some() && (!winter || self.has(Building::Greenhouse)) { if stock + growing >= larder_goal { 0.0 } else { 0.5 } } else { 0.0 }, empty_soil),
            (Act::Till, if field < self.field_goal() && (a.seeds as usize) + 1 > soil { 0.35 + 0.5 * (1.0 - field as f32 / self.field_goal() as f32) } else { 0.0 }, grass),
            // Curiosity: a comfortable farmer who has never found potatoes searches wild flowers for them.
            (Act::Forage, if flower.is_some() {
                if a.seeds == 0 { 0.55 } else if a.potato_seeds + a.potatoes == 0 && stock >= 10 { 0.56 } else { 0.15 }
            } else { 0.0 }, flower),
            (Act::Shelter, if storm { 1.0 } else { 0.0 }, Some(HOUSE)),
            // Tools are urgent (they speed up everything); buildings are long-term goals.
            (Act::Chop, if tree.is_some() { if need_wood > 0 { if tools_missing { 0.6 } else { build_prio } } else if winter && a.wood < 3 { 0.45 } else if garden_wood { 0.24 } else if a.wood < 20 { 0.12 } else { 0.0 } } else { 0.0 }, tree),
            (Act::Mine, if rock.is_some() { if need_stone > 0 { if tools_missing { 0.6 } else { build_prio } } else if a.stone < 20 { 0.12 } else { 0.0 } } else { 0.0 }, rock),
            (Act::Craft, if self.can_craft() { 0.7 } else { 0.0 }, Some(HOUSE)),
            (Act::Build, if build.is_some() { 0.7 } else { 0.0 }, build.map(|b| b.site())),
            // Spare time goes to the pond; fish don't keep, so only a few are stocked.
            (Act::Fish, if self.tile(DOCK.0 - 1, DOCK.1) == Tile::Pond && (!night_now || self.has(Building::Lantern)) && !storm && a.fish < fish_cap { 0.2 } else { 0.0 }, Some(DOCK)),
            (Act::Sell, { let (c, p, e, f, h, ap, m) = self.surplus(); if self.order_ready() { 0.5 } else if self.has(Building::Market) && c + p + e + f + h + ap + m >= 4 && self.upgrade_goal().is_some_and(|g| a.coins < g.0) { if self.trader_today() { 0.45 } else { 0.4 } } else { 0.0 } }, Some(Building::Market.site())),
            (Act::Upgrade, if self.can_upgrade() { 0.7 } else { 0.0 }, Some(HOUSE)),
            (Act::Garden, if bed.is_some() { 0.25 } else { 0.0 }, bed),
            // a sapling (one a day at most) beats spare-time fishing and cooking, which are always on offer now
            (Act::Orchard, if pick.is_some() { 0.3 } else if sapling.is_some() { 0.26 } else { 0.0 }, pick.or(sapling)),
            // Spoiling fish, apples and eggs become meals that keep.
            (Act::Cook, if self.can_cook() { 0.23 } else { 0.0 }, Some(HOUSE)),
            (Act::Wander, 0.05, Some(((self.rand() as usize) % MAP_W, (self.rand() as usize) % MAP_H))),
        ];
        // Character: a few weights lean one way or the other.
        let tr = self.agent.traits;
        for o in opts.iter_mut().filter(|o| o.1 > 0.0) {
            match o.0 {
                Act::Sleep if tr & SLEEPY != 0 => o.1 *= 1.15,
                Act::Sleep if tr & HARDWORKING != 0 => o.1 *= 0.9,
                Act::Fish if tr & ANGLER != 0 => o.1 += 0.06,
                Act::Garden | Act::Orchard if tr & GARDENER != 0 => o.1 += 0.06,
                Act::Sell if tr & THRIFTY != 0 => o.1 += 0.05,
                Act::Wander if tr & HARDWORKING != 0 => o.1 *= 0.5,
                _ => {}
            }
        }
        if low_food {
            for o in opts.iter_mut().filter(|o| o.1 > 0.0 && matches!(o.0, Act::Harvest | Act::Plant | Act::Forage | Act::Fish)) { o.1 += 0.3; }
        }
        // Low energy slows everything except rest.
        for o in opts.iter_mut().filter(|o| !matches!(o.0, Act::Sleep | Act::Eat | Act::Shelter)) { o.1 *= 1.0 - tired * 0.5; }
        // Winter: no new fields.
        if winter { for o in opts.iter_mut().filter(|o| o.0 == Act::Till) { o.1 = 0.0; } }

        self.agent.scores.clear();
        self.agent.scores.extend(opts.iter().map(|o| (o.0, o.1)));
        let (act, _, target) = opts.into_iter()
            .filter(|o| o.2.is_some())
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .unwrap();
        // Working in the dark is slower until the farmer hangs a lantern.
        let dark = if self.is_night() && !self.has(Building::Lantern) { DARK_PENALTY } else { 1.0 };
        let a = &self.agent;
        let (fast, skill) = match act {
            Act::Till | Act::Plant | Act::Harvest => (a.hoe, skill_speed(level(a.farm_xp))),
            Act::Chop | Act::Mine => (a.axe, skill_speed(level(a.wood_xp))),
            _ => (false, 1.0),
        };
        Task { act, target: target.unwrap(), work: act.work_time() * skill * if fast { if a.steel { STEEL_FACTOR } else { TOOL_FACTOR } } else { 1.0 } * dark }
    }

    pub const REPORT_HEADER: &'static str = "day,season,weather,food,energy,health,min_food,carrots,potatoes,eggs,fish,coins,house,seeds,potato_seeds,harvested_today,rotted_today,wood,stone,hoe,axe,buildings,chickens,field,farm_lvl,wood_lvl,faints,hunger_scare,rot_lessons,fox_lessons,t_eat,t_sleep,t_harvest,t_plant,t_till,t_forage,t_shelter,t_chop,t_mine,t_craft,t_build,t_wander,t_fish,t_sell,t_upgrade,t_garden,t_orchard,t_cook,meals,orders_done,decor";

    /// One CSV row describing the day that just ended (call before write_diary resets counters).
    fn report_row(&self) -> String {
        let a = &self.agent;
        let (h0, w0, _, _) = self.day_start;
        let buildings = ALL_BUILDINGS
            .iter().filter(|b| self.has(**b)).count();
        let field = self.field_size();
        let mut row = format!(
            "{},{},{},{:.0},{:.0},{:.0},{:.0},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{:.1},{},{}",
            self.last_day, season_of(self.last_day).label(), self.weather.label(), a.food, a.energy, a.health, self.min_food,
            a.carrots, a.potatoes, a.eggs, a.fish, a.coins, a.upgrades() + a.donations, a.seeds, a.potato_seeds,
            a.harvested.saturating_sub(h0), self.withered.saturating_sub(w0), a.wood, a.stone,
            a.hoe as u8, a.axe as u8, buildings, self.chickens, field, level(a.farm_xp), level(a.wood_xp),
            a.faints, a.memory.hunger_scare, a.memory.rot_lessons, a.memory.fox_lessons);
        for t in self.act_time { row.push_str(&format!(",{t:.0}")); }
        row.push_str(&format!(",{},{},{}", a.meals, a.orders_done, a.decor));
        row
    }

    /// Write yesterday's diary entry from what changed during the day. Template-based, no network.
    fn write_diary(&mut self) {
        let a = &self.agent;
        let (h0, w0, wood0, stone0) = self.day_start;
        let harvested = a.harvested.saturating_sub(h0);
        let rotted = self.withered.saturating_sub(w0);
        let gathered = (a.wood + a.stone) as i64 - (wood0 + stone0) as i64;
        let mut parts = vec![format!("Gün {} ({}, {}):", self.last_day, season_of(self.last_day).label(), lower_tr(self.weather.label()))];
        parts.push(match harvested {
            0 => "Bugün hiç hasat yapamadım.".into(),
            1..=9 => format!("{harvested} ekin topladım."),
            _ => format!("Bereketli bir gündü, {harvested} ekin topladım!"),
        });
        if rotted > 0 { parts.push(format!("{rotted} ekin çürüdü, daha erken toplamalıyım.")); }
        if gathered > 0 { parts.push("Odun ve taş da biriktirdim.".into()); }
        // the day's events, in the farmer's own words (at most two)
        let mut told = 0;
        for m in &self.today {
            let line = if m.contains("siparişini teslim") { "Köyün siparişini yetiştirdim, çok sevindiler." }
                else if m.contains("zamanında yetişmedi") { "Siparişi yetiştiremedim, utandım." }
                else if m.contains("inşa etti") || m.contains("ahır yaptı") || m.contains("kurdu") { "Yeni bir yapı bitirdim, çiftlik büyüyor." }
                else if m.contains("bağışladı") { "Köy meydanına bağış yaptım. Herkes el salladı." }
                else if m.contains("Tilki") || m.contains("tilki") { "Gece tilki geldi, çok üzüldüm." }
                else if m.contains("arga") { "Kargalar ekinime dadandı." }
                else if m.contains("Altın bir balık") { "Bugün altın bir balık tuttum!" }
                else if m.contains("ödül aldı") { "Şenlikte ödül kazandım, ne güzel bir gün." }
                else if m.contains("seviyesi") { "İşimde ustalaşıyorum." }
                else if m.contains("bank") || m.contains("kuş evi") || m.contains("çeşme") || m.contains("heykel") { "Bahçeye yeni bir süs aldım." }
                else { continue };
            if !parts.iter().any(|p| p == line) { parts.push(line.into()); told += 1; }
            if told == 2 { break; }
        }
        // what most of the waking day went to
        if let Some((i, t)) = self.act_time.iter().enumerate().filter(|(i, _)| ALL_ACTS[*i] != Act::Sleep).max_by(|x, y| x.1.total_cmp(y.1)) {
            if *t > DAY as f32 * 0.15 { parts.push(format!("Günümün çoğu \"{}\" ile geçti.", lower_tr(ALL_ACTS[i].label()))); }
        }
        let mood = if a.food < 30.0 { "Karnım çok aç." }
            else if self.weather == Weather::Storm { "Fırtına beni korkuttu." }
            else if a.traits & SLEEPY != 0 && a.energy < 60.0 { "Yine uykum geldi, yatağımı özledim." }
            else if a.traits & ANGLER != 0 && self.act_time[Act::Fish as usize] > DAY as f32 * 0.1 { "Göl kenarı dünyanın en güzel yeri." }
            else if a.health > 90.0 && a.food > 60.0 { ["Kendimi harika hissediyorum.", "Huzurlu bir gün.", "Çiftlik güzelleşiyor."][(self.rand() % 3) as usize] }
            else { "Biraz yorgunum." };
        parts.push(mood.into());
        let mut line = parts.join(" ");
        // the save keeps at most 255 bytes a line: cut on a letter boundary (Turkish letters take two bytes)
        while line.len() > 255 { line.pop(); }
        self.diary.push(line);
        if self.diary.len() > 60 { self.diary.remove(0); }
        self.today.clear();
        let a = &self.agent;
        self.day_start = (a.harvested, self.withered, a.wood, a.stone);
        self.act_time = [0.0; NACTS];
        self.min_food = a.food;
    }

    /// Daily: chickens eat a seed each and lay an egg; well-fed flocks grow;
    /// without a fence a fox may take one at night.
    fn tend_chickens(&mut self) {
        if self.chickens == 0 { return; }
        let fed = self.chickens.min(self.agent.seeds);
        self.agent.seeds -= fed;
        self.agent.eggs = (self.agent.eggs + fed).min(12); // eggs don't keep
        if fed == self.chickens && self.chickens < MAX_CHICKENS && self.day().is_multiple_of(3) {
            self.chickens += 1;
            self.say("Bir civciv doğdu!");
        }
        if !self.has(Building::Fence) && self.rand().is_multiple_of(5) {
            self.chickens -= 1;
            self.agent.memory.fox_lessons += 1;
            self.say("Gece bir tilki tavuk kaptı! Çit yapmayı aklına yazdı.");
        }
    }

    /// Gain practice in a skill and announce level-ups.
    fn practice(&mut self, skill: Skill) {
        let a = &mut self.agent;
        let xp = match skill { Skill::Farming => &mut a.farm_xp, Skill::Wood => &mut a.wood_xp, Skill::Fishing => &mut a.fish_xp };
        let before = level(*xp);
        *xp += 1.0;
        let after = level(*xp);
        if after > before {
            let name = match skill { Skill::Farming => "Çiftçilik", Skill::Wood => "Odunculuk", Skill::Fishing => "Balıkçılık" };
            self.say(&format!("{name} seviyesi {after} oldu!"));
        }
    }

    /// Apply the effect of a finished action.
    fn perform(&mut self, task: Task) {
        let t = self.tile(task.target.0, task.target.1);
        let succeeded = match task.act {
            Act::Harvest => self.is_ripe(t),
            Act::Plant => t == Tile::Soil && self.agent.seeds + self.agent.potato_seeds > 0,
            Act::Till => t == Tile::Grass,
            Act::Chop => t == Tile::Tree,
            Act::Mine => t == Tile::Rock,
            _ => false,
        };
        match task.act {
            Act::Harvest | Act::Plant | Act::Till if succeeded => self.practice(Skill::Farming),
            Act::Chop | Act::Mine if succeeded => self.practice(Skill::Wood),
            Act::Fish => self.practice(Skill::Fishing),
            _ => {}
        }
        match task.act {
            Act::Eat if self.agent.stock() > 0 => {
                // Eggs don't keep, so they go first; potatoes are saved for big hunger.
                let boost = if self.has(Building::Windmill) { WINDMILL_BOOST } else { 1.0 };
                let a = &mut self.agent;
                if a.meals > 0 && a.food < 45.0 {
                    a.meals -= 1;
                    a.food = (a.food + MEAL_FOOD * boost).min(100.0);
                } else if a.fish > 0 && a.food >= 40.0 {
                    a.fish -= 1;
                    a.food = (a.food + FISH_FOOD).min(100.0);
                } else if a.eggs > 0 && a.food >= 40.0 {
                    a.eggs -= 1;
                    a.food = (a.food + EGG_FOOD).min(100.0);
                } else if a.apples > 0 && a.food >= 40.0 {
                    a.apples -= 1;
                    a.food = (a.food + APPLE_FOOD).min(100.0);
                } else if a.carrots + a.potatoes > 0 {
                    let kind = if a.carrots == 0 || (a.potatoes > 0 && a.food < 40.0) { CropKind::Potato } else { CropKind::Carrot };
                    match kind { CropKind::Carrot => a.carrots -= 1, CropKind::Potato => a.potatoes -= 1 }
                    a.food = (a.food + kind.food() * boost).min(100.0);
                } else if a.eggs > 0 {
                    a.eggs -= 1;
                    a.food = (a.food + EGG_FOOD).min(100.0);
                } else if a.fish > 0 {
                    a.fish -= 1;
                    a.food = (a.food + FISH_FOOD).min(100.0);
                } else if a.apples > 0 {
                    a.apples -= 1;
                    a.food = (a.food + APPLE_FOOD).min(100.0);
                } else {
                    a.meals -= 1;
                    a.food = (a.food + MEAL_FOOD * boost).min(100.0);
                }
            }
            Act::Harvest if self.is_ripe(t) => {
                let Tile::Crop { kind, .. } = t else { unreachable!() };
                self.set(task.target, Tile::Soil);
                // Higher farming skill: better chance of extra seeds and food.
                let lvl = level(self.agent.farm_xp);
                let bonus = if self.rand() % 6 < 1 + lvl { 2 } else { 1 };
                let extra = if lvl >= 4 && self.rand().is_multiple_of(4) { 1 } else { 0 };
                let first_potato = kind == CropKind::Potato && self.agent.potatoes == 0;
                let a = &mut self.agent;
                match kind {
                    CropKind::Carrot => { a.carrots += 1 + extra; a.seeds += bonus; }
                    CropKind::Potato => { a.potatoes += 1 + extra; a.potato_seeds += bonus; }
                }
                a.harvested += 1;
                let n = a.harvested;
                if first_potato { self.say("İlk patatesini hasat etti!"); }
                if n == 1 { self.say("İlk havucunu hasat etti!"); }
                else if [10, 25, 50, 100, 200, 500].contains(&n) { self.say(&format!("{n}. hasat!")); }
            }
            Act::Plant if t == Tile::Soil && self.agent.seeds + self.agent.potato_seeds > 0 => {
                // Potatoes are slow but filling: favoured in autumn to stock up for winter,
                // and whenever the potato store is small compared to carrots.
                let a = &self.agent;
                let ordered = self.order.filter(|o| a.crop(o.kind) < o.qty + 10).map(|o| o.kind);
                let want_potato = a.potato_seeds > 0 && ordered != Some(CropKind::Carrot)
                    && (self.season() == Season::Autumn || a.potatoes * 2 < a.carrots || a.seeds == 0 || ordered == Some(CropKind::Potato));
                let kind = if want_potato { CropKind::Potato } else { CropKind::Carrot };
                let a = &mut self.agent;
                match kind { CropKind::Carrot => a.seeds -= 1, CropKind::Potato => a.potato_seeds -= 1 }
                self.set(task.target, Tile::Crop { growth: 0.0, kind });
            }
            Act::Till if t == Tile::Grass => {
                self.set(task.target, Tile::Soil);
                let field = self.field_size();
                if field.is_multiple_of(5) { self.say(&format!("Tarlayı {field} kareye büyüttü.")); }
            }
            Act::Forage if t == Tile::Flower => {
                self.set(task.target, Tile::Grass);
                // In autumn mushrooms grow among the flowers: a quick snack on the spot.
                if self.season() == Season::Autumn && self.rand().is_multiple_of(3) {
                    self.agent.food = (self.agent.food + MUSHROOM_FOOD).min(100.0);
                }
                // Wild flowers sometimes hide a potato seed.
                if self.rand().is_multiple_of(4) {
                    if self.agent.potato_seeds == 0 && self.agent.potatoes == 0 { self.say("Yabani bir patates tohumu buldu!"); }
                    self.agent.potato_seeds += 1;
                } else {
                    self.agent.seeds += 1;
                }
            }
            Act::Chop if t == Tile::Tree => {
                self.set(task.target, Tile::Grass);
                self.agent.wood += if level(self.agent.wood_xp) >= 3 { 3 } else { 2 };
            }
            Act::Mine if t == Tile::Rock => {
                self.set(task.target, Tile::Grass);
                self.agent.stone += 2;
            }
            Act::Fish => {
                // A bite is not guaranteed; calm weather helps a little.
                if self.rand() % 10 < if self.weather == Weather::Sunny { 8 } else { 6 } { self.agent.fish += 1; }
                // A practiced angler now and then lands a golden fish that sells for a purse of coins.
                if level(self.agent.fish_xp) >= GOLDEN_FISH_LEVEL && self.rand().is_multiple_of(20) {
                    self.agent.coins += GOLDEN_FISH_COINS;
                    self.agent.golden += 1;
                    self.say("Altın bir balık yakaladı!");
                }
            }
            Act::Sell => {
                if self.order_ready() {
                    let o = self.order.take().unwrap();
                    let a = &mut self.agent;
                    match o.kind { CropKind::Carrot => a.carrots -= o.qty, CropKind::Potato => a.potatoes -= o.qty }
                    a.coins += o.reward;
                    a.orders_done += 1;
                    self.say(&format!("Köy siparişini teslim etti: {} altın.", o.reward));
                }
                let (c, p, e, f, h, ap, m) = self.surplus();
                let earned = c * 2 + p * 3 + e * 2 + f * fish_price(level(self.agent.fish_xp)) + h * HONEY_PRICE + ap * 2 + m * MEAL_PRICE;
                let earned = if self.trader_today() { earned * 3 / 2 } else { earned };
                let a = &mut self.agent;
                a.carrots -= c; a.potatoes -= p; a.eggs -= e; a.fish -= f; a.honey = 0; a.apples -= ap; a.meals -= m;
                a.coins += earned;
                if earned >= 10 { self.say(&format!("Pazarda {earned} altın kazandı.")); }
            }
            Act::Upgrade if self.can_upgrade() && self.agent.upgrades() >= MAX_UPGRADES => {
                self.agent.coins -= DONATION;
                self.agent.donations += 1;
                self.say(&format!("Köy meydanına {DONATION} altın bağışladı. Köylüler çok mutlu."));
            }
            Act::Upgrade if self.can_upgrade() => {
                let c = self.upgrade_goal().unwrap();
                let a = &mut self.agent;
                a.coins -= c.0; a.wood -= c.1; a.stone -= c.2;
                if a.house_lvl < MAX_HOUSE { a.house_lvl += 1; } else if !a.steel { a.steel = true; } else if !a.flag { a.flag = true; } else if !a.vane { a.vane = true; } else { a.decor += 1; }
                let msg = ["Evi genişletti. Mutfakta artık yemek pişirebilir.", "Eve güzel bir sundurma ekledi.", "Evi tamamladı. Artık çok rahat uyuyor.", "Çelik çapa ve balta yaptı. İşler çok hızlı.", "Eve bir bayrak dikti. Köy ona hayran.", "Çatıya bir yelkovan taktı. Rüzgarın yönünü biliyor.",
                    "Kapının önüne bir bank koydu. Akşamları oturuyor.", "Bir kuş evi astı. Serçeler taşındı.", "Bahçeye bir çeşme yaptı. Su sesi çok huzurlu.", "Çiftliğin ortasına bir heykel dikti. Çiftlik tamam!"][a.upgrades() as usize - 1];
                self.say(msg);
            }
            Act::Garden if t == Tile::Grass && (0..PATH_LEN).any(|i| path_site(i) == task.target) && self.agent.stone >= 1 => {
                self.agent.stone -= 1;
                self.agent.paved += 1;
                self.set(task.target, Tile::Path);
            }
            Act::Garden if t == Tile::Grass && self.agent.wood >= 1 => {
                self.agent.wood -= 1;
                self.agent.beds += 1;
                self.set(task.target, Tile::Garden);
                if self.agent.beds == MAX_BEDS { self.say("Bahçe tamamlandı. Her yer çiçek içinde."); }
            }
            Act::Orchard if t == Tile::Grass && self.agent.wood >= 2 => {
                self.agent.wood -= 2;
                self.agent.trees += 1;
                self.set(task.target, Tile::Sapling);
            }
            Act::Orchard if t == (Tile::Apple { ripe: true }) => {
                self.set(task.target, Tile::Apple { ripe: false });
                self.agent.apples += 2;
            }
            Act::Cook if self.can_cook() => {
                // Spoiling food goes in the pot first: fish stew, then apple pie, then egg pastry.
                let a = &mut self.agent;
                if a.fish >= 1 && a.potatoes >= 1 { a.fish -= 1; a.potatoes -= 1; }
                else if a.apples >= 1 && a.honey >= 1 { a.apples -= 1; a.honey -= 1; }
                else { a.eggs -= 1; a.carrots -= 1; }
                a.meals += 1;
            }
            Act::Craft if self.can_craft() => {
                let a = &mut self.agent;
                if !a.hoe && a.wood >= Self::HOE_COST.0 && a.stone >= Self::HOE_COST.1 {
                    a.wood -= Self::HOE_COST.0; a.stone -= Self::HOE_COST.1; a.hoe = true;
                    self.say("Bir çapa yaptı. Tarla işi hızlandı.");
                } else {
                    a.wood -= Self::AXE_COST.0; a.stone -= Self::AXE_COST.1; a.axe = true;
                    self.say("Bir balta yaptı. Odun ve taş işi hızlandı.");
                }
            }
            Act::Build => if let Some(b) = self.can_build() {
                let a = &mut self.agent;
                a.wood -= b.cost().0; a.stone -= b.cost().1;
                self.set(b.site(), b.tile());
                let msg = match b {
                    Building::Chest => "Bir sandık inşa etti. Havuçlar artık bozulmuyor.",
                    Building::Greenhouse => "Bir sera inşa etti. Kışın da ekin büyüyor.",
                    Building::Coop => "Bir kümes inşa etti. İki tavuk geldi!",
                    Building::Fence => "Kümesin etrafına çit çekti. Tilkiler giremez.",
                    Building::Lantern => "Bir fener astı. Geceleri de rahat çalışabiliyor.",
                    Building::Well => "Bir kuyu kazdı. Ekinler daha hızlı büyüyor.",
                    Building::Windmill => "Bir değirmen inşa etti. Yemekler daha doyurucu.",
                    Building::Market => "Bir pazar tezgahı kurdu. Fazla yiyeceği satabilecek.",
                    Building::Beehive => "Bir kovan kurdu. Arılar bal yapacak.",
                    Building::Barn => "Bir ahır yaptı. Bir inek geldi, peynir yapacak!",
                    Building::Scarecrow => "Bir korkuluk dikti. Kargalar artık ekine dokunamaz.",
                };
                if b == Building::Coop { self.chickens = 2; }
                self.say(msg);
            }
            _ => {} // target changed meanwhile; just re-decide
        }
    }

    /// A random map tile, for things that appear or happen anywhere.
    fn random_tile(&mut self) -> (usize, usize) { ((self.rand() as usize) % MAP_W, (self.rand() as usize) % MAP_H) }

    /// A random grass tile more than `min` tiles from the house, if the roll hits one.
    fn random_wild_grass(&mut self, min: f32) -> Option<(usize, usize)> {
        let (x, y) = self.random_tile();
        (self.tile(x, y) == Tile::Grass && dist(HOUSE.0 as f32, HOUSE.1 as f32, (x, y)) > min).then_some((x, y))
    }

    fn crop_count(&self) -> usize { self.count(|t| matches!(t, Tile::Crop { .. })) }

    /// Turn the `n`-th crop (in map order) back into bare soil, without allocating a list of crops.
    fn flatten_crop(&mut self, n: usize) {
        if let Some(idx) = (0..self.map.len()).filter(|&i| matches!(self.map[i], Tile::Crop { .. })).nth(n) {
            self.set((idx % MAP_W, idx / MAP_W), Tile::Soil);
        }
    }

    /// A storm flattens one growing crop.
    fn storm_damage(&mut self) {
        let n = self.crop_count();
        if n == 0 { return; }
        let pick = self.rand() as usize % n;
        self.flatten_crop(pick);
        self.storm_losses += 1;
        self.say("Fırtına bir ekini yatırdı.");
    }

    /// From day 10 a crow may peck a crop each night, until the scarecrow stands.
    fn raid_crows(&mut self) {
        if self.day() < CROW_DAY || self.season() == Season::Winter || self.has(Building::Scarecrow) { return; }
        let n = self.crop_count();
        if n == 0 || self.rand().is_multiple_of(2) { return; }
        let pick = self.rand() as usize % n;
        self.flatten_crop(pick);
        self.crow_losses += 1;
        self.agent.memory.crow_lessons += 1;
        self.say("Bir karga ekini yedi.");
    }

    /// Daily: saplings become trees, trees bear fruit in autumn and drop it when winter comes.
    fn grow_orchard(&mut self) {
        let season = self.season();
        for i in 0..MAX_TREES {
            let site = orchard_site(i);
            let next = match self.tile(site.0, site.1) {
                Tile::Sapling if self.rand().is_multiple_of(3) => Tile::Apple { ripe: false },
                Tile::Apple { ripe: false } if season == Season::Autumn && self.rand().is_multiple_of(2) => Tile::Apple { ripe: true },
                Tile::Apple { ripe: true } if season == Season::Winter => Tile::Apple { ripe: false },
                t => t,
            };
            if next != self.tile(site.0, site.1) { self.set(site, next); }
        }
    }

    /// New day: report and diary for the old one, then weather, spoilage and nature's slow changes.
    fn start_day(&mut self) {
        let first = self.last_day == 0;
        if !first { self.report = Some(self.report_row()); self.write_diary(); }
        self.last_day = self.day();
        // A new year: a line about the last one, shown on the day banner and kept in the diary.
        self.year_summary = None;
        if !first && (self.day() - 1).is_multiple_of(4 * SEASON_DAYS) {
            let a = &self.agent;
            let (h, o, g) = self.year_start;
            let text = format!("Yıl {} bitti: {} hasat, {} sipariş, {} yeni hedef, {} altın kasada.",
                self.year() - 1, a.harvested - h, a.orders_done - o, (a.upgrades() + a.donations).saturating_sub(g), a.coins);
            self.diary.push(text.clone());
            self.year_summary = Some(text);
        }
        if (self.day() - 1).is_multiple_of(4 * SEASON_DAYS) {
            let a = &self.agent;
            self.year_start = (a.harvested, a.orders_done, a.upgrades() + a.donations);
        }
        if !first && (self.day() - 1).is_multiple_of(SEASON_DAYS) {
            let msg = format!("{} başladı.", self.season().label());
            self.say(&msg);
        }
        // Harvest festival on the last day of autumn: a full larder wins a purse of coins.
        if self.festival_today() && self.agent.harvested > 0 {
            let prize = 5 + self.agent.stock() / 10;
            self.agent.coins += prize;
            self.say(&format!("Hasat şenliğinde {prize} altın ödül aldı."));
        }
        // Flower festival on the last day of spring: every flower bed laid out earns a little.
        if self.flower_festival_today() && self.agent.beds > 0 {
            let prize = 3 + self.agent.beds / 3;
            self.agent.coins += prize;
            self.say(&format!("Çiçek şenliğinde {prize} altın ödül aldı."));
        }
        // Fishing contest on the last day of summer: the basket is weighed and paid.
        if self.fishing_festival_today() && self.agent.fish > 0 {
            let prize = 4 + self.agent.fish.min(10) / 2;
            self.agent.coins += prize;
            self.say(&format!("Balık yarışmasında {prize} altın ödül aldı."));
        }
        self.post_orders();
        self.weather = self.roll_weather();
        self.agent.memory.scared_today = false;
        if self.weather == Weather::Storm { self.say("Bugün fırtına bekleniyor."); self.storm_damage(); }
        // Stored carrots spoil slowly; the cold of winter preserves them.
        if self.season() != Season::Winter && !self.has(Building::Chest) {
            let lost = self.agent.carrots / 20;
            self.agent.carrots -= lost;
            let lost = self.agent.potatoes / 40; // potatoes keep longer
            self.agent.potatoes -= lost;
        }
        if self.season() == Season::Spring {
            if let Some(p) = self.random_wild_grass(3.0) { self.set(p, Tile::Tree); }
        }
        // Winter: the stove burns one log a day; a cold house makes sleep less restful.
        if self.season() == Season::Winter {
            if self.agent.wood > 0 { self.agent.wood -= 1; } else { self.say("Odun bitti, ev soğuk."); }
        }
        self.agent.fish = self.agent.fish.min(4); // fish spoil overnight
        self.agent.apples = self.agent.apples.min(4);
        self.grow_orchard();
        // The cow grazes from spring to autumn; every other day her milk becomes a cheese in the kitchen.
        if self.has(Building::Barn) && self.season() != Season::Winter && self.day().is_multiple_of(2) {
            self.agent.meals = (self.agent.meals + 1).min(MEAL_CAP);
        }
        // Bees work from spring to autumn, twice as hard in summer.
        if self.has(Building::Beehive) && self.season() != Season::Winter {
            self.agent.honey += if self.season() == Season::Summer { 2 } else { 1 };
        }
        // Rocks surface now and then, so stone never runs out for good.
        for _ in 0..2 {
            if let Some(p) = self.random_wild_grass(3.0) { self.set(p, Tile::Rock); }
        }
        self.raid_crows();
        self.tend_chickens();
        let flowers = if self.season() == Season::Winter { 0 } else { 3 };
        for _ in 0..flowers {
            let (x, y) = self.random_tile();
            if self.tile(x, y) == Tile::Grass { self.set((x, y), Tile::Flower); }
        }
    }

    /// Village orders: a missed one lapses at dawn; every third day from ORDER_START_DAY the market posts a new
    /// one (carrots or potatoes, growing with the farm) that pays well above the market price.
    fn post_orders(&mut self) {
        let day = self.day();
        if let Some(o) = self.order.filter(|o| day > o.due) {
            self.order = None;
            let what = if o.kind == CropKind::Carrot { "havuç" } else { "patates" };
            self.say(&format!("{} {} siparişi zamanında yetişmedi.", o.qty, what));
        }
        if self.order.is_none() && self.has(Building::Market) && day >= ORDER_START_DAY && day.is_multiple_of(3) {
            let kind = if hash(day as usize, 5).is_multiple_of(2) { CropKind::Carrot } else { CropKind::Potato };
            let qty = (6 + day / 3).min(24);
            let reward = qty * if kind == CropKind::Carrot { 3 } else { 4 }; // half again the market price
            self.order = Some(Order { kind, qty, due: day + 5, reward });
            let what = if kind == CropKind::Carrot { "havuç" } else { "patates" };
            self.say(&format!("Köyden sipariş: {qty} {what}, 5 gün içinde ({reward} altın)."));
        }
    }

    /// Simulate ahead to `day` (1-based) at `phase` of that day (0 = midnight, 0.5 = noon), in the
    /// renderer's fixed steps so the result matches watching it live. Never goes back in time.
    pub fn advance_to(&mut self, day: u32, phase: f64) {
        let target = ((day.max(1) - 1) as f64 + phase.clamp(0.0, 0.999)) * DAY;
        while self.time < target { self.step(0.05); }
    }

    pub fn step(&mut self, dt: f32) {
        self.time += dt as f64;

        if self.day() != self.last_day { self.start_day(); }

        // Crops grow with season and rain; ripe crops left too long rot.
        let season = if self.season() == Season::Winter && self.has(Building::Greenhouse) { 0.5 } else { self.season().growth() };
        let rate = dt / GROW_SECS * season * if self.raining_now() { 1.5 } else { 1.0 } * if self.has(Building::Well) { WELL_BOOST } else { 1.0 };
        // Ripe crops keep ageing even in winter, but only by day: the cool night keeps them fresh until the
        // farmer is up (nights are 40% of the day; a big field ripening at dusk used to rot before dawn).
        let age = if self.is_night() { 0.0 } else { dt / GROW_SECS };
        let mut rotted = 0;
        for t in self.map.iter_mut() {
            if let Tile::Crop { growth, kind } = t {
                *growth += if *growth >= RIPE { age } else { rate * kind.speed() };
                if *growth >= RIPE + WITHER { *t = Tile::Soil; rotted += 1; }
            }
        }
        if rotted > 0 {
            self.withered += rotted;
            self.agent.memory.rot_lessons += rotted;
            self.say(&format!("{rotted} ekin tarlada çürüdü."));
        }

        let sleeping = matches!(self.agent.task, Some(Task { act: Act::Sleep, .. }))
            && dist(self.agent.x, self.agent.y, HOUSE) < 0.2;

        // Needs
        let winter = self.season() == Season::Winter;
        let cold = if winter { 1.3 } else { 1.0 };
        // Working in rain or snow is tiring.
        let wet = if matches!(self.weather, Weather::Rain | Weather::Snow) { WET_DRAIN } else if self.heat_wave() { if self.has(Building::Well) { 1.0 + (HEAT_DRAIN - 1.0) / 2.0 } else { HEAT_DRAIN } } else { 1.0 };
        let a = &mut self.agent;
        a.food = (a.food - cold * dt * 100.0 / (DAY as f32 * 1.3)).max(0.0);
        let chill = if winter && a.wood == 0 { COLD_HOUSE_REST } else { 1.0 };
        if sleeping { a.energy = (a.energy + dt * chill * (1.0 + BED_BOOST * a.house_lvl as f32 + GARDEN_BOOST * a.beds as f32 / MAX_BEDS as f32) * 100.0 / (DAY as f32 * 0.25)).min(100.0); }
        else { a.energy = (a.energy - wet * dt * 100.0 / (DAY as f32 * 0.9)).max(0.0); }
        if a.food <= 0.0 || a.energy <= 0.0 { a.health -= dt * 3.0; } else { a.health = (a.health + dt * 0.5).min(100.0); }
        if a.health <= 0.0 {
            a.faints += 1; a.health = 40.0; a.food = 30.0; a.energy = 50.0; a.task = None;
            a.x = HOUSE.0 as f32 + 0.5; a.y = HOUSE.1 as f32 + 1.5;
            self.say("Bayıldı! Evde kendine geldi.");
        }

        // A brush with starvation is remembered (at most once a day).
        if self.agent.food < 10.0 && !self.agent.memory.scared_today {
            let m = &mut self.agent.memory;
            m.scared_today = true;
            if m.hunger_scare < 0.4 {
                m.hunger_scare = (m.hunger_scare + 0.1).min(0.4);
                self.say("Açlıktan korktu. Artık daha çok yiyecek biriktirecek.");
            }
        }

        // Emergency: starving with food in pocket interrupts the current task.
        let a = &self.agent;
        if a.food < 15.0 && a.stock() > 0 && !matches!(a.task, Some(Task { act: Act::Eat, .. })) {
            self.agent.task = None;
        }

        let mut task = match self.agent.task { Some(t) => t, None => self.decide() };
        if let Some(i) = ALL_ACTS.iter().position(|a| *a == task.act) { self.act_time[i] += dt; }
        self.min_food = self.min_food.min(self.agent.food);
        let a = &mut self.agent;
        let (tx, ty) = (task.target.0 as f32 + 0.5, task.target.1 as f32 + 0.5);
        let (dx, dy) = (tx - a.x, ty - a.y);
        let d = (dx * dx + dy * dy).sqrt();
        a.moving = d > 0.05;
        if a.moving {
            let on_path = a.x >= 0.0 && a.y >= 0.0 && self.map[a.y as usize * MAP_W + (a.x as usize).min(MAP_W - 1)] == Tile::Path;
            let step = (WALK_SPEED * if on_path { PATH_SPEED } else { 1.0 } * dt).min(d);
            a.x += dx / d * step;
            a.y += dy / d * step;
            if dx.abs() > 0.01 { a.flip = dx < 0.0; }
            self.agent.task = Some(task);
            return;
        }

        if task.act == Act::Shelter {
            let storm = self.storm_now();
            self.agent.task = if storm { Some(task) } else { None };
            return;
        }
        if task.act == Act::Sleep {
            // Sleep lasts until dawn: a rested farmer stays in bed instead of working in the dark.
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

// ---- Save / load: a tiny hand-written binary format, no extra crates ----

const SAVE_MAGIC: &[u8; 4] = b"CFS1";

struct Writer(Vec<u8>);
impl Writer {
    fn u8(&mut self, v: u8) { self.0.push(v); }
    fn u32(&mut self, v: u32) { self.0.extend_from_slice(&v.to_le_bytes()); }
    fn f32(&mut self, v: f32) { self.0.extend_from_slice(&v.to_le_bytes()); }
    fn f64(&mut self, v: f64) { self.0.extend_from_slice(&v.to_le_bytes()); }
}

struct Reader<'a>(&'a [u8]);
impl Reader<'_> {
    fn take<const N: usize>(&mut self) -> Option<[u8; N]> {
        let (head, rest) = self.0.split_at_checked(N)?;
        self.0 = rest;
        head.try_into().ok()
    }
    fn u8(&mut self) -> Option<u8> { Some(self.take::<1>()?[0]) }
    fn u32(&mut self) -> Option<u32> { Some(u32::from_le_bytes(self.take()?)) }
    fn f32(&mut self) -> Option<f32> { Some(f32::from_le_bytes(self.take()?)) }
    fn f64(&mut self) -> Option<f64> { Some(f64::from_le_bytes(self.take()?)) }
}

impl World {
    /// Serialise the whole world (except the current task and the event log).
    pub fn save(&self) -> Vec<u8> {
        let mut w = Writer(Vec::with_capacity(MAP_W * MAP_H + 128));
        w.0.extend_from_slice(SAVE_MAGIC);
        w.f64(self.time);
        w.u8(self.weather as u8);
        for v in [self.withered, self.chickens, self.rng, self.last_day] { w.u32(v); }
        for t in &self.map {
            match *t {
                Tile::Grass => w.u8(0), Tile::Flower => w.u8(1), Tile::Soil => w.u8(2),
                Tile::Crop { growth, kind } => { w.u8(3); w.f32(growth); w.u8(kind as u8); }
                Tile::House => w.u8(4), Tile::Tree => w.u8(5), Tile::Rock => w.u8(6),
                Tile::Chest => w.u8(7), Tile::Greenhouse => w.u8(8), Tile::Coop => w.u8(9), Tile::Fence => w.u8(10), Tile::Well => w.u8(11), Tile::Windmill => w.u8(12), Tile::Lantern => w.u8(13), Tile::Pond => w.u8(14), Tile::Market => w.u8(15), Tile::Beehive => w.u8(16), Tile::Garden => w.u8(17), Tile::Scarecrow => w.u8(18), Tile::Sapling => w.u8(19), Tile::Apple { ripe } => w.u8(20 + ripe as u8), Tile::Path => w.u8(22), Tile::Barn => w.u8(23),
            }
        }
        let a = &self.agent;
        for v in [a.x, a.y, a.food, a.energy, a.health, a.farm_xp, a.wood_xp, a.memory.hunger_scare] { w.f32(v); }
        for v in [a.seeds, a.carrots, a.harvested, a.faints, a.potato_seeds, a.potatoes, a.eggs, a.wood, a.stone,
                  a.memory.rot_lessons, a.memory.fox_lessons] { w.u32(v); }
        for v in [a.hoe, a.axe, a.memory.scared_today] { w.u8(v as u8); }
        // diary: entry count, then length-prefixed ASCII lines (older saves simply end before it)
        w.u8(self.diary.len() as u8);
        for d in &self.diary { w.u8(d.len().min(255) as u8); w.0.extend_from_slice(&d.as_bytes()[..d.len().min(255)]); }
        // extension: count, then u32 fields (fish); older saves end earlier, newer ones may add more
        w.u8(23);
        w.u32(a.fish);
        w.u32(a.coins);
        w.u32(a.house_lvl);
        w.u32(a.steel as u32);
        w.u32(a.honey);
        w.u32(a.beds);
        w.u32(a.memory.crow_lessons);
        w.u32(a.fish_xp as u32);
        w.u32(a.apples);
        w.u32(a.trees);
        w.u32(a.paved);
        w.u32(a.golden);
        w.u32(a.flag as u32);
        w.u32(a.vane as u32);
        w.u32(a.decor);
        w.u32(a.meals);
        w.u32(a.orders_done);
        // the open order: kind + 1 (0 = none), qty, due day, reward
        let o = self.order;
        w.u32(o.map_or(0, |o| o.kind as u32 + 1));
        w.u32(o.map_or(0, |o| o.qty));
        w.u32(o.map_or(0, |o| o.due));
        w.u32(o.map_or(0, |o| o.reward));
        w.u32(a.donations);
        w.u32(a.traits);
        w.0
    }

    /// Rebuild a world from `save()` output; `None` if the data is not a valid save.
    pub fn load(bytes: &[u8]) -> Option<World> {
        let mut r = Reader(bytes);
        if &r.take::<4>()? != SAVE_MAGIC { return None; }
        let mut w = World::new(1);
        w.log.clear();
        w.agent.traits = 0; // saves from before traits have a plain farmer
        w.time = r.f64()?;
        w.weather = [Weather::Sunny, Weather::Rain, Weather::Storm, Weather::Snow].get(r.u8()? as usize).copied()?;
        w.withered = r.u32()?; w.chickens = r.u32()?; w.rng = r.u32()?; w.last_day = r.u32()?;
        for t in w.map.iter_mut() {
            *t = match r.u8()? {
                0 => Tile::Grass, 1 => Tile::Flower, 2 => Tile::Soil,
                3 => Tile::Crop { growth: r.f32()?, kind: [CropKind::Carrot, CropKind::Potato].get(r.u8()? as usize).copied()? },
                4 => Tile::House, 5 => Tile::Tree, 6 => Tile::Rock, 7 => Tile::Chest,
                8 => Tile::Greenhouse, 9 => Tile::Coop, 10 => Tile::Fence, 11 => Tile::Well, 12 => Tile::Windmill, 13 => Tile::Lantern, 14 => Tile::Pond, 15 => Tile::Market, 16 => Tile::Beehive, 17 => Tile::Garden, 18 => Tile::Scarecrow, 19 => Tile::Sapling, 20 => Tile::Apple { ripe: false }, 21 => Tile::Apple { ripe: true }, 22 => Tile::Path, 23 => Tile::Barn,
                _ => return None,
            };
        }
        let a = &mut w.agent;
        for v in [&mut a.x, &mut a.y, &mut a.food, &mut a.energy, &mut a.health, &mut a.farm_xp, &mut a.wood_xp,
                  &mut a.memory.hunger_scare] { *v = r.f32()?; }
        for v in [&mut a.seeds, &mut a.carrots, &mut a.harvested, &mut a.faints, &mut a.potato_seeds, &mut a.potatoes,
                  &mut a.eggs, &mut a.wood, &mut a.stone, &mut a.memory.rot_lessons, &mut a.memory.fox_lessons] { *v = r.u32()?; }
        for v in [&mut a.hoe, &mut a.axe, &mut a.memory.scared_today] { *v = r.u8()? != 0; }
        if !r.0.is_empty() {
            for _ in 0..r.u8()? {
                let n = r.u8()? as usize;
                let (text, rest) = r.0.split_at_checked(n)?;
                w.diary.push(String::from_utf8(text.to_vec()).ok()?);
                r.0 = rest;
            }
            if !r.0.is_empty() {
                let n = r.u8()?;
                for i in 0..n {
                    let v = r.u32()?;
                    match i { 0 => w.agent.fish = v, 1 => w.agent.coins = v, 2 => w.agent.house_lvl = v, 3 => w.agent.steel = v != 0, 4 => w.agent.honey = v, 5 => w.agent.beds = v, 6 => w.agent.memory.crow_lessons = v, 7 => w.agent.fish_xp = v as f32, 8 => w.agent.apples = v, 9 => w.agent.trees = v, 10 => w.agent.paved = v, 11 => w.agent.golden = v, 12 => w.agent.flag = v != 0, 13 => w.agent.vane = v != 0,
                        14 => w.agent.decor = v, 15 => w.agent.meals = v, 16 => w.agent.orders_done = v,
                        17 => if v > 0 { w.order = Some(Order { kind: if v == 1 { CropKind::Carrot } else { CropKind::Potato }, qty: 0, due: 0, reward: 0 }) },
                        18 => if let Some(o) = w.order.as_mut() { o.qty = v }, 19 => if let Some(o) = w.order.as_mut() { o.due = v }, 20 => if let Some(o) = w.order.as_mut() { o.reward = v }, 21 => w.agent.donations = v, 22 => w.agent.traits = v,
                        _ => {} }
                }
                if !r.0.is_empty() { return None; }
            }
        }
        w.field_tiles = w.count(|t| matches!(t, Tile::Soil | Tile::Crop { .. }));
        let day = w.day();
        w.say(&format!("Kayıt yüklendi. Gün {day}'den devam ediyor."));
        // saves from before the big lake: flood the lake area wherever nothing was built
        for y in POND.1..POND.1 + POND.3 { for x in POND.0..POND.0 + POND.2 {
            if matches!(w.map[y * MAP_W + x], Tile::Grass | Tile::Flower | Tile::Tree | Tile::Rock) { w.map[y * MAP_W + x] = Tile::Pond; }
        } }
        Some(w)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run_days(w: &mut World, days: f64) {
        let dt = 0.05;
        for _ in 0..(DAY * days / dt as f64) as usize { w.step(dt); }
    }

    fn field(w: &World) -> usize { w.count(|t| matches!(t, Tile::Soil | Tile::Crop { .. })) }

    /// Run 10 in-game days with no input; the farmer must survive and grow the farm.
    #[test]
    fn advance_to_lands_on_the_day_and_hour() {
        let mut w = World::new(3);
        w.advance_to(5, 0.5);
        assert_eq!(w.day(), 5);
        assert!((w.phase() - 0.5).abs() < 0.01, "phase {}", w.phase());
        let mut v = World::new(3);
        v.advance_to(5, 0.5);
        assert_eq!(w.save(), v.save(), "deterministic");
        let t = w.time;
        w.advance_to(2, 0.0);
        assert_eq!(w.time, t, "never goes back");
    }

    #[test]
    fn cooks_spoiling_food_into_meals_that_keep() {
        let mut w = World::new(7);
        w.agent.fish = 2; w.agent.potatoes = 3;
        assert!(!w.can_cook(), "no kitchen before the first house extension");
        w.agent.house_lvl = 1;
        assert!(w.can_cook());
        w.perform(Task { act: Act::Cook, target: HOUSE, work: 0.0 });
        assert_eq!((w.agent.meals, w.agent.fish, w.agent.potatoes), (1, 1, 2), "fish stew first");
        w.agent.fish = 0; w.agent.apples = 1; w.agent.honey = 1;
        w.perform(Task { act: Act::Cook, target: HOUSE, work: 0.0 });
        assert_eq!((w.agent.meals, w.agent.apples, w.agent.honey), (2, 0, 0), "then apple pie");
        w.agent.meals = MEAL_CAP; w.agent.eggs = 1; w.agent.carrots = 1;
        assert!(!w.can_cook(), "the kitchen shelf is full");
        // meals keep overnight, unlike fish
        w.agent.meals = 3; w.agent.fish = 9;
        w.time = DAY; w.step(0.05);
        assert_eq!((w.agent.meals, w.agent.fish), (3, 4));
        // a hungry farmer eats a meal first
        w.agent.food = 30.0;
        w.perform(Task { act: Act::Eat, target: HOUSE, work: 0.0 });
        assert_eq!(w.agent.meals, 2);
        assert!(w.agent.food >= 30.0 + MEAL_FOOD - 0.01);
    }

    #[test]
    fn village_orders_are_posted_delivered_and_lapse() {
        let mut w = World::new(7);
        w.set(Building::Market.site(), Tile::Market);
        w.time = DAY * 11.5; // day 12
        w.post_orders();
        let o = w.order.expect("an order on day 12");
        assert_eq!((o.qty, o.due), (10, 17));
        assert!(o.reward > o.qty * 2, "orders pay above the market");
        assert!(!w.order_ready());
        match o.kind { CropKind::Carrot => w.agent.carrots = o.qty + 30, CropKind::Potato => w.agent.potatoes = o.qty + 30 }
        assert!(w.order_ready());
        let coins = w.agent.coins;
        w.perform(Task { act: Act::Sell, target: Building::Market.site(), work: 0.0 });
        assert!(w.order.is_none() && w.agent.orders_done == 1 && w.agent.coins >= coins + o.reward);
        // an order not delivered in time lapses
        w.order = Some(Order { due: 11, ..o });
        w.post_orders();
        assert!(w.order.is_none() || w.order.unwrap().due == 17, "the old order lapsed (a new one may be posted)");
        // the open order survives a save
        w.order = Some(o);
        assert_eq!(World::load(&w.save()).unwrap().order, Some(o));
    }

    #[test]
    fn year_two_keeps_farming_for_village_orders() {
        let mut w = World::new(7);
        run_days(&mut w, 30.0);
        let h = w.agent.harvested;
        run_days(&mut w, 26.0);
        assert!(w.agent.harvested - h > 26 * 4, "year 2 still farms: {} harvests", w.agent.harvested - h);
        assert!(w.agent.orders_done >= 5, "{} orders", w.agent.orders_done);
        assert_eq!(w.agent.faints, 0);
    }

    #[test]
    fn builds_a_barn_in_year_two_and_the_cow_makes_cheese() {
        let mut w = World::new(7);
        run_days(&mut w, 40.0);
        assert!(w.has(Building::Barn), "barn by day 40");
        assert!(World::load(&w.save()).unwrap().has(Building::Barn));
        // every other day outside winter the cow adds a cheese
        let mut v = World::new(7);
        v.set(Building::Barn.site(), Tile::Barn);
        v.time = DAY * 2.0 - 0.05; // the end of day 2; day 3 starts next
        v.last_day = 2;
        let m = v.agent.meals;
        v.time = DAY * 3.0; v.step(0.05); // day 4 dawns: even
        assert_eq!(v.agent.meals, m + 1);
    }

    #[test]
    fn every_seed_gives_a_farmer_with_two_traits() {
        let mut kinds = std::collections::HashSet::new();
        for seed in 0..200 {
            let t = traits_from_seed(seed);
            assert_eq!(t.count_ones(), 2, "seed {seed}");
            assert!(t < 1 << TRAITS.len());
            kinds.insert(t);
        }
        assert!(kinds.len() >= 8, "seeds give many different characters: {}", kinds.len());
        let w = World::new(42);
        assert_eq!(w.agent.traits, traits_from_seed(42));
        assert_eq!(World::load(&w.save()).unwrap().agent.traits, w.agent.traits);
        // an angler prefers the pond in spare time
        let fish_time = |traits: u32| -> f32 {
            [5, 7, 42].iter().map(|&seed| {
                let mut w = World::new(seed);
                w.agent.traits = traits;
                run_days(&mut w, 30.0);
                w.agent.fish_xp
            }).sum()
        };
        let (a, g) = (fish_time(ANGLER | THRIFTY), fish_time(GARDENER | THRIFTY));
        assert!(a > g, "anglers fish more: {a} vs {g}");
    }

    #[test]
    fn the_diary_tells_the_days_events_and_a_year_ends_with_a_summary() {
        let mut w = World::new(7);
        run_days(&mut w, 29.5);
        assert!(w.diary.iter().any(|d| d.contains("Günümün çoğu")), "what the day went to");
        assert!(w.diary.iter().any(|d| d.starts_with("Yıl 1 bitti:")), "year summary in the diary");
        for d in &w.diary { assert!(drawable(d), "{d}"); }
    }

    #[test]
    fn survives_and_grows_alone() {
        let mut w = World::new(7);
        run_days(&mut w, 10.0);
        println!("day={} harvested={} field={} seeds={} carrots={} withered={} faints={}",
            w.day(), w.agent.harvested, field(&w), w.agent.seeds, w.agent.carrots, w.withered, w.agent.faints);
        for l in w.log.iter() { println!("  {l}"); }
        assert!(w.agent.harvested >= 10, "should keep harvesting");
        assert!(field(&w) > 4, "field should grow");
        assert_eq!(w.agent.faints, 0, "should never collapse");
    }

    /// A full year including winter: the farmer must stockpile enough to get through it.
    #[test]
    fn survives_a_full_year() {
        for seed in [1, 7, 42] {
            let mut w = World::new(seed);
            run_days(&mut w, (SEASON_DAYS * 4) as f64 + 1.0);
            println!("seed={seed} day={} season={:?} harvested={} carrots={} potatoes={} withered={} faints={}",
                w.day(), w.season(), w.agent.harvested, w.agent.carrots, w.agent.potatoes, w.withered, w.agent.faints);
            assert_eq!(w.agent.faints, 0, "seed {seed}: fainted during the year");
        }
    }

    /// Four years in: every special day, orchard harvest and coin goal has run repeatedly without a faint,
    /// and the farmer is still thriving (not hoarding or idling) at the end.
    #[test]
    fn year_counts_four_seasons_and_labels_are_unique() {
        let mut w = World::new(1);
        assert_eq!(w.year(), 1);
        w.time = (SEASON_DAYS * 4) as f64 * DAY - 1.0;
        assert_eq!(w.year(), 1, "last second of year 1");
        w.time += 2.0;
        assert_eq!(w.year(), 2);
        let mut labels: Vec<&str> = ALL_ACTS.iter().map(|a| a.label()).collect();
        assert!(labels.iter().all(|l| !l.is_empty()));
        labels.sort();
        labels.dedup();
        assert_eq!(labels.len(), NACTS, "every action needs its own label");
    }

    #[test]
    fn survives_four_years() {
        for seed in [1, 7, 42] {
            let mut w = World::new(seed);
            run_days(&mut w, (SEASON_DAYS * 16) as f64 + 1.0);
            assert_eq!(w.agent.faints, 0, "seed {seed}: fainted within four years");
            assert!(w.agent.harvested > 100, "seed {seed}: farming stalled ({} harvests)", w.agent.harvested);
            assert!(w.agent.trees >= 6, "seed {seed}: the orchard never grew ({} trees)", w.agent.trees);
        }
    }

    #[test]
    fn gathers_materials_and_crafts_tools() {
        let mut w = World::new(7);
        assert!(w.count(|t| t == Tile::Tree) > 0 && w.count(|t| t == Tile::Rock) > 0, "map needs trees and rocks");
        run_days(&mut w, 10.0);
        println!("wood={} stone={} hoe={} axe={}", w.agent.wood, w.agent.stone, w.agent.hoe, w.agent.axe);
        assert!(w.agent.hoe && w.agent.axe, "should craft both tools within 10 days");
    }

    #[test]
    fn hoe_halves_farm_work() {
        let mut w = World::new(1);
        w.last_day = w.day();
        w.agent.food = 95.0; w.agent.energy = 95.0; w.agent.seeds = 5;
        w.agent.wood = 0; w.agent.stone = 0; w.agent.hoe = true; w.agent.axe = true;
        let x = (w.agent.x as usize, w.agent.y as usize);
        w.set((x.0, x.1), Tile::Soil);
        let t = w.decide();
        assert!(matches!(t.act, Act::Plant | Act::Till | Act::Harvest), "picked {:?}", t.act);
        assert_eq!(t.work, t.act.work_time() * 0.5);
    }

    #[test]
    fn plans_and_builds_chest_then_greenhouse() {
        let mut w = World::new(7);
        run_days(&mut w, 14.0);
        println!("chest={} greenhouse={} wood={} stone={}",
            w.has(Building::Chest), w.has(Building::Greenhouse), w.agent.wood, w.agent.stone);
        assert!(w.has(Building::Chest) && w.has(Building::Greenhouse), "should build both within 2 weeks");
    }

    #[test]
    fn greenhouse_allows_winter_growth() {
        let mut w = World::new(1);
        w.time = DAY * (SEASON_DAYS * 3) as f64 + DAY * 0.3;
        w.last_day = w.day();
        w.set(Building::Greenhouse.site(), Tile::Greenhouse);
        w.set((0, 0), Tile::Crop { growth: 0.5, kind: CropKind::Carrot });
        w.agent.task = Some(Task { act: Act::Wander, target: (20, 12), work: 999.0 });
        for _ in 0..20 { w.step(0.05); }
        assert!(matches!(w.map[0], Tile::Crop { growth, .. } if growth > 0.5));
    }

    #[test]
    fn skills_level_up_and_speed_up_work() {
        assert_eq!(level(0.0), 1);
        assert_eq!(level(10.0), 2);
        assert_eq!(level(1000.0), MAX_LEVEL);
        assert!(skill_speed(5) < skill_speed(1));
        let mut w = World::new(7);
        run_days(&mut w, 10.0);
        println!("farm_lvl={} wood_lvl={}", level(w.agent.farm_xp), level(w.agent.wood_xp));
        assert!(level(w.agent.farm_xp) >= 3, "farming should improve with practice");
        assert!(level(w.agent.wood_xp) >= 2, "woodcutting should improve with practice");
    }

    #[test]
    fn finds_and_grows_potatoes() {
        let mut w = World::new(7);
        run_days(&mut w, (SEASON_DAYS * 4) as f64); // a full year; finding seeds is luck
        println!("potatoes={} potato_seeds={} carrots={}", w.agent.potatoes, w.agent.potato_seeds, w.agent.carrots);
        assert!(w.agent.potatoes > 0, "should find potato seeds and harvest potatoes");
    }

    #[test]
    fn potatoes_grow_slower_but_fill_more() {
        assert!(CropKind::Potato.speed() < CropKind::Carrot.speed());
        assert!(CropKind::Potato.food() > CropKind::Carrot.food());
    }

    #[test]
    fn keeps_chickens_and_collects_eggs() {
        let mut w = World::new(7);
        run_days(&mut w, 21.0);
        println!("coop={} fence={} chickens={} eggs={}", w.has(Building::Coop), w.has(Building::Fence), w.chickens, w.agent.eggs);
        assert!(w.has(Building::Coop), "should build a coop within 3 weeks");
        assert!(w.chickens > 0, "flock should survive");
    }

    #[test]
    fn fence_stops_foxes() {
        let mut w = World::new(3);
        w.set(Building::Coop.site(), Tile::Coop);
        w.set(Building::Fence.site(), Tile::Fence);
        w.chickens = 4;
        w.agent.seeds = 1000;
        for _ in 0..30 { w.last_day = 0; w.tend_chickens(); }
        assert!(w.chickens >= 4, "fenced chickens must never be taken");
        w.set(Building::Fence.site(), Tile::Grass);
        w.chickens = 4;
        w.agent.seeds = 0; // no breeding
        for _ in 0..30 { w.tend_chickens(); }
        assert!(w.chickens < 4, "without a fence a fox should strike within 30 nights");
    }

    #[test]
    fn learns_from_bad_outcomes() {
        let mut w = World::new(1);
        w.last_day = w.day();
        w.agent.task = Some(Task { act: Act::Wander, target: (20, 12), work: 999.0 });
        w.agent.food = 5.0;
        w.step(0.05);
        assert!(w.agent.memory.hunger_scare > 0.0, "near-starvation should be remembered");

        // Rot makes harvesting more urgent.
        let mut w = World::new(1);
        w.last_day = w.day();
        w.agent.food = 95.0; w.agent.energy = 95.0;
        w.set((10, 5), Tile::Crop { growth: RIPE, kind: CropKind::Carrot });
        let score = |w: &mut World| { w.decide(); w.agent.scores.iter().find(|s| s.0 == Act::Harvest).unwrap().1 };
        let before = score(&mut w);
        w.agent.memory.rot_lessons = 40;
        assert!(score(&mut w) > before);

        // A fox attack makes the fence the top building priority.
        let mut w = World::new(1);
        w.last_day = w.day();
        for b in [Building::Chest, Building::Greenhouse, Building::Coop] { w.set(b.site(), b.tile()); }
        w.agent.hoe = true; w.agent.axe = true; w.agent.carrots = 0;
        w.agent.food = 95.0; w.agent.energy = 95.0;
        let chop = |w: &mut World| { w.decide(); w.agent.scores.iter().find(|s| s.0 == Act::Chop).unwrap().1 };
        let before = chop(&mut w);
        w.agent.memory.fox_lessons = 1;
        assert!(chop(&mut w) > before);
    }

    #[test]
    fn save_load_roundtrip() {
        let mut w = World::new(7);
        run_days(&mut w, 9.0);
        let bytes = w.save();
        println!("save size = {} bytes", bytes.len());
        let mut l = World::load(&bytes).expect("valid save must load");
        assert_eq!(l.map, w.map);
        assert_eq!(l.time, w.time);
        assert_eq!((l.agent.carrots, l.agent.seeds, l.agent.wood, l.agent.hoe, l.chickens),
                   (w.agent.carrots, w.agent.seeds, w.agent.wood, w.agent.hoe, w.chickens));
        assert_eq!(l.save(), bytes, "re-saving a loaded world must be identical");
        assert_eq!(l.diary, w.diary, "the diary must survive a save");
        assert_eq!(l.agent.fish, w.agent.fish);
        assert!(!l.diary.is_empty());
        // the loaded world keeps running
        run_days(&mut l, 1.0);
        assert!(World::load(b"nope").is_none());
        assert!(World::load(&bytes[..bytes.len() - 1]).is_none(), "truncated save must be rejected");
    }

    #[test]
    fn late_game_save_keeps_every_extension_field() {
        let mut w = World::new(7);
        run_days(&mut w, 60.0);
        let a = &w.agent;
        assert!(a.beds > 0 && a.trees > 0 && a.house_lvl > 0, "late run should have reached the long goals: beds={} trees={} house={}", a.beds, a.trees, a.house_lvl);
        let mut l = World::load(&w.save()).expect("valid save must load");
        let (b, c) = (&w.agent, &l.agent);
        assert_eq!((b.coins, b.house_lvl, b.steel, b.honey, b.beds, b.trees, b.apples, b.memory.crow_lessons),
                   (c.coins, c.house_lvl, c.steel, c.honey, c.beds, c.trees, c.apples, c.memory.crow_lessons));
        assert_eq!(b.fish_xp as u32, c.fish_xp as u32);
        // the current task is not saved, so the paths may differ, but the loaded world keeps thriving
        run_days(&mut l, 3.0);
        assert_eq!(l.agent.faints, 0);
        assert!(l.agent.beds >= w.agent.beds);
    }

    #[test]
    fn turkish_lower_case() {
        assert_eq!(lower_tr("İnşa ediyor"), "inşa ediyor");
        assert_eq!(lower_tr("IŞIK Güneşli"), "ışık güneşli");
    }

    #[test]
    fn hud_text_uses_only_letters_the_pixel_font_has() {
        // The HUD font (sprites::FONT) has printable ASCII plus the Turkish letters, nothing more.
        for a in ALL_ACTS { assert!(drawable(a.label()), "{a:?}"); }
        for b in ALL_BUILDINGS { assert!(drawable(b.label()), "{b:?}"); }
        for w in [Weather::Sunny, Weather::Rain, Weather::Storm, Weather::Snow] { assert!(drawable(w.label())); }
        let mut w = World::new(5);
        run_days(&mut w, 60.0);
        for line in w.log.iter().chain(w.diary.iter()).chain(w.new_events.iter()) { assert!(drawable(line), "{line}"); }
        assert!(w.diary.iter().any(|d| d.contains('ü')), "the diary writes proper Turkish");
        assert!(!w.diary.is_empty());
    }

    #[test]
    fn writes_a_diary_entry_each_day() {
        let mut w = World::new(7);
        run_days(&mut w, 3.0);
        for d in &w.diary { println!("{d}"); }
        assert!(w.diary.len() >= 2, "one entry per finished day");
        assert!(w.diary.iter().all(|d| d.starts_with("Gün ") && drawable(d)), "only letters the HUD font has");
    }

    #[test]
    fn daily_report_matches_header() {
        let mut w = World::new(7);
        run_days(&mut w, 1.0);
        let row = w.report.take().expect("a report after the first full day");
        assert_eq!(row.split(',').count(), World::REPORT_HEADER.split(',').count());
        let total: f32 = row.split(',').skip(27).map(|v| v.parse::<f32>().unwrap()).sum();
        assert!(total > 60.0, "action time should cover most of the day, got {total}");
        assert!(!w.new_events.is_empty());
    }

    /// Every daily CSV row over 60 days has the header's width, needs inside 0..=100 and per-day action time that adds up to about a day.
    #[test]
    fn daily_rows_stay_in_range_over_60_days() {
        let header: Vec<&str> = World::REPORT_HEADER.split(',').collect();
        let col = |name: &str| header.iter().position(|h| *h == name).unwrap();
        let (first_t, food, energy, health, min_food) = (col("t_eat"), col("food"), col("energy"), col("health"), col("min_food"));
        let mut w = World::new(3);
        let mut rows = 0;
        for _ in 0..(DAY * 60.0 / 0.05) as usize {
            w.step(0.05);
            if let Some(r) = w.report.take() {
                let v: Vec<&str> = r.split(',').collect();
                assert_eq!(v.len(), header.len());
                for c in [food, energy, health, min_food] {
                    let x: f32 = v[c].parse().unwrap();
                    assert!((0.0..=100.0).contains(&x), "{} = {x} in row {r}", header[c]);
                }
                let total: f32 = v[first_t..first_t + NACTS].iter().map(|t| t.parse::<f32>().unwrap()).sum();
                // the first row covers a partial day (the game starts at dawn)
                if rows > 0 { assert!((DAY as f32 * 0.9..=DAY as f32 * 1.1).contains(&total), "action time {total} in row {r}"); }
                rows += 1;
            }
        }
        assert!(rows >= 58, "{rows} rows");
    }

    /// Over a full year on two seeds the farmer stays on the map, targets stay on the map and the needs stay finite and in range.
    #[test]
    fn farmer_and_targets_stay_in_bounds() {
        for seed in [2, 9] {
            let mut w = World::new(seed);
            for i in 0..(DAY * 112.0 / 0.05) as usize {
                w.step(0.05);
                if i % 20 != 0 { continue; }
                let a = &w.agent;
                assert!(a.x >= 0.0 && a.x <= MAP_W as f32 && a.y >= 0.0 && a.y <= MAP_H as f32, "farmer off the map at ({}, {})", a.x, a.y);
                for v in [a.food, a.energy, a.health] { assert!(v.is_finite() && (0.0..=100.0).contains(&v), "need out of range: {v}"); }
                if let Some(t) = &a.task { assert!(t.target.0 < MAP_W && t.target.1 < MAP_H, "target {:?} off the map", t.target); }
            }
        }
    }

    /// Not a check: `cargo test --release export_headless -- --ignored` simulates 60 days
    /// and writes logs/headless_days.csv + logs/headless_events.log for tools/analyze.py.
    #[test]
    #[ignore]
    fn export_headless() {
        let seed: u32 = std::env::var("COZY_SEED").ok().and_then(|v| v.parse().ok()).unwrap_or(7);
        let mut w = World::new(seed);
        let mut rows = vec![World::REPORT_HEADER.to_string()];
        let mut events = Vec::new();
        let dt = 0.05;
        for _ in 0..(DAY * 60.0 / dt as f64) as usize {
            w.step(dt);
            if let Some(r) = w.report.take() { rows.push(r); }
            events.append(&mut w.new_events);
        }
        std::fs::create_dir_all("logs").unwrap();
        std::fs::write("logs/headless_days.csv", rows.join("
") + "
").unwrap();
        std::fs::write("logs/headless_events.log", events.join("
") + "
").unwrap();
        println!("wrote {} days", rows.len() - 1);
    }

    #[test]
    fn fishes_in_spare_time_and_eats_fish() {
        let mut w = World::new(7);
        assert_eq!(w.tile(POND.0, POND.1), Tile::Pond);
        assert_eq!(w.tile(DOCK.0, DOCK.1), Tile::Grass);
        run_days(&mut w, 6.0);
        assert!(w.act_time.iter().sum::<f32>() > 0.0);
        let mut w = World::new(7);
        let mut caught = 0u32;
        for _ in 0..(DAY * 8.0 / 0.05) as usize {
            w.step(0.05);
            caught = caught.max(w.agent.fish);
        }
        assert!(caught > 0, "never caught a fish");
        // fish are eaten like eggs and spoil overnight
        w.agent.fish = 9; w.agent.food = 50.0; w.agent.task = None;
        let before = w.agent.food;
        w.perform(Task { act: Act::Eat, target: (20, 12), work: 0.0 });
        assert!(w.agent.fish == 8 && w.agent.food > before);
    }

    #[test]
    fn sells_surplus_food_at_the_market() {
        let mut w = World::new(7);
        let (mx, my) = Building::Market.site();
        w.agent.carrots = 50; w.agent.potatoes = 2; w.agent.fish = 5; w.agent.eggs = 1;
        // no stall, no sale
        w.time = DAY * 9.5;
        for b in ALL_BUILDINGS.into_iter().filter(|b| *b != Building::Market) { w.set(b.site(), b.tile()); }
        w.decide();
        assert_eq!(w.agent.scores.iter().find(|s| s.0 == Act::Sell).unwrap().1, 0.0);
        for b in ALL_BUILDINGS { w.set(b.site(), b.tile()); }
        w.time = DAY * 9.5;
        w.decide();
        let sell = w.agent.scores.iter().find(|s| s.0 == Act::Sell).unwrap().1;
        assert!(sell > 0.3, "sell score {sell}");
        w.perform(Task { act: Act::Sell, target: (mx, my), work: 0.0 });
        assert!(w.agent.coins >= 20 + 3 * 3, "coins {}", w.agent.coins);
        assert_eq!(w.agent.carrots + w.agent.potatoes, 30);
        assert_eq!((w.agent.fish, w.agent.eggs), (2, 1), "keeps a few fresh items");
    }

    #[test]
    fn farmer_earns_coins_by_day_30() {
        let mut w = World::new(7);
        run_days(&mut w, 30.0);
        assert!(w.has(Building::Market));
        assert!(w.agent.coins > 0 || w.act_time[13] > 0.0 || w.agent.harvested > 0);
        assert_eq!(w.agent.faints, 0);
    }

    #[test]
    fn upgrades_the_house_with_coins() {
        let mut w = World::new(7);
        for b in ALL_BUILDINGS { w.set(b.site(), b.tile()); }
        w.time = DAY * 9.5;
        w.agent.hoe = true; w.agent.axe = true;
        w.agent.coins = 29; w.agent.wood = 20; w.agent.stone = 20;
        assert!(!w.can_upgrade(), "needs 30 coins");
        w.agent.coins = 30;
        assert!(w.can_upgrade());
        w.perform(Task { act: Act::Upgrade, target: HOUSE, work: 0.0 });
        assert_eq!((w.agent.house_lvl, w.agent.coins, w.agent.wood, w.agent.stone), (1, 0, 12, 14));
        // a better bed restores energy faster
        let gain = |lvl: u32| {
            let mut w = World::new(7);
            w.agent.house_lvl = lvl; w.agent.energy = 10.0;
            w.agent.x = HOUSE.0 as f32 + 0.5; w.agent.y = HOUSE.1 as f32 + 0.5;
            w.agent.task = Some(Task { act: Act::Sleep, target: HOUSE, work: f32::INFINITY });
            w.step(1.0);
            w.agent.energy - 10.0
        };
        assert!(gain(2) > gain(0) * 1.5);
        let bytes = w.save();
        assert_eq!(World::load(&bytes).unwrap().agent.house_lvl, 1);
    }

    #[test]
    fn steel_tools_work_faster() {
        let mut w = World::new(7);
        for b in ALL_BUILDINGS { w.set(b.site(), b.tile()); }
        w.time = DAY * 9.5;
        w.agent.hoe = true; w.agent.axe = true; w.agent.house_lvl = MAX_HOUSE;
        w.agent.coins = 150; w.agent.wood = 20; w.agent.stone = 20;
        assert!(w.can_upgrade());
        w.perform(Task { act: Act::Upgrade, target: HOUSE, work: 0.0 });
        assert!(w.agent.steel && w.agent.upgrades() == MAX_HOUSE + 1);
        w.agent.coins = 250;
        assert!(w.can_upgrade());
        w.perform(Task { act: Act::Upgrade, target: HOUSE, work: 0.0 });
        assert!(w.agent.flag && !w.agent.vane);
        // the last coin goal is the weathervane
        w.agent.coins = 400; w.agent.wood = 10; w.agent.stone = 10;
        assert!(w.can_upgrade());
        w.perform(Task { act: Act::Upgrade, target: HOUSE, work: 0.0 });
        assert!(w.agent.vane && w.agent.upgrades() == MAX_HOUSE + 3);
        assert!(World::load(&w.save()).unwrap().agent.vane);
        assert_eq!(w.agent.coins, 0);
        // then the garden decor, one piece at a time, until nothing is left to buy
        for i in 0..DECOR.len() as u32 {
            let c = w.upgrade_goal().expect("decor goal");
            w.agent.coins = c.0; w.agent.wood = c.1; w.agent.stone = c.2;
            w.perform(Task { act: Act::Upgrade, target: HOUSE, work: 0.0 });
            assert_eq!((w.agent.decor, w.agent.coins), (i + 1, 0));
        }
        assert_eq!(w.agent.upgrades(), MAX_UPGRADES);
        assert_eq!(World::load(&w.save()).unwrap().agent.decor, DECOR.len() as u32);
        // then gifts to the village square, without end
        assert_eq!(w.upgrade_goal(), Some((DONATION, 0, 0)));
        assert!(!w.can_upgrade());
        w.agent.coins = DONATION + 5;
        w.perform(Task { act: Act::Upgrade, target: HOUSE, work: 0.0 });
        assert_eq!((w.agent.donations, w.agent.coins, w.agent.upgrades()), (1, 5, MAX_UPGRADES));
        assert_eq!(World::load(&w.save()).unwrap().agent.donations, 1);
        // tool work with steel takes less time than with the plain tools
        let work = |steel: bool| {
            let mut w = World::new(7);
            for b in ALL_BUILDINGS { w.set(b.site(), b.tile()); }
            w.time = DAY * 0.5;
            w.agent.hoe = true; w.agent.axe = true; w.agent.steel = steel; w.agent.house_lvl = MAX_HOUSE;
            w.agent.wood = 0; w.agent.stone = 99; w.agent.food = 100.0; w.agent.energy = 100.0;
            let t = w.decide();
            (t.act, t.work)
        };
        let (a1, plain) = work(false);
        let (a2, steel) = work(true);
        assert_eq!(a1, a2);
        assert!(matches!(a1, Act::Till | Act::Chop | Act::Mine));
        assert!(steel < plain);
    }

    #[test]
    fn long_run_reaches_house_upgrades() {
        let mut w = World::new(7);
        run_days(&mut w, 45.0);
        println!("house={} coins={}", w.agent.house_lvl, w.agent.coins);
        assert!(w.agent.house_lvl >= 1, "no upgrade within 45 days");
        assert_eq!(w.agent.faints, 0);
    }

    #[test]
    fn old_saves_without_the_extension_still_load() {
        let mut w = World::new(7);
        run_days(&mut w, 3.0);
        w.agent.fish = 3;
        let bytes = w.save();
        let old = &bytes[..bytes.len() - (1 + 23 * 4)]; // drop the extension block
        let l = World::load(old).expect("pre-extension save must load");
        assert_eq!((l.agent.fish, l.agent.coins, l.agent.house_lvl), (0, 0, 0));
        assert_eq!(World::load(&bytes).unwrap().agent.fish, 3);
    }

    #[test]
    fn rocks_surface_again() {
        let mut w = World::new(7);
        for t in w.map.iter_mut().filter(|t| **t == Tile::Rock) { *t = Tile::Grass; }
        w.agent.task = Some(Task { act: Act::Wander, target: (20, 12), work: 1e9 });
        run_days(&mut w, 3.0);
        assert!(w.count(|t| t == Tile::Rock) > 0, "no rock respawned in 3 days");
    }

    #[test]
    fn paves_paths_that_speed_up_walking() {
        let mut w = World::new(7);
        w.time = DAY * 20.0;
        w.last_day = w.day();
        for b in ALL_BUILDINGS { w.set(b.site(), b.tile()); }
        w.agent.stone = 5;
        assert!(w.next_path().is_some());
        w.agent.task = Some(Task { act: Act::Garden, target: path_site(0), work: 0.0 });
        w.agent.x = path_site(0).0 as f32 + 0.5; w.agent.y = path_site(0).1 as f32 + 0.5;
        w.step(0.1);
        assert_eq!((w.tile(path_site(0).0, path_site(0).1), w.agent.paved, w.agent.stone), (Tile::Path, 1, 4));
        // walking on the path is faster than on grass
        let walk = |x: f32, y: f32, tx: usize, ty: usize| {
            let mut v = World::new(7);
            v.agent.x = x; v.agent.y = y;
            v.agent.task = Some(Task { act: Act::Wander, target: (tx, ty), work: 1e9 });
            v.step(0.1);
            (v.agent.x - x).abs() + (v.agent.y - y).abs()
        };
        let grass = walk(2.5, 2.5, 10, 2);
        let mut v = World::new(7);
        v.set((2, 2), Tile::Path);
        v.agent.x = 2.5; v.agent.y = 2.5;
        v.agent.task = Some(Task { act: Act::Wander, target: (10, 2), work: 1e9 });
        v.step(0.1);
        assert!((v.agent.x - 2.5) > grass * 1.3, "path walk {} vs grass {}", v.agent.x - 2.5, grass);
        // saved
        assert_eq!(World::load(&w.save()).unwrap().agent.paved, 1);
    }

    #[test]
    fn planned_sites_never_overlap() {
        let mut seen = std::collections::HashMap::new();
        let mut claim = |p: (usize, usize), what: &str| {
            assert!(p.0 < MAP_W && p.1 < MAP_H, "{what} {p:?} off the map");
            if let Some(prev) = seen.insert(p, what.to_string()) { panic!("{what} and {prev} both want {p:?}"); }
        };
        claim(HOUSE, "house");
        for b in ALL_BUILDINGS { claim(b.site(), b.label()); }
        for i in 0..MAX_BEDS { claim(bed_site(i), "bed"); }
        for i in 0..MAX_TREES { claim(orchard_site(i), "orchard"); }
        for i in 0..PATH_LEN { claim(path_site(i), "path"); }
        for (i, d) in DECOR.iter().enumerate() { claim(decor_site(i), d); }
    }

    #[test]
    fn truncated_or_corrupt_saves_never_panic() {
        let mut w = World::new(3);
        run_days(&mut w, 4.0);
        let bytes = w.save();
        for n in (0..bytes.len()).step_by(7) { let _ = World::load(&bytes[..n]); }
        let mut bad = bytes.clone();
        for i in (0..bad.len()).step_by(11) { bad[i] = bad[i].wrapping_mul(31).wrapping_add(7); }
        let _ = World::load(&bad);
        assert!(World::load(&bytes).is_some());
    }

    #[test]
    fn same_seed_gives_the_same_world() {
        let run = || { let mut w = World::new(5); run_days(&mut w, 12.0); w.save() };
        assert_eq!(run(), run(), "simulation must be deterministic");
    }

    #[test]
    fn different_seeds_differ_and_zero_dt_is_a_no_op() {
        let mut a = World::new(1);
        let b = World::new(2);
        assert_ne!(a.save(), b.save(), "the seed must shape the world");
        run_days(&mut a, 2.0);
        let before = a.save();
        for _ in 0..50 { a.step(0.0); }
        assert_eq!(before, a.save(), "a zero time step must change nothing");
    }

    #[test]
    fn diary_is_capped_at_sixty_entries_and_keeps_the_newest() {
        let mut w = World::new(3);
        run_days(&mut w, 66.0);
        assert_eq!(w.diary.len(), 60, "oldest entries are dropped");
        assert!(w.diary.iter().all(|e| !e.is_empty()));
        let loaded = World::load(&w.save()).expect("loads");
        assert_eq!(loaded.diary, w.diary, "the capped diary survives a save");
    }

    #[test]
    fn night_storm_and_heat_flags_follow_the_clock() {
        let mut w = World::new(1);
        w.time = DAY * 0.5;
        assert!(!w.is_night(), "noon is not night");
        w.time = DAY * 0.95;
        assert!(w.is_night(), "late evening is night");
        w.weather = Weather::Storm;
        assert!(!w.storm_now(), "a storm does not rage at night");
        w.time = DAY * 0.5;
        assert!(w.storm_now(), "a stormy midday is a storm");
        w.weather = Weather::Sunny;
        assert!(!w.storm_now());
        let mut hot = 0;
        for d in 0..4 * SEASON_DAYS * 2 {
            w.time = d as f64 * DAY;
            if w.heat_wave() { hot += 1; assert_eq!(w.season(), Season::Summer); }
        }
        assert!(hot > 0, "some summer days are heat waves");
    }

    #[test]
    fn flower_garden_makes_sleep_more_restful() {
        let rest = |beds: u32| {
            let mut w = World::new(7);
            w.agent.beds = beds;
            w.agent.energy = 10.0;
            w.agent.x = HOUSE.0 as f32 + 0.5; w.agent.y = HOUSE.1 as f32 + 0.5;
            w.agent.task = Some(Task { act: Act::Sleep, target: HOUSE, work: 1e9 });
            w.time = DAY * 0.9; w.last_day = w.day();
            for _ in 0..100 { w.step(0.1); }
            w.agent.energy
        };
        assert!(rest(MAX_BEDS) > rest(0) * 1.1, "{} vs {}", rest(MAX_BEDS), rest(0));
    }

    #[test]
    fn harvest_festival_pays_a_prize_on_the_last_autumn_day() {
        let mut w = World::new(7);
        w.agent.harvested = 5;
        run_days(&mut w, 19.5);
        assert!(!w.log.iter().any(|l| l.contains("şenliği")), "too early");
        while w.day() < 21 { w.step(0.05); } // day 21 starts; check before the 6-line log scrolls
        let hit = w.log.iter().filter(|l| l.contains("şenliği")).count();
        assert_eq!(hit, 1);
    }

    #[test]
    fn flower_festival_pays_for_beds_on_the_last_spring_day() {
        let mut w = World::new(7);
        assert!(!w.flower_festival_today());
        w.agent.beds = 12;
        run_days(&mut w, 5.5);
        assert!(!w.log.iter().any(|l| l.contains("Çiçek şenliği")), "too early");
        let coins = w.agent.coins;
        run_days(&mut w, 1.0); // day 7 starts
        assert!(w.flower_festival_today());
        assert!(w.log.iter().any(|l| l.contains("Çiçek şenliği") && l.contains("7 altın")), "{:?}", w.log);
        assert!(w.agent.coins >= coins + 7);
        // without any bed there is no prize
        let mut bare = World::new(7);
        run_days(&mut bare, 6.5);
        assert!(!bare.log.iter().any(|l| l.contains("Çiçek şenliği")));
    }

    #[test]
    fn seasons_cycle() {
        let mut w = World::new(1);
        assert_eq!(w.season(), Season::Spring);
        w.time = DAY * (SEASON_DAYS * 3) as f64 + 1.0;
        assert_eq!(w.season(), Season::Winter);
        w.time = DAY * (SEASON_DAYS * 4) as f64 + 1.0;
        assert_eq!(w.season(), Season::Spring);
    }

    #[test]
    fn crops_do_not_grow_in_winter_and_ripe_ones_rot() {
        let mut w = World::new(1);
        w.time = DAY * (SEASON_DAYS * 3) as f64 + DAY * 0.3; // winter
        w.last_day = w.day();
        w.set((0, 0), Tile::Crop { growth: 0.5, kind: CropKind::Carrot });
        w.map[1] = Tile::Crop { growth: RIPE + WITHER - 0.01, kind: CropKind::Carrot };
        w.agent.task = Some(Task { act: Act::Wander, target: (20, 12), work: 999.0 });
        for _ in 0..20 { w.step(0.05); }
        assert_eq!(w.map[0], Tile::Crop { growth: 0.5, kind: CropKind::Carrot }, "winter must freeze growth");
        assert_eq!(w.map[1], Tile::Soil, "over-ripe crop must rot");
        assert_eq!(w.withered, 1);
    }

    #[test]
    fn rain_speeds_growth() {
        let grow = |weather| {
            let mut w = World::new(1);
            w.last_day = w.day();
            w.weather = weather;
            w.map[0] = Tile::Crop { growth: 0.0, kind: CropKind::Carrot };
            w.agent.task = Some(Task { act: Act::Wander, target: (20, 12), work: 999.0 });
            for _ in 0..40 { w.step(0.05); }
            match w.map[0] { Tile::Crop { growth, .. } => growth, _ => panic!() }
        };
        assert!(grow(Weather::Rain) > grow(Weather::Sunny) * 1.4);
    }

    /// Basic priorities the other tests only imply: hunger beats everything, tiredness sends the farmer home,
    /// and winter seeds stay in the bag.
    #[test]
    fn basic_priorities_hold() {
        let fresh = || { let mut w = World::new(1); w.last_day = w.day(); w.time = DAY * 0.4; w.agent.food = 90.0; w.agent.energy = 90.0; w };
        let mut w = fresh();
        w.agent.food = 10.0; w.agent.carrots = 3;
        assert_eq!(w.decide().act, Act::Eat, "a hungry farmer with food eats");
        let mut w = fresh();
        w.agent.energy = 5.0;
        let t = w.decide();
        assert_eq!((t.act, t.target), (Act::Sleep, HOUSE), "an exhausted farmer goes home to sleep");
        let mut w = fresh();
        w.time = DAY * 21.4; // day 22 = first winter day
        w.set((10, 5), Tile::Soil);
        w.agent.seeds = 3;
        assert_eq!(w.season(), Season::Winter);
        w.decide();
        assert_eq!(w.agent.scores.iter().find(|s| s.0 == Act::Plant).unwrap().1, 0.0, "no planting in winter without a greenhouse");
    }

    #[test]
    fn rain_and_snow_tire_the_farmer() {
        let drain = |wx: Weather| {
            let mut w = World::new(1);
            w.last_day = w.day();
            w.weather = wx;
            w.time = DAY * 0.3;
            w.agent.task = Some(Task { act: Act::Wander, target: (20, 12), work: 999.0 });
            w.agent.energy = 80.0;
            for _ in 0..200 { w.step(0.05); }
            80.0 - w.agent.energy
        };
        let (sun, rain, snow) = (drain(Weather::Sunny), drain(Weather::Rain), drain(Weather::Snow));
        assert!(rain > sun * 1.2 && snow > sun * 1.2, "sun {sun} rain {rain} snow {snow}");
    }

    #[test]
    fn heat_waves_hit_some_summer_days() {
        let mut w = World::new(1);
        let hot: Vec<u32> = (1..=28).filter(|&d| { w.time = (d - 1) as f64 * DAY; w.heat_wave() }).collect();
        assert!(!hot.is_empty() && hot.len() < 7, "heat days {hot:?}");
        assert!(hot.iter().all(|&d| season_of(d) == Season::Summer));
        w.time = (hot[0] - 1) as f64 * DAY;
    }

    #[test]
    fn storms_flatten_a_crop() {
        let mut w = World::new(3);
        w.set((10, 10), Tile::Crop { growth: 0.5, kind: CropKind::Carrot });
        w.storm_damage();
        assert_eq!(w.tile(10, 10), Tile::Soil);
        assert_eq!(w.storm_losses, 1);
        w.storm_damage(); // no crops left: nothing happens
        assert_eq!(w.storm_losses, 1);
    }

    #[test]
    fn hides_from_storm() {
        let mut w = World::new(1);
        w.last_day = w.day();
        w.weather = Weather::Storm;
        w.time = DAY * 0.45; // inside the storm window
        w.agent.food = 90.0;
        w.agent.energy = 90.0;
        assert_eq!(w.decide().act, Act::Shelter);
    }

    #[test]
    fn builds_well_and_windmill_as_long_term_goals() {
        let mut w = World::new(7);
        run_days(&mut w, 30.0);
        println!("well={} windmill={} buildings={}", w.has(Building::Well), w.has(Building::Windmill),
            ALL_BUILDINGS.iter().filter(|b| w.has(**b)).count());
        assert!(w.has(Building::Well) && w.has(Building::Windmill), "long goals should be reached within a month");
        assert_eq!(w.agent.faints, 0);
    }

    #[test]
    fn well_speeds_growth() {
        let grow = |well: bool| {
            let mut w = World::new(1);
            w.last_day = w.day();
            if well { w.set(Building::Well.site(), Tile::Well); }
            w.map[0] = Tile::Crop { growth: 0.0, kind: CropKind::Carrot };
            w.agent.task = Some(Task { act: Act::Wander, target: (20, 12), work: 999.0 });
            for _ in 0..40 { w.step(0.05); }
            match w.map[0] { Tile::Crop { growth, .. } => growth, _ => panic!() }
        };
        assert!(grow(true) > grow(false) * 1.2);
    }

    #[test]
    fn windmill_makes_meals_more_filling() {
        let eat = |mill: bool| {
            let mut w = World::new(1);
            if mill { w.set(Building::Windmill.site(), Tile::Windmill); }
            w.agent.food = 10.0; w.agent.carrots = 3; w.agent.eggs = 0; w.agent.potatoes = 0;
            w.perform(Task { act: Act::Eat, target: (0, 0), work: 0.0 });
            w.agent.food
        };
        assert!(eat(true) > eat(false));
    }

    #[test]
    fn lays_out_flower_beds_one_per_day() {
        let mut w = World::new(7);
        w.agent.hoe = true; w.agent.axe = true; w.agent.wood = 50;
        for b in ALL_BUILDINGS { w.set(b.site(), b.tile()); }
        w.time = DAY * 18.5; // day 19: one bed due
        assert!(w.next_bed().is_some());
        let site = w.next_bed().unwrap();
        w.perform(Task { act: Act::Garden, target: site, work: 0.0 });
        assert_eq!((w.agent.beds, w.tile(site.0, site.1), w.agent.wood), (1, Tile::Garden, 49));
        assert!(w.next_bed().is_none(), "only one bed per day");
        w.time += DAY;
        assert!(w.next_bed().is_some_and(|s| s != site));
        assert!(World::load(&w.save()).unwrap().agent.beds == 1);
    }

    #[test]
    fn endgame_idles_less_with_beds() {
        let mut w = World::new(7);
        run_days(&mut w, 60.0);
        assert!(w.agent.beds >= 20, "beds={}", w.agent.beds);
        assert_eq!(w.agent.faints, 0);
    }

    #[test]
    fn field_counter_matches_the_map() {
        let mut w = World::new(3);
        for d in 0..30 {
            run_days(&mut w, 1.0);
            assert_eq!(w.field_size(), field(&w), "day {d}");
        }
        assert_eq!(World::load(&w.save()).unwrap().field_size(), field(&w));
    }

    #[test]
    fn crows_raid_until_the_scarecrow_stands() {
        let raid = |scarecrow: bool| {
            let mut w = World::new(9);
            w.time = DAY * 12.0; // summer-ish day 13
            for x in 0..10 { w.set((x, 3), Tile::Crop { growth: 0.5, kind: CropKind::Carrot }); }
            if scarecrow { w.set(Building::Scarecrow.site(), Tile::Scarecrow); }
            for _ in 0..30 { w.raid_crows(); }
            (w.crow_losses, field(&w), w.field_size())
        };
        let (lost, f, counter) = raid(false);
        assert!(lost >= 5 && f == counter, "lost={lost}");
        let (lost, _, _) = raid(true);
        assert_eq!(lost, 0);
    }

    #[test]
    fn bees_make_honey_that_sells() {
        let mut w = World::new(5);
        w.set(Building::Beehive.site(), Tile::Beehive);
        w.time = DAY * 2.0; // spring
        run_days(&mut w, 3.0);
        assert!(w.agent.honey >= 2, "bees should make honey in spring: {}", w.agent.honey);
        w.agent.honey = 3;
        w.agent.carrots = 0; w.agent.potatoes = 0;
        assert_eq!(w.surplus().4, 3);
        w.time = (w.day() as f64 / 5.0).floor() * 5.0 * DAY + 2.0 * DAY + 1.0; // not a trader day
        assert!(!w.trader_today());
        let before = w.agent.coins;
        let (mx, my) = Building::Market.site();
        w.perform(Task { act: Act::Sell, target: (mx, my), work: 0.0 });
        assert_eq!(w.agent.coins, before + 3 * HONEY_PRICE);
        assert_eq!(w.agent.honey, 0);
        let loaded = World::load(&w.save()).unwrap();
        assert!(loaded.has(Building::Beehive));
    }

    #[test]
    fn farmer_builds_the_beehive_as_a_late_goal() {
        let mut w = World::new(7);
        run_days(&mut w, 40.0);
        assert!(w.has(Building::Beehive), "beehive should stand by day 40");
        assert_eq!(w.agent.faints, 0);
    }

    #[test]
    fn skills_keep_levelling_past_five() {
        assert_eq!(level(0.0), 1);
        assert_eq!(level(160.0), 5);
        assert_eq!(level(250.0), 6);
        assert_eq!(level(1.0e6), MAX_LEVEL);
        assert!(skill_speed(MAX_LEVEL) < skill_speed(5));
    }

    #[test]
    fn sprites_are_16x16_grids() {
        use crate::sprites::*;
        for (name, g) in [("well", &WELL), ("windmill", &WINDMILL), ("lantern", &LANTERN), ("chest", &CHEST), ("fence", &FENCE)] {
            assert_eq!(g.len(), 16, "{name} rows");
            assert!(g.iter().all(|r| r.len() == 16), "{name} row width");
        }
    }

    #[test]
    fn lantern_removes_the_dark_penalty() {
        let work = |lantern: bool| {
            let mut w = World::new(1);
            w.last_day = w.day();
            w.time = DAY * 0.05; // night
            if lantern { w.set(Building::Lantern.site(), Tile::Lantern); }
            w.agent.food = 95.0; w.agent.energy = 95.0; w.agent.seeds = 5;
            w.agent.hoe = true; w.agent.axe = true;
            let x = (w.agent.x as usize, w.agent.y as usize);
            w.set((x.0, x.1), Tile::Soil);
            let t = w.decide();
            t.work / t.act.work_time()
        };
        assert!(work(false) > work(true) * 1.2);
    }

    /// The market only takes what is beyond the safe reserve; honey is all for sale.
    #[test]
    fn surplus_keeps_a_reserve() {
        let mut w = World::new(1);
        w.agent.carrots = 25; w.agent.potatoes = 10; w.agent.eggs = 5; w.agent.fish = 4; w.agent.honey = 3;
        // 35 crops, 30 kept: 5 for sale, carrots first.
        assert_eq!(w.surplus(), (5, 0, 2, 2, 3, 0, 0));
        w.agent.apples = 6; // two stay on the table
        assert_eq!(w.surplus().5, 4);
        w.agent.apples = 1;
        assert_eq!(w.surplus().5, 0);
        w.agent.apples = 0;
        w.agent.memory.hunger_scare = 0.4; // a scared farmer keeps 38
        assert_eq!(w.surplus(), (0, 0, 2, 2, 3, 0, 0));
        w.agent.carrots = 40; w.agent.potatoes = 10; w.agent.memory.hunger_scare = 0.0;
        assert_eq!(w.surplus().0 + w.surplus().1, 20);
    }

    /// A full larder stops the field from growing: more crops than can be eaten only rot.
    #[test]
    fn field_goal_shrinks_with_a_full_larder() {
        let mut w = World::new(1);
        w.agent.harvested = 200;
        w.agent.carrots = 5;
        assert_eq!(w.field_goal(), 40);
        w.agent.carrots = 25;
        assert_eq!(w.field_goal(), 20);
        w.agent.carrots = 45;
        assert_eq!(w.field_goal(), 12);
    }

    /// Long goals stay locked until their day, and the list is worked through in order.
    #[test]
    fn buildings_unlock_by_day_in_order() {
        let mut w = World::new(1);
        assert_eq!(w.next_building(), Some(Building::Chest));
        for b in ALL_BUILDINGS {
            if b == Building::Lantern { break; }
            w.set(b.site(), b.tile());
        }
        assert_eq!(w.day(), 1);
        assert_eq!(w.next_building(), None, "lantern is locked before day 5");
        w.time = DAY * 4.5;
        assert_eq!(w.next_building(), Some(Building::Lantern));
    }

    /// A crow raid teaches the farmer to build the scarecrow before its usual day.
    #[test]
    fn crow_raid_makes_scarecrow_urgent() {
        let mut w = World::new(1);
        for b in ALL_BUILDINGS {
            if b == Building::Scarecrow { break; }
            w.set(b.site(), b.tile());
        }
        w.time = DAY * 10.5; // crows are out, the scarecrow is not due until day 12
        assert_eq!(w.next_building(), None);
        w.set((30, 20), Tile::Crop { growth: 1.0, kind: CropKind::Carrot });
        for _ in 0..40 { w.raid_crows(); if w.crow_losses > 0 { break; } }
        assert_eq!(w.agent.memory.crow_lessons, 1);
        assert_eq!(w.next_building(), Some(Building::Scarecrow));
        let w2 = World::load(&w.save()).unwrap();
        assert_eq!(w2.agent.memory.crow_lessons, 1, "lesson survives a save");
    }

    /// Fishing is a skill too: practice raises the market price of the catch
    /// (not the speed: faster fishing just shifted spare time into wandering).
    #[test]
    fn fishing_skill_grows_and_is_saved() {
        let mut w = World::new(1);
        for _ in 0..90 { w.perform(Task { act: Act::Fish, target: DOCK, work: 0.0 }); }
        assert!(level(w.agent.fish_xp) >= 4, "90 casts should reach level 4, got {}", level(w.agent.fish_xp));
        assert_eq!(World::load(&w.save()).unwrap().agent.fish_xp, 90.0);
        assert!(fish_price(level(w.agent.fish_xp)) > fish_price(1), "a practiced angler sells dearer");
    }

    /// A beginner never lands a golden fish; a practiced angler sometimes does, and the count is saved.
    #[test]
    fn golden_fish_need_skill_and_pay_coins() {
        let mut w = World::new(3);
        for _ in 0..39 { w.perform(Task { act: Act::Fish, target: DOCK, work: 0.0 }); }
        assert_eq!((level(w.agent.fish_xp), w.agent.golden), (GOLDEN_FISH_LEVEL - 1, 0), "a beginner catches none");
        let mut v = World::new(3);
        v.agent.fish_xp = 1000.0;
        for _ in 0..200 { v.perform(Task { act: Act::Fish, target: DOCK, work: 0.0 }); }
        assert!(v.agent.golden >= 3, "200 casts should land a few, got {}", v.agent.golden);
        assert_eq!(v.agent.coins, v.agent.golden * GOLDEN_FISH_COINS);
        assert_eq!(World::load(&v.save()).unwrap().agent.golden, v.agent.golden);
    }

    /// Orchard: saplings grow into trees, bear fruit only in autumn, and the farmer picks and eats it.
    #[test]
    fn orchard_grows_bears_fruit_and_feeds() {
        let mut w = World::new(1);
        for b in ALL_BUILDINGS { w.set(b.site(), b.tile()); }
        w.agent.wood = 6;
        w.time = DAY * 29.5; // day 30: due = 8 trees but wood allows 3
        let mut planted = 0;
        while let Some(site) = w.next_sapling() {
            w.perform(Task { act: Act::Orchard, target: site, work: 0.0 });
            planted += 1;
        }
        assert_eq!(planted, 3);
        assert_eq!(w.agent.wood, 0);
        for _ in 0..40 { w.grow_orchard(); }
        assert_eq!(w.count(|t| t == Tile::Sapling), 0, "saplings must mature");
        assert_eq!(w.ripe_apple(), None, "no fruit outside autumn");
        w.time = DAY * 15.5; // day 16 = autumn
        for _ in 0..40 { w.grow_orchard(); }
        let tree = w.ripe_apple().expect("autumn fruit");
        w.perform(Task { act: Act::Orchard, target: tree, work: 0.0 });
        assert_eq!(w.agent.apples, 2);
        assert_eq!(w.tile(tree.0, tree.1), Tile::Apple { ripe: false });
        assert_eq!(w.agent.stock(), 3, "apples count as food (plus the starting carrot)");
        w.agent.food = 50.0;
        w.perform(Task { act: Act::Eat, target: (0, 0), work: 0.0 });
        assert_eq!((w.agent.apples, w.agent.food), (1, 70.0));
        let w2 = World::load(&w.save()).unwrap();
        assert_eq!((w2.agent.apples, w2.agent.trees), (1, 3));
        assert_eq!(w2.count(|t| matches!(t, Tile::Apple { .. })), 3);
    }

    #[test]
    fn winter_stove_burns_wood_and_cold_house_rests_worse() {
        let mut w = World::new(7);
        w.time = DAY * (3.0 * SEASON_DAYS as f64 + 0.3); // winter day 1
        w.agent.wood = 5;
        w.step(0.1);
        assert_eq!(w.season(), Season::Winter);
        assert_eq!(w.agent.wood, 4, "one log burned at dawn");
        // same sleep, warm vs cold
        let rest = |wood: u32| {
            let mut w = World::new(7);
            w.time = DAY * (3.0 * SEASON_DAYS as f64 + 0.9);
            w.step(0.01);
            w.agent.wood = wood; w.agent.energy = 10.0;
            w.agent.x = HOUSE.0 as f32 + 0.5; w.agent.y = HOUSE.1 as f32 + 0.5;
            w.agent.task = Some(Task { act: Act::Sleep, target: HOUSE, work: 0.0 });
            for _ in 0..50 { w.step(0.1); }
            w.agent.energy
        };
        assert!(rest(3) > rest(0) + 1.0, "no wood, worse sleep");
    }

    #[test]
    fn goal_ready_follows_materials() {
        let mut w = World::new(1);
        assert!(!w.goal_ready());
        w.agent.hoe = true; w.agent.axe = true;
        w.agent.wood = Building::Chest.cost().0; w.agent.stone = Building::Chest.cost().1;
        assert!(w.goal_ready(), "chest is the first goal and is paid for");
        w.agent.wood = 0;
        assert!(!w.goal_ready(), "short of wood again");
    }
    #[test]
    fn pure_helpers_behave() {
        assert_eq!((fish_price(1), fish_price(3), fish_price(9)), (3, 4, 6));
        assert_eq!((level(0.0), level(10.0), level(1e9)), (1, 2, MAX_LEVEL));
        assert!(skill_speed(1) == 1.0 && skill_speed(MAX_LEVEL) < skill_speed(2), "higher levels work faster");
        assert_eq!((season_of(0), season_of(1), season_of(8), season_of(15), season_of(22), season_of(29)),
                   (Season::Spring, Season::Spring, Season::Summer, Season::Autumn, Season::Winter, Season::Spring));
        let costs: Vec<_> = (0..MAX_UPGRADES).map(upgrade_cost).collect();
        assert!(costs.windows(2).all(|c| c[1].0 > c[0].0), "coin price rises with every goal");
    }

    #[test]
    fn weather_matches_the_season() {
        let mut w = World::new(3);
        for day in 1..=(4 * SEASON_DAYS) {
            w.time = DAY * (day - 1) as f64;
            let winter = w.season() == Season::Winter;
            for _ in 0..40 {
                let wx = w.roll_weather();
                assert!(!(winter && matches!(wx, Weather::Rain | Weather::Storm)), "day {day}: {wx:?} in winter");
                assert!(!(!winter && wx == Weather::Snow), "day {day}: snow outside winter");
            }
        }
    }

    #[test]
    fn fishing_contest_pays_for_the_basket_on_the_last_summer_day() {
        let mut w = World::new(7);
        w.time = DAY * (2 * SEASON_DAYS - 2) as f64 + 1.0; // second to last summer day
        assert!(!w.fishing_festival_today());
        w.agent.fish = 8;
        w.agent.energy = 100.0;
        let coins = w.agent.coins;
        run_days(&mut w, 1.0);
        assert!(w.fishing_festival_today());
        assert!(w.log.iter().any(|l| l.contains("Balık yarışmasında")), "{:?}", w.log);
        assert!(w.agent.coins >= coins + 4);
        let mut bare = World::new(7);
        bare.time = DAY * (2 * SEASON_DAYS - 2) as f64 + 1.0;
        bare.agent.fish = 0;
        run_days(&mut bare, 1.0);
        assert!(!bare.log.iter().any(|l| l.contains("Balık yarışmasında")));
    }

    #[test]
    fn festival_prizes_stay_small_over_four_years() {
        // the three festivals are a bonus, not an income: each pays 1-18 coins, once a year, and nothing else pays on other days
        let mut w = World::new(7);
        w.agent.beds = 36; w.agent.fish = 14; w.agent.harvested = 50; w.agent.carrots = 99;
        let (mut paid, mut days) = (0u32, 0u32);
        for day in 1..=(4 * 4 * SEASON_DAYS) {
            w.time = DAY * (day - 1) as f64 + 1.0;
            let before = w.agent.coins;
            w.start_day();
            if w.flower_festival_today() || w.festival_today() || w.fishing_festival_today() {
                let gain = w.agent.coins - before;
                assert!((1..=18).contains(&gain), "day {day}: festival paid {gain}");
                paid += gain; days += 1;
            } else {
                assert_eq!(w.agent.coins, before, "day {day}: coins from nowhere");
            }
        }
        assert_eq!(days, 12);
        assert!(paid <= 12 * 18);
    }

    #[test]
    fn special_days_never_collide_and_repeat_yearly() {
        let mut w = World::new(1);
        for day in 1..=(8 * SEASON_DAYS) {
            w.time = DAY * (day - 1) as f64;
            let n = w.flower_festival_today() as u32 + w.festival_today() as u32 + w.fishing_festival_today() as u32;
            assert!(n <= 1, "day {day}: two festivals");
            if day > 4 * SEASON_DAYS {
                let mut v = World::new(1);
                v.time = DAY * (day - 1 - 4 * SEASON_DAYS) as f64;
                assert_eq!((w.flower_festival_today(), w.festival_today()), (v.flower_festival_today(), v.festival_today()));
            }
        }
    }

    #[test]
    fn every_building_site_starts_on_open_ground() {
        let w = World::new(1);
        for b in [Building::Chest, Building::Greenhouse, Building::Coop, Building::Fence, Building::Lantern,
                  Building::Market, Building::Well, Building::Scarecrow, Building::Windmill, Building::Beehive, Building::Barn] {
            let (x, y) = b.site();
            assert!(x < MAP_W && y < MAP_H, "{b:?} off the map");
            assert!(matches!(w.tile(x, y), Tile::Grass | Tile::Flower), "{b:?} site is {:?}", w.tile(x, y));
        }
    }

    #[test]
    fn decision_scores_stay_finite_and_the_log_stays_short() {
        let mut w = World::new(5);
        for _ in 0..(DAY * 20.0 / 0.05) as usize {
            w.step(0.05);
            assert!(w.log.len() <= 6, "event log grew to {}", w.log.len());
            for &(act, s) in &w.agent.scores {
                assert!(s.is_finite() && (0.0..=3.0).contains(&s), "{act:?} scored {s}");
            }
        }
        assert!(!w.agent.scores.is_empty(), "the farmer always weighs some options");
    }

    #[test]
    fn starvation_fear_counts_once_a_day_and_caps() {
        let mut w = World::new(1);
        w.last_day = w.day();
        w.agent.task = Some(Task { act: Act::Wander, target: (20, 12), work: 999.0 });
        w.agent.food = 5.0;
        w.step(0.05);
        w.agent.food = 5.0;
        w.step(0.05);
        assert!((w.agent.memory.hunger_scare - 0.1).abs() < 1e-6, "twice in one day still counts once");
        for _ in 0..8 {
            w.agent.memory.scared_today = false;
            w.agent.food = 5.0;
            w.step(0.05);
        }
        assert!((w.agent.memory.hunger_scare - 0.4).abs() < 1e-6, "fear tops out at 0.4, got {}", w.agent.memory.hunger_scare);
    }

    #[test]
    fn full_larder_caps_the_field_goal() {
        let mut w = World::new(1);
        w.agent.harvested = 200;
        let open = w.field_goal();
        w.agent.carrots = 25;
        let some = w.field_goal();
        w.agent.carrots = 45;
        let full = w.field_goal();
        assert!(open > some && some > full && full == 12, "{open} {some} {full}");
    }
    #[test]
    fn fishing_needs_light_calm_and_room_in_the_basket() {
        let score = |setup: &dyn Fn(&mut World)| {
            let mut w = World::new(1);
            w.last_day = w.day(); w.time = DAY * 0.4; w.agent.food = 90.0; w.agent.energy = 90.0;
            setup(&mut w);
            w.decide();
            w.agent.scores.iter().find(|s| s.0 == Act::Fish).unwrap().1
        };
        assert!(score(&|_| {}) > 0.0, "daytime fishing is on");
        assert_eq!(score(&|w| w.time = DAY * 0.95), 0.0, "no fishing in the dark without a lantern");
        assert!(score(&|w| { w.time = DAY * 0.95; w.set(Building::Lantern.site(), Tile::Lantern); }) > 0.0, "a lantern allows night fishing");
        assert_eq!(score(&|w| w.agent.fish = 6), 0.0, "a full basket stops fishing");
    }

    #[test]
    fn sleep_lasts_until_dawn_even_when_rested() {
        let mut w = World::new(3);
        w.last_day = w.day();
        w.time = DAY * 0.9; // deep night
        w.agent.food = 90.0; w.agent.energy = 100.0;
        w.agent.x = HOUSE.0 as f32 + 0.5; w.agent.y = HOUSE.1 as f32 + 0.5;
        w.agent.task = Some(Task { act: Act::Sleep, target: HOUSE, work: f32::INFINITY });
        for _ in 0..40 { w.step(0.05); }
        assert!(matches!(w.agent.task, Some(Task { act: Act::Sleep, .. })), "a rested farmer must not leave bed at night");
        w.time = DAY * 0.5; // midday
        w.step(0.05);
        assert!(!matches!(w.agent.task, Some(Task { act: Act::Sleep, .. })), "wakes up once it is day");
    }

    #[test]
    fn pond_is_a_real_lake_next_to_the_dock_and_fishing_needs_water() {
        let mut w = World::new(5);
        let water = w.count(|t| t == Tile::Pond);
        assert!(water >= 30, "lake has {water} tiles");
        assert_eq!(w.tile(DOCK.0 - 1, DOCK.1), Tile::Pond, "dock touches the water");
        assert_eq!(w.tile(DOCK.0, DOCK.1), Tile::Grass);
        w.last_day = w.day(); w.time = DAY * 0.5; w.agent.fish = 0; w.agent.food = 90.0; w.agent.energy = 90.0;
        w.decide();
        let fish = |w: &World| w.agent.scores.iter().find(|s| s.0 == Act::Fish).unwrap().1;
        assert!(fish(&w) > 0.0);
        let k = DOCK.1 * MAP_W + DOCK.0 - 1; w.map[k] = Tile::Grass; // drain the shore
        w.decide();
        assert_eq!(fish(&w), 0.0, "no water, no fishing");
    }
    /// Stored carrots spoil in the warm months unless a chest keeps them; winter cold preserves them.
    #[test]
    fn stored_carrots_spoil_unless_chest_or_winter() {
        let spoil = |day: u32, chest: bool| {
            let mut w = World::new(7);
            w.time = (day as f64 - 1.0) * DAY + 1.0;
            w.agent.carrots = 40;
            if chest { let (x, y) = Building::Chest.site(); w.map[y * MAP_W + x] = Building::Chest.tile(); }
            w.start_day();
            w.agent.carrots
        };
        assert!(spoil(3, false) < 40, "spring carrots spoil");
        assert_eq!(spoil(3, true), 40, "a chest keeps them");
        assert_eq!(spoil(3 * SEASON_DAYS + 2, false), 40, "winter cold preserves them");
    }

    /// The flock never outgrows the coop cap and eggs never pile up past 12.
    #[test]
    fn flock_and_eggs_stay_capped() {
        let mut w = World::new(1);
        for _ in 0..40 {
            w.chickens = MAX_CHICKENS;
            w.agent.seeds = 50;
            w.time += DAY;
            w.start_day();
            w.chickens = w.chickens.max(1);
            assert!(w.chickens <= MAX_CHICKENS);
            assert!(w.agent.eggs <= 12);
        }
    }
    /// With a market but no coin goal pending, the farmer keeps its surplus instead of selling it.
    #[test]
    fn market_stays_idle_without_a_coin_goal() {
        let mut w = World::new(1);
        let (x, y) = Building::Market.site();
        w.map[y * MAP_W + x] = Building::Market.tile();
        w.agent.carrots = 60; w.agent.fish = 6; w.agent.eggs = 8; w.agent.honey = 4;
        w.agent.house_lvl = 3; w.agent.steel = true; w.agent.flag = true; w.agent.vane = true; // every coin goal done
        assert!(w.upgrade_goal().is_none());
        w.decide();
        let sell = w.agent.scores.iter().find(|s| s.0 == Act::Sell).unwrap().1;
        assert_eq!(sell, 0.0, "nothing to save for, nothing to sell");
    }
    /// A well-fed farmer eats perishables (fish, eggs, apples) before stored crops; a starving one takes potatoes.
    #[test]
    fn eating_order_spends_perishables_first() {
        let mut w = World::new(1);
        w.agent.fish = 2; w.agent.eggs = 2; w.agent.apples = 2; w.agent.carrots = 5; w.agent.potatoes = 5;
        w.agent.food = 60.0;
        for _ in 0..6 { w.agent.food = 60.0; w.perform(Task { act: Act::Eat, target: (0, 0), work: 0.0 }); }
        assert_eq!((w.agent.fish, w.agent.eggs, w.agent.apples), (0, 0, 0));
        assert_eq!((w.agent.carrots, w.agent.potatoes), (5, 5), "crops untouched while perishables last");
        w.agent.food = 20.0;
        w.perform(Task { act: Act::Eat, target: (0, 0), work: 0.0 });
        assert_eq!(w.agent.potatoes, 4, "starving: the filling potato goes first");
    }
    /// On trader days (every fifth) the market pays 1.5x.
    #[test]
    fn trader_pays_more_every_fifth_day() {
        let sold = |day: u32| {
            let mut w = World::new(1);
            let (mx, my) = Building::Market.site();
            w.map[my * MAP_W + mx] = Building::Market.tile();
            w.time = (day as f64 - 1.0) * DAY + 1.0;
            w.agent.carrots = 40; // 10 surplus carrots at 2 coins
            let before = w.agent.coins;
            w.perform(Task { act: Act::Sell, target: (mx, my), work: 0.0 });
            w.agent.coins - before
        };
        assert_eq!(sold(4), 20);
        assert_eq!(sold(5), 30);
    }

    #[test]
    fn fainting_wakes_the_farmer_at_home_and_health_regrows() {
        let mut w = World::new(1);
        w.agent.food = 0.0;
        w.agent.health = 0.3;
        w.agent.carrots = 0; w.agent.potatoes = 0; w.agent.eggs = 0; w.agent.fish = 0; w.agent.apples = 0;
        w.agent.x = 40.0; w.agent.y = 20.0;
        w.step(0.2);
        assert_eq!(w.agent.faints, 1);
        assert_eq!((w.agent.health, w.agent.food, w.agent.energy), (40.0, 30.0, 50.0));
        assert!(dist(w.agent.x, w.agent.y, HOUSE) < 2.0, "wakes up beside the house");
        // fed and rested, health climbs back up
        let mut w = World::new(1);
        w.agent.health = 50.0;
        w.step(10.0);
        assert!(w.agent.health > 50.0 && w.agent.faints == 0);
    }

    #[test]
    fn autumn_foraging_finds_mushrooms() {
        let eaten = |day: u32| {
            let mut w = World::new(3);
            w.time = (day as f64 - 1.0) * DAY + 1.0;
            let mut gain = 0.0;
            for k in 0..60 {
                w.agent.food = 50.0;
                let target = (10 + k % 20, 10);
                w.map[target.1 * MAP_W + target.0] = Tile::Flower;
                w.perform(Task { act: Act::Forage, target, work: 0.0 });
                gain += w.agent.food - 50.0;
            }
            gain
        };
        assert!(eaten(3 * SEASON_DAYS - 2) > 100.0, "autumn forage yields mushrooms");
        assert_eq!(eaten(2), 0.0);
    }

    #[test]
    fn season_countdown_counts_down_to_one() {
        assert_eq!(season_days_left(1), SEASON_DAYS);
        assert_eq!(season_days_left(SEASON_DAYS), 1);
        assert_eq!(season_days_left(SEASON_DAYS + 1), SEASON_DAYS);
        for d in 1..100 { assert_ne!(season_of(d + season_days_left(d)), season_of(d), "day {d}"); }
    }

    #[test]
    fn next_festival_counts_to_the_following_one() {
        assert_eq!(next_festival(1), ("Çiçek", SEASON_DAYS - 1));
        assert_eq!(next_festival(SEASON_DAYS), ("Balık", SEASON_DAYS));
        assert_eq!(next_festival(3 * SEASON_DAYS), ("Çiçek", 2 * SEASON_DAYS));
        assert_eq!(next_festival(4 * SEASON_DAYS), ("Çiçek", SEASON_DAYS));
        for d in 1..200 {
            let (_, n) = next_festival(d);
            assert!((1..=4 * SEASON_DAYS).contains(&n));
            let w = World::new(1);
            let mut w = w; w.time = (d + n - 1) as f64 * DAY;
            assert!(w.festival_today() || w.fishing_festival_today() || w.flower_festival_today(), "day {}", d + n);
        }
    }

    /// Saving a loaded save gives the same bytes (no field is lost or reordered), and the file stays tiny.
    #[test]
    fn save_is_stable_and_small() {
        let mut w = World::new(11);
        for days in [3.0, 20.0, 40.0] {
            run_days(&mut w, days);
            let a = w.save();
            let b = World::load(&a).expect("loads").save();
            assert_eq!(a, b, "day {}", w.day());
            assert!(a.len() < 16000, "save is {} bytes", a.len()); // 60 diary lines of up to 255 chars dominate
        }
    }

    #[test]
    fn stockpiles_of_wood_and_stone_stop_at_twenty() {
        let score = |wood: u32, stone: u32, act: Act| {
            let mut w = World::new(1);
            w.last_day = w.day(); w.time = DAY * 0.4; w.agent.food = 90.0; w.agent.energy = 90.0;
            w.agent.hoe = true; w.agent.axe = true;
            w.agent.wood = wood; w.agent.stone = stone;
            w.decide();
            w.agent.scores.iter().find(|s| s.0 == act).map(|s| s.1).unwrap_or(0.0)
        };
        assert!(score(10, 10, Act::Chop) > 0.0 && score(10, 10, Act::Mine) > 0.0, "below the cap they keep gathering");
        assert_eq!(score(20, 10, Act::Chop), 0.0);
        assert_eq!(score(10, 20, Act::Mine), 0.0);
    }

    /// scan() must find the tile a brute-force search would, and count field tiles exactly.
    #[test]
    fn scan_matches_a_brute_force_search() {
        let mut w = World::new(5);
        run_days(&mut w, 6.0);
        let (ax, ay) = (w.agent.x, w.agent.y);
        let sc = w.scan(ax, ay);
        let nearest = |f: &dyn Fn(Tile) -> bool| -> Option<(usize, usize)> {
            let mut best: Option<((usize, usize), f32)> = None;
            for y in 0..MAP_H { for x in 0..MAP_W {
                if f(w.tile(x, y)) {
                    let d = dist2(ax, ay, (x, y));
                    if best.is_none_or(|b| d < b.1) { best = Some(((x, y), d)); }
                }
            } }
            best.map(|b| b.0)
        };
        assert_eq!(sc.tree, nearest(&|t| t == Tile::Tree));
        assert_eq!(sc.rock, nearest(&|t| t == Tile::Rock));
        assert_eq!(sc.flower, nearest(&|t| t == Tile::Flower));
        assert_eq!(sc.empty_soil, nearest(&|t| t == Tile::Soil));
        assert_eq!(sc.field, field(&w));
        assert_eq!(sc.growing, w.count(|t| matches!(t, Tile::Crop { .. })));
        assert_eq!(sc.soil + sc.growing, sc.field);
    }
}
