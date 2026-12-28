//! Game simulation: the world and a self-driven farmer agent.
//! Pure logic with no rendering, so it can be tested headlessly.
//!
//! The agent uses utility AI: every free moment it scores each possible action
//! from its needs and the world state, picks the best one, walks to the target
//! tile and performs it.

use std::collections::VecDeque;

mod actions; // what each action does
mod ai; // decide(): the utility scores
pub mod climate; // temperature, wind, soil water, snow and ice, crop needs
mod diary; // CSV report row and diary entry
mod save; // binary save / load
pub mod terrain; // the generated world map
pub mod story; // Wren's story: scenes as data, the scene runner, its save state
pub mod village; // who lives where in the valley, their work and their day
pub mod route; // walking routes round water, walls and buildings
pub use climate::GH_PLOTS;
pub use terrain::HOME;
#[cfg(test)]
mod tests;

/// The map grows with updates: positions are relative to the house, and older saves are moved into the middle.
pub const MAP_W: usize = 160;
pub const MAP_H: usize = 96;
pub const DAY: f64 = 120.0; // sim seconds per in-game day
pub const GROW_SECS: f32 = 8.0; // per growth stage at normal speed; ripe after 2 stages
pub const RIPE: f32 = 2.0; // growth value when a crop is ripe
pub const WITHER: f32 = 5.0; // ripe crops left this long (in stages) rot away
/// Days in a season: 28, so the story's festivals fit (Seed Swap on spring day 14, Kite Day on summer day 21,
/// the Harvest Fair on autumn day 20). A year is 112 days, about 15 hours at 1x.
pub const SEASON_DAYS: u32 = 28;
/// The yearly festivals by day of the year (1-based): (label, day).
pub const FESTIVALS: [(&str, u32); 3] = [("Flower", 14), ("Fishing", SEASON_DAYS + 21), ("Harvest", 2 * SEASON_DAYS + 20)];
pub const EGG_FOOD: f32 = 25.0;
pub const MAX_CHICKENS: u32 = 6;
pub const HOUSE: (usize, usize) = (MAP_W / 2, MAP_H / 2);
/// Top-left tile and size of the fishing pond; the farmer stands on DOCK.
pub const POND: (usize, usize, usize, usize) = (HOUSE.0 - 13, HOUSE.1 + 3, 7, 5);
pub const DOCK: (usize, usize) = (HOUSE.0 - 6, HOUSE.1 + 5);
pub const FISH_FOOD: f32 = 30.0;
pub const MAX_HOUSE: u32 = 3;
/// House levels, the steel tools, the flagpole and the weathervane.
pub const MAX_UPGRADES: u32 = MAX_HOUSE + 3 + DECOR.len() as u32;
/// Coin sinks after the weathervane: garden decor bought in this order (labels for the HUD).
pub const DECOR: [&str; 4] = ["bench", "birdhouse", "fountain", "statue"];
/// A cooked meal (fish stew, apple pie or egg pastry): keeps, fills well and sells for a good price.
pub const MEAL_FOOD: f32 = 60.0;
const MEAL_PRICE: u32 = 12;
/// Meals kept in the kitchen at most.
pub const MEAL_CAP: u32 = 6;
/// Character traits, two per farmer, picked from the world seed (bit flags in `Agent::traits`).
pub const TRAITS: [&str; 5] = ["hardworking", "sleepy", "angler", "gardener", "thrifty"];
pub const HARDWORKING: u32 = 1; pub const SLEEPY: u32 = 2; pub const ANGLER: u32 = 4; pub const GARDENER: u32 = 8; pub const THRIFTY: u32 = 16;

/// Letters the HUD's pixel font can draw: printable ASCII plus ç ğ ı ö ş ü (kept so Turkish lines in old saves still draw).
#[cfg(test)]
pub fn drawable(s: &str) -> bool {
    s.chars().all(|c| (' '..='~').contains(&c) || "çğıöşüÇĞİÖŞÜ".contains(c))
}

/// The trait names of a farmer, for the HUD ("hardworking, angler").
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
/// Sim seconds per real second at 1x: one in-game day lasts DAY / TIME_SCALE real seconds (8 minutes).
pub const TIME_SCALE: f32 = 0.25;
/// Every job takes this much longer than its base time, so the day's output stays about where it was before the
/// walk got faster (walking used to eat a large part of the day).
pub const WORK_PACE: f32 = 2.0;
/// Tiles per sim second: 3 tiles per real second at 1x, so a walk across the farmyard takes minutes, not hours.
const WALK_SPEED: f32 = 12.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tile { Grass, Flower, Soil, Crop { growth: f32, kind: CropKind }, House, Tree, Rock, Chest, Greenhouse, Coop, Fence, Well, Windmill, Lantern, Pond, Market, Beehive, Garden, Scarecrow, Sapling, Apple { ripe: bool }, Path, Barn,
    /// The rest of a building wider than one tile: blocks walking, draws nothing (the site tile draws the whole building).
    Wall }

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum CropKind { Carrot, Potato,
    /// Grown on the second field once the windmill stands; its grain is both seed and flour (never eaten raw).
    Wheat,
    /// Sown on the second field in summer, ripe by autumn; keeps all winter, sells well, wins the festival contest.
    Pumpkin }

impl CropKind {
    /// Growth speed multiplier before ripening.
    pub fn speed(self) -> f32 { match self { CropKind::Carrot => 1.0, CropKind::Potato => 0.6, CropKind::Wheat => 0.7, CropKind::Pumpkin => PUMPKIN_SPEED } }
    /// Food restored when eaten.
    pub fn food(self) -> f32 { match self { CropKind::Carrot => 40.0, CropKind::Potato => 65.0, CropKind::Wheat => 0.0, CropKind::Pumpkin => PUMPKIN_FOOD } }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Act { Eat, Sleep, Harvest, Plant, Till, Forage, Shelter, Chop, Mine, Craft, Build, Wander, Fish, Sell, Upgrade, Garden, Orchard, Cook, Mill, Whittle }

pub const NACTS: usize = 20;
pub const ALL_ACTS: [Act; NACTS] = [Act::Eat, Act::Sleep, Act::Harvest, Act::Plant, Act::Till, Act::Forage,
    Act::Shelter, Act::Chop, Act::Mine, Act::Craft, Act::Build, Act::Wander, Act::Fish, Act::Sell, Act::Upgrade, Act::Garden, Act::Orchard, Act::Cook, Act::Mill, Act::Whittle];

/// Buildings the farmer works towards, in order.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Building { Chest, Greenhouse, Coop, Fence, Lantern, Market, Well, Scarecrow, Windmill, Beehive, Barn }

pub const ALL_BUILDINGS: [Building; 11] = [Building::Chest, Building::Greenhouse, Building::Coop, Building::Fence, Building::Lantern, Building::Market, Building::Well, Building::Scarecrow, Building::Windmill, Building::Beehive, Building::Barn];
/// Work takes this much longer in the dark without a lantern.
pub const DARK_PENALTY: f32 = 1.25;
/// Meals cooked with the windmill's flour restore this much more food.
pub const WINDMILL_BOOST: f32 = 1.3;
/// Coins per jar of honey at the market.
pub const HONEY_PRICE: u32 = 5;
/// Rare golden catch: from this fishing level, 1 cast in 20 pays a purse of coins.
const GOLDEN_FISH_LEVEL: u32 = 3;
const GOLDEN_FISH_COINS: u32 = 12;
/// Awake energy drains this much faster in rain or snow.
/// Energy a meal gives back per point of food it fills (a full meal of 60 food: +30 energy).
pub const EAT_ENERGY: f32 = 0.5;
/// Energy a quiet spell of fishing on the pier gives back.
pub const FISH_ENERGY: f32 = 4.0;
/// Below this energy a farmer lies down even in daylight (a safety net: meals and fishing should keep them up).
pub const NAP_ENERGY: f32 = 15.0;
/// Days of steady work that drain a full bar of energy (0.9 while the farmer still napped by day).
pub const AWAKE_DAYS: f32 = 1.05;
/// A daytime nap ends at this energy.
pub const NAP_WAKE: f32 = 50.0;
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
/// The second field: six tiles across and three deep south-west of the house, below the dock path. Wheat grows
/// there (later more), apart from the food field, so the larder's demand-driven planting is untouched.
pub const FIELD2: (usize, usize, usize, usize) = (HOUSE.0 - 5, HOUSE.1 + 7, 6, 3);
/// Grain in store plus plots of wheat growing: below it the second field is sown (it fills up when grain allows).
const WHEAT_GOAL: u32 = 30;
/// With this much grain in store the mill becomes more urgent than other spare-time work.
const WHEAT_PILE: u32 = 16;
/// Flour kept for the kitchen; the rest sells at the market.
const FLOUR_KEEP: u32 = 2;
const FLOUR_PRICE: u32 = 4;
/// Flour kept in the mill at most; the kitchen bakes it into bread.
pub const FLOUR_CAP: u32 = 8;
/// Grain the village gives when the windmill stands and the farmer has none to sow.
const WHEAT_GIFT: u32 = 3;
/// Pumpkins grow slowly: sown early in summer they ripen in one to two weeks, so the first are picked in midsummer.
const PUMPKIN_SPEED: f32 = 0.013;
pub const PUMPKIN_FOOD: f32 = 80.0;
/// Pumpkins growing on the second field at most (the rest stays wheat), and kept in store before selling.
const PUMPKIN_PLOTS: usize = 6;
const PUMPKIN_KEEP: u32 = 4;
const PUMPKIN_PRICE: u32 = 8;
/// Evening handwork: after the working day the farmer carves a log into spoons and bowls by the stove.
pub const EVENING: std::ops::Range<f64> = 0.70..0.9;
/// Carvings kept at home at most; each sells for this much.
pub const CRAFT_CAP: u32 = 6;
pub const CRAFT_PRICE: u32 = 6;

/// The i-th tile of the second field, row by row.
pub fn field2_site(i: usize) -> (usize, usize) { (FIELD2.0 + i % FIELD2.2, FIELD2.1 + i / FIELD2.2) }
/// True on the second field.
pub fn in_field2(x: usize, y: usize) -> bool { (FIELD2.0..FIELD2.0 + FIELD2.2).contains(&x) && (FIELD2.1..FIELD2.1 + FIELD2.3).contains(&y) }

/// The i-th planned path tile: down from the house door, then along the dock row west to the pond and east to the field.
pub fn path_site(i: u32) -> (usize, usize) {
    let i = i as usize;
    if i < 4 { (HOUSE.0, HOUSE.1 + 1 + i) } else if i < 10 { (HOUSE.0 - (i - 4), DOCK.1) } else { (HOUSE.0 + 1 + (i - 10), DOCK.1) }
}


/// Where the i-th decor piece stands: beside the house, level with its back wall (beds start further north).
pub fn decor_site(i: usize) -> (usize, usize) {
    [(HOUSE.0 - 3, HOUSE.1 - 1), (HOUSE.0 + 3, HOUSE.1 - 1), (HOUSE.0 + 5, HOUSE.1 - 1), (HOUSE.0 + 4, HOUSE.1 - 1)][i]
}

/// How many tiles wide the house is, and every cottage; the door is in the middle.
pub const HOUSE_WIDE: usize = 5;
/// The house's leftmost column.
pub const HOUSE_LEFT: usize = HOUSE.0 - HOUSE_WIDE / 2;

/// The house covers `HOUSE_WIDE` tiles across and two deep; the house tile itself is the middle of the bottom row (the door).
pub fn house_tiles() -> impl Iterator<Item = (usize, usize)> {
    (0..2).flat_map(|j| (0..HOUSE_WIDE).map(move |i| (HOUSE_LEFT + i, HOUSE.1 - j))).filter(|p| *p != HOUSE)
}

/// Most wild rocks, trees and flowers the home area holds (fresh land has about 30, 55-90 and 110). Rocks and
/// flowers keep appearing until their cap, trees in spring; never more, so the farm does not fill up over the years.
pub const WILD_CAP: [usize; 3] = [40, 95, 140];

/// Which `WILD_CAP` slot a tile counts against: rocks, trees, flowers.
fn wild_kind(t: Tile) -> Option<usize> {
    match t { Tile::Rock => Some(0), Tile::Tree => Some(1), Tile::Flower => Some(2), _ => None }
}

/// Tiles kept free for the farmyard (the house, every building's footprint, the decor spots, the tile before the bench): no field, no new trees.
pub fn reserved(x: usize, y: usize) -> bool {
    if in_field2(x, y) { return true; }
    if x + 9 < HOUSE.0 || x > HOUSE.0 + 13 || y + 4 < HOUSE.1 || y > HOUSE.1 + 4 { return false; }
    (x, y) == HOUSE || house_tiles().any(|p| p == (x, y)) || ALL_BUILDINGS.iter().any(|b| b.tiles().any(|p| p == (x, y)))
        || (0..DECOR.len()).any(|i| decor_site(i) == (x, y)) || (x, y) == (decor_site(0).0, decor_site(0).1 + 1)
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
    /// The farmyard: each building's bottom-left tile; it covers `footprint()` tiles to the right and upwards.
    /// West of the house the animal yard (barn, coop and its pen) and the greenhouse, the well between them;
    /// the chest, lantern and market by the house and its path; the scarecrow, hive and windmill by field and orchard.
    pub fn site(self) -> (usize, usize) {
        let (dx, dy): (i32, i32) = match self {
            Building::Chest => (3, 0), Building::Greenhouse => (-8, 1), Building::Coop => (-5, -2), Building::Fence => (-3, -2),
            Building::Lantern => (-1, 1), Building::Well => (-4, 0), Building::Windmill => (11, 1), Building::Market => (1, 3),
            Building::Beehive => (10, -3), Building::Scarecrow => (3, 1), Building::Barn => (-9, -2),
        };
        ((HOUSE.0 as i32 + dx) as usize, (HOUSE.1 as i32 + dy) as usize)
    }
    /// Width and height in tiles.
    pub fn footprint(self) -> (usize, usize) {
        match self { Building::Barn => (4, 2), Building::Greenhouse | Building::Windmill => (3, 2), Building::Coop => (2, 2), Building::Market => (2, 1), _ => (1, 1) }
    }
    /// Every tile the building covers (its site first).
    pub fn tiles(self) -> impl Iterator<Item = (usize, usize)> {
        let ((x, y), (w, h)) = (self.site(), self.footprint());
        std::iter::once((x, y)).chain((0..h).flat_map(move |j| (0..w).map(move |i| (x + i, y - j))).skip(1))
    }
    /// Where it stood before the farmyard was laid out (saves from before then are moved).
    pub fn old_site(self) -> (usize, usize) {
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
        match self { Building::Chest => "chest", Building::Greenhouse => "greenhouse", Building::Coop => "coop", Building::Fence => "fence", Building::Lantern => "lantern", Building::Well => "well", Building::Windmill => "windmill", Building::Market => "market", Building::Beehive => "beehive", Building::Scarecrow => "scarecrow", Building::Barn => "barn" }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Season { Spring, Summer, Autumn, Winter }

impl Season {
    pub fn label(self) -> &'static str {
        match self { Season::Spring => "Spring", Season::Summer => "Summer", Season::Autumn => "Autumn", Season::Winter => "Winter" }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Weather { Sunny, Rain, Storm, Snow }

impl Weather {
    pub fn label(self) -> &'static str {
        match self { Weather::Sunny => "Sunny", Weather::Rain => "Rainy", Weather::Storm => "Stormy", Weather::Snow => "Snowy" }
    }
}

impl Act {
    pub fn label(self) -> &'static str {
        match self {
            Act::Eat => "Eating",
            Act::Sleep => "Sleeping",
            Act::Harvest => "Harvesting",
            Act::Plant => "Planting",
            Act::Till => "Tilling",
            Act::Forage => "Foraging seeds",
            Act::Shelter => "Sheltering",
            Act::Chop => "Chopping trees",
            Act::Mine => "Breaking rocks",
            Act::Craft => "Making tools",
            Act::Build => "Building",
            Act::Wander => "Wandering",
            Act::Fish => "Fishing",
            Act::Sell => "Selling",
            Act::Upgrade => "Upgrading",
            Act::Garden => "Gardening",
            Act::Orchard => "Orchard work",
            Act::Cook => "Cooking",
            Act::Mill => "Milling flour",
            Act::Whittle => "Whittling",
        }
    }
    /// Seconds of work once the agent reaches the target.
    fn work_time(self) -> f32 {
        WORK_PACE * match self {
            Act::Eat => 1.5, Act::Harvest => 1.0, Act::Plant => 1.0,
            Act::Till => 2.0, Act::Forage => 1.5, Act::Wander => 0.5,
            Act::Fish => 4.0, Act::Sell => 2.0, Act::Upgrade => 8.0, Act::Chop => 3.0, Act::Mine => 4.0, Act::Craft => 3.0, Act::Build => 6.0, Act::Garden => 3.0, Act::Orchard => 2.0, Act::Cook => 3.0, Act::Mill => 3.0, Act::Whittle => 4.0,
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
    /// Wheat grain (seed for the second field and grist for the mill) and flour ground from it (bakes bread).
    pub wheat: u32, pub flour: u32,
    /// Pumpkin seeds (from the village each summer, and from every pumpkin) and pumpkins in store (they keep).
    pub pumpkin_seeds: u32, pub pumpkins: u32,
    /// Carved wooden spoons and bowls from evening handwork, waiting to be sold.
    pub crafts: u32,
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

/// Days left in the current season, counting today (28 on its first day, 1 on its last).
pub fn season_days_left(day: u32) -> u32 { SEASON_DAYS - (day.max(1) - 1) % SEASON_DAYS }

/// The next yearly festival strictly after `day`: (ASCII label, days until it).
pub fn next_festival(day: u32) -> (&'static str, u32) {
    let year = 4 * SEASON_DAYS;
    let pos = (day - 1) % year + 1; // 1..=year
    let list = FESTIVALS;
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
    /// The second field: nearest bare soil, and wheat growing there.
    soil2: Option<(usize, usize)>, wheat_growing: usize, pumpkin_growing: usize,
}

impl Agent {
    /// Everything edible in the pantry.
    pub fn stock(&self) -> u32 { self.carrots + self.potatoes + self.eggs + self.fish + self.apples + self.meals + self.pumpkins }
    /// Coin goals reached so far: house levels, then steel tools, the flag, the weathervane.
    pub fn upgrades(&self) -> u32 { self.house_lvl + self.steel as u32 + self.flag as u32 + self.vane as u32 + self.decor }
    /// How many of a crop are stored.
    pub fn crop(&self, kind: CropKind) -> u32 { match kind { CropKind::Carrot => self.carrots, CropKind::Potato => self.potatoes, CropKind::Wheat => self.wheat, CropKind::Pumpkin => self.pumpkins } }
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
    /// The world seed: the land's shape (saved, so a loaded farm keeps its looks).
    pub seed: u32,
    /// Map layout version: 0 before the planned farmyard (moved on load), 1 the farmyard of `Building::site`,
    /// 2 with the village at the end of the road (laid onto older maps on load), 3 with Windmere's story places
    /// (Tobias's farm, the Whistler, Stillwater; laid onto story farms on load, never onto Classic ones), 4 with
    /// Mira's old well (Part 8), 5 with a home for every villager (`terrain::new_homes`).
    pub layout: u32,
    /// Bounding box (x0, y0, x1, y1) of every field tile ever tilled; crops only grow inside it.
    field_box: (usize, usize, usize, usize),
    /// Wind now, 0 calm .. 1 storm (eases towards `wind_target`, see climate.rs).
    pub wind: f32,
    /// Water in the field's soil, 0 dust-dry .. 1 soaked.
    pub soil_water: f32,
    /// Snow lying on the ground and ice on the pond, 0..1.
    pub snow: f32, pub ice: f32,
    /// The greenhouse beds: Soil (empty) or Crop.
    pub greenhouse: [Tile; GH_PLOTS],
    /// Tender crops killed by frost so far.
    pub frost_losses: u32,
    frost_day: u32,
    /// Wren's story (off for saves from before it).
    pub story: story::Story,
    /// Wren's walk to the current target: waypoints left (tile centres) and the target they lead to. Not saved:
    /// planned again after a load.
    pub walk: Vec<(f32, f32)>, pub walk_to: Option<(usize, usize)>,
    /// Walks whose target could not be reached by land (for tests).
    pub walk_fails: u32,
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
        let map = terrain::generate(seed);
        let agent = Agent {
            x: HOUSE.0 as f32 + 0.5, y: HOUSE.1 as f32 + 1.5,
            food: 70.0, energy: 90.0, health: 100.0,
            seeds: 3, carrots: 1, harvested: 0, faints: 0, potato_seeds: 0, potatoes: 0, eggs: 0, fish: 0, honey: 0, golden: 0, beds: 0, paved: 0, apples: 0, trees: 0, coins: 0, house_lvl: 0, steel: false, flag: false, vane: false, decor: 0, meals: 0, orders_done: 0, donations: 0, wood: 0, stone: 0, wheat: 0, flour: 0, pumpkin_seeds: 0, pumpkins: 0, crafts: 0, hoe: false, axe: false, farm_xp: 0.0, wood_xp: 0.0, fish_xp: 0.0, memory: Memory::default(), traits: traits_from_seed(seed),
            task: None, moving: false, flip: false, scores: Vec::new(),
        };
        let mut w = World { map, time: DAY * 0.25, agent, log: VecDeque::new(), weather: Weather::Sunny, withered: 0, chickens: 0, diary: Vec::new(), day_start: (0, 0, 0, 0), act_time: [0.0; NACTS], min_food: 100.0, report: None, new_events: Vec::new(), field_tiles: 0, storm_losses: 0, crow_losses: 0, order: None, today: Vec::new(), year_summary: None, year_start: (0, 0, 0), rng: seed | 1, last_day: 0, seed, field_box: (usize::MAX, usize::MAX, 0, 0), layout: 5, wind: 0.3, soil_water: 0.6, snow: 0.0, ice: 0.0, greenhouse: [Tile::Soil; GH_PLOTS], frost_losses: 0, frost_day: 0, story: story::Story { on: true, ..Default::default() }, walk: Vec::new(), walk_to: None, walk_fails: 0 };
        w.say("Started a new life with 3 seeds and 1 carrot.");
        w
    }

    pub fn day(&self) -> u32 { (self.time / DAY) as u32 + 1 }
    /// Year of play, starting at 1 (four seasons of SEASON_DAYS each).
    pub fn year(&self) -> u32 { (self.day() - 1) / (SEASON_DAYS * 4) + 1 }
    /// 0..1 through the day; 0.25 = morning, 0.75 = dusk.
    pub fn phase(&self) -> f64 { (self.time / DAY).fract() }
    pub fn is_night(&self) -> bool { let p = self.phase(); !(0.2..=0.8).contains(&p) }
    /// Working hours: morning to early evening, when the farmer stays up (naps only when exhausted).
    pub fn daytime(&self) -> bool { (0.25..0.72).contains(&self.phase()) }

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
    /// Day of the year, 1..=112.
    pub fn day_of_year(&self) -> u32 { (self.day() - 1) % (4 * SEASON_DAYS) + 1 }
    /// The flower festival falls mid-spring (day 14) and rewards a laid-out garden.
    pub fn flower_festival_today(&self) -> bool { self.day_of_year() == FESTIVALS[0].1 }
    /// A travelling trader visits the market every fifth day and pays 1.5x.
    pub fn trader_today(&self) -> bool { self.day().is_multiple_of(5) }
    /// The fishing contest falls on summer day 21 and pays for the catch in the basket.
    pub fn fishing_festival_today(&self) -> bool { self.day_of_year() == FESTIVALS[1].1 }
    /// The harvest festival falls on autumn day 20.
    pub fn festival_today(&self) -> bool { self.day_of_year() == FESTIVALS[2].1 }
    /// A cold day: the stove is lit (and burns a log); below 8 deg C mean.
    pub fn cold_day(&self) -> bool { self.day_temp() < 8.0 }
    pub fn raining_now(&self) -> bool { self.weather == Weather::Rain || self.storm_now() }

    /// Tomorrow's weather leans on today's (wet and dry spells last a few days). Precipitation falls as snow when
    /// the day is cold, as rain otherwise; storms come with the warm, unsettled half of the year.
    fn roll_weather(&mut self) -> Weather {
        let r = self.rand() % 100;
        let cold = self.dry_temp() < 1.5;
        let wet = matches!(self.weather, Weather::Rain | Weather::Snow | Weather::Storm);
        let (rain, storm) = match (self.season(), wet) {
            (Season::Winter, false) => (40, 0), (Season::Winter, true) => (60, 0),
            (_, false) => (24, 6), (_, true) => (48, 12),
        };
        if r < storm && !cold { Weather::Storm }
        else if r < storm + rain { if cold { Weather::Snow } else { Weather::Rain } }
        else { Weather::Sunny }
    }

    pub fn tile(&self, x: usize, y: usize) -> Tile { self.map[y * MAP_W + x] }

    /// Walks Wren on along the route to the task's target (planned when the target changes; a job aimed at water
    /// or a wall moves to the bank). True while still walking.
    fn walk_step(&mut self, task: &mut Task, dt: f32) -> bool {
        let built_over = matches!(self.tile(task.target.0, task.target.1), Tile::Pond | Tile::Wall);
        if self.walk_to != Some(task.target) || built_over || self.walk.first().is_some_and(|p| !self.walkable(p.0, p.1) && self.walk.len() > 1) {
            task.target = self.stand_near(task.target);
            let (w, reached) = self.plan_walk(task.target);
            if !reached { self.walk_fails += 1; }
            self.walk = w;
            self.walk_to = Some(task.target);
        }
        let target = (task.target.0 as f32 + 0.5, task.target.1 as f32 + 0.5);
        let a = &mut self.agent;
        let on_path = a.x >= 0.0 && a.y >= 0.0 && self.map[(a.y as usize).min(MAP_H - 1) * MAP_W + (a.x as usize).min(MAP_W - 1)] == Tile::Path;
        let mut left = WALK_SPEED * if on_path { PATH_SPEED } else { 1.0 } * dt;
        a.moving = false;
        loop {
            // the next waypoint; once the route is walked (or could not reach), the target itself
            let (nx, ny) = self.walk.first().copied().unwrap_or(target);
            let (dx, dy) = (nx - a.x, ny - a.y);
            let d = (dx * dx + dy * dy).sqrt();
            if d <= 0.05 {
                if self.walk.is_empty() { return a.moving; }
                self.walk.remove(0);
                continue;
            }
            a.moving = true;
            if dx.abs() > 0.01 { a.flip = dx < 0.0; }
            let step = left.min(d);
            a.x += dx / d * step;
            a.y += dy / d * step;
            left -= step;
            if left <= 1e-4 { return true; }
        }
    }
    /// Tiles of the field (tilled soil and crops), kept in step with every change to the map.
    pub fn field_size(&self) -> usize { self.field_tiles }
    fn set(&mut self, (x, y): (usize, usize), t: Tile) {
        let is_field = |t: Tile| matches!(t, Tile::Soil | Tile::Crop { .. });
        let old = std::mem::replace(&mut self.map[y * MAP_W + x], t);
        if !in_field2(x, y) { self.field_tiles = (self.field_tiles + is_field(t) as usize) - is_field(old) as usize; }
        if is_field(t) { self.grow_field_box((x, y)); }
    }

    pub fn is_ripe(&self, t: Tile) -> bool {
        matches!(t, Tile::Crop { growth, .. } if growth >= RIPE)
    }

    fn rand(&mut self) -> u32 {
        self.rng ^= self.rng << 13; self.rng ^= self.rng >> 17; self.rng ^= self.rng << 5; self.rng
    }

    fn say(&mut self, msg: &str) {
        let line = format!("Day {}: {}", self.day(), msg);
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
        let mut best = [f32::INFINITY; 7];
        let house = (HOUSE.0 as f32 + 0.5, HOUSE.1 as f32 + 0.5);
        for y in 0..MAP_H {
            for x in 0..MAP_W {
                let t = self.tile(x, y);
                let slot = match t {
                    Tile::Crop { kind, .. } if in_field2(x, y) => { sc.wheat_growing += (kind == CropKind::Wheat) as usize; sc.pumpkin_growing += (kind == CropKind::Pumpkin) as usize; if self.is_ripe(t) { Some(0) } else { None } }
                    Tile::Soil if in_field2(x, y) => Some(6),
                    Tile::Crop { .. } => { sc.field += 1; sc.growing += 1; if self.is_ripe(t) { Some(0) } else { None } }
                    Tile::Soil => { sc.field += 1; sc.soil += 1; Some(1) }
                    Tile::Flower => Some(2),
                    Tile::Tree => Some(3),
                    Tile::Rock => Some(4),
                    Tile::Grass if dist2(house.0, house.1, (x, y)) > 4.0 && !reserved(x, y) => Some(5),
                    _ => None,
                };
                if let Some(i) = slot {
                    let d = if i == 5 { dist2(FIELD_ANCHOR.0, FIELD_ANCHOR.1, (x, y)) } else { dist2(ax, ay, (x, y)) };
                    if d < best[i] {
                        best[i] = d;
                        let p = Some((x, y));
                        match i { 0 => sc.ripe = p, 1 => sc.empty_soil = p, 2 => sc.flower = p, 3 => sc.tree = p, 4 => sc.rock = p, 5 => sc.grass = p, _ => sc.soil2 = p }
                    }
                }
            }
        }
        sc
    }

    pub const HOE_COST: (u32, u32) = (3, 2); // (wood, stone)
    pub const AXE_COST: (u32, u32) = (2, 3);

    /// Put up a building: its site gets the building, the rest of its footprint becomes wall.
    pub(crate) fn place(&mut self, b: Building) {
        for (i, p) in b.tiles().enumerate() { self.set(p, if i == 0 { b.tile() } else { Tile::Wall }); }
    }

    /// Move a farm from before the planned farmyard: buildings from their old spots to their sites.
    fn lay_out_farmyard(&mut self) {
        let standing: Vec<Building> = ALL_BUILDINGS.into_iter().filter(|b| self.tile(b.old_site().0, b.old_site().1) == b.tile()).collect();
        for b in &standing { self.set(b.old_site(), Tile::Grass); }
        for p in house_tiles() { self.set(p, Tile::Wall); }
        for b in standing { self.place(b); }
        self.layout = self.layout.max(1);
    }

    /// Fit a farm from when the buildings were narrower to today's footprints: what stood where the wider house now is
    /// (the chest) and the barn move to their sites, and every wall is drawn again.
    pub(crate) fn widen_buildings(&mut self) {
        for (b, dx, dy) in [(Building::Chest, 2, 0), (Building::Barn, -8, -2)] {
            let old = ((HOUSE.0 as i32 + dx) as usize, (HOUSE.1 as i32 + dy) as usize);
            if self.tile(old.0, old.1) == b.tile() { self.set(old, Tile::Grass); self.set(b.site(), b.tile()); }
        }
        // nothing wild or sown stays under the garden decor or in front of the bench
        let (bx, by) = decor_site(0);
        for p in (0..DECOR.len()).map(decor_site).chain([(bx, by + 1)]) {
            if matches!(self.tile(p.0, p.1), Tile::Tree | Tile::Rock | Tile::Sapling | Tile::Soil | Tile::Crop { .. }) { self.set(p, Tile::Grass); }
        }
        for p in house_tiles() { self.set(p, Tile::Wall); }
        for b in ALL_BUILDINGS { if self.has(b) { self.place(b); } }
        // whoever was saved on ground the walls now cover steps out to the front of the house
        let (x, y) = (self.agent.x as usize, self.agent.y as usize);
        if self.tile(x, y) == Tile::Wall { self.agent.x = HOUSE.0 as f32 + 0.5; self.agent.y = HOUSE.1 as f32 + 1.5; }
    }

    pub fn has(&self, b: Building) -> bool { self.tile(b.site().0, b.site().1) == b.tile() }

    /// Goal planning: the next building to work towards (tools come first).
    pub fn next_building(&self) -> Option<Building> {
        let crows = self.agent.memory.crow_lessons > 0;
        // on a story farm the greenhouse is Mira's ruin, mended in the story (scene 12), never bought
        let bought = |b: &Building| !(self.story.on && *b == Building::Greenhouse);
        ALL_BUILDINGS.into_iter().filter(bought).find(|b| !self.has(*b)).filter(|b| self.day() >= b.unlock_day() || (crows && *b == Building::Scarecrow))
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
            && ((a.fish >= 1 && a.potatoes >= 1) || (a.apples >= 1 && a.honey >= 1) || (a.eggs >= 1 && a.carrots >= 1) || a.flour >= 1)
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

    /// Next tile of the second field to dig: once the windmill stands, outside winter (trees, rocks or water are skipped).
    fn next_field2(&self) -> Option<(usize, usize)> {
        if !self.has(Building::Windmill) || self.season() == Season::Winter { return None; }
        (0..FIELD2.2 * FIELD2.3).map(field2_site).find(|&(x, y)| matches!(self.tile(x, y), Tile::Grass | Tile::Flower))
    }

    /// Wheat on the second field, ripe or not.
    fn wheat_in_field(&self) -> usize { self.in_field2_count(CropKind::Wheat) }
    fn pumpkins_in_field(&self) -> usize { self.in_field2_count(CropKind::Pumpkin) }
    fn in_field2_count(&self, k: CropKind) -> usize {
        (0..FIELD2.2 * FIELD2.3).map(field2_site).filter(|&(x, y)| matches!(self.tile(x, y), Tile::Crop { kind, .. } if kind == k)).count()
    }

    /// An evening at home with a spare log (beyond what the next goal needs) and room on the shelf (needs the first extension).
    fn can_whittle(&self) -> bool {
        let a = &self.agent;
        EVENING.contains(&self.phase()) && a.house_lvl >= 1 && a.crafts < CRAFT_CAP && a.wood > self.material_need_wood()
    }

    /// Wood the next building or coin goal needs (kept back from evening carving).
    fn material_need_wood(&self) -> u32 {
        let mut need = self.next_building().map_or(0, |b| b.cost().0) + self.upgrade_goal().map_or(0, |c| c.1);
        if self.season() == Season::Winter { need += 3; } // and the stove's
        need
    }

    /// The mill has grain to grind (one grain is kept back for sowing) and room for the flour.
    fn can_mill(&self) -> bool {
        let a = &self.agent;
        self.has(Building::Windmill) && a.wheat >= 3 && a.flour < FLOUR_CAP && self.sail_speed() > 0.0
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

    /// A random map tile, for things that appear or happen anywhere.
    /// A random tile of the home area (new flowers, trees and rocks appear near the farm, not across the world).
    fn random_tile(&mut self) -> (usize, usize) { (HOME.0 + (self.rand() as usize) % HOME.2, HOME.1 + (self.rand() as usize) % HOME.3) }

    /// A random grass tile more than `min` tiles from the house with open land all round it (no field, path,
    /// building or other rock or tree next to it), if one of a few rolls hits one.
    fn random_wild_grass(&mut self, min: f32) -> Option<(usize, usize)> {
        (0..3).find_map(|_| {
            let (x, y) = self.random_tile();
            (self.tile(x, y) == Tile::Grass && dist(HOUSE.0 as f32, HOUSE.1 as f32, (x, y)) > min && !reserved(x, y)
                && self.open_around(x, y)).then_some((x, y))
        })
    }

    /// True when every neighbour of (x, y) is plain grass or a flower: room for a new rock or tree.
    fn open_around(&self, x: usize, y: usize) -> bool {
        (0..9).filter(|&i| i != 4).all(|i| {
            let (nx, ny) = ((x + i % 3).wrapping_sub(1), (y + i / 3).wrapping_sub(1));
            nx < MAP_W && ny < MAP_H && matches!(self.tile(nx, ny), Tile::Grass | Tile::Flower)
        })
    }

    /// Wild rocks, trees and flowers in the home area, in `WILD_CAP` order.
    pub fn wild_counts(&self) -> [usize; 3] {
        let mut n = [0; 3];
        for y in HOME.1..HOME.1 + HOME.3 {
            for x in HOME.0..HOME.0 + HOME.2 {
                if let Some(k) = wild_kind(self.tile(x, y)) { n[k] += 1; }
            }
        }
        n
    }

    /// Dawn: wild things above their cap (an old save that piled them up) fade back, part of the excess a day,
    /// crowded ones (next to the field, a path, a building or each other) sooner. Returns the counts after.
    fn fade_wild(&mut self) -> [usize; 3] {
        let mut n = self.wild_counts();
        // random looks over the home area, four per thing too many: crowded ones go on sight, open ones one look in three
        for _ in 0..n.iter().zip(WILD_CAP).map(|(n, c)| n.saturating_sub(c) * 4).sum::<usize>().min(800) {
            let (x, y) = self.random_tile();
            let Some(k) = wild_kind(self.tile(x, y)) else { continue };
            if n[k] > WILD_CAP[k] && (!self.open_around(x, y) || self.rand().is_multiple_of(3)) {
                self.map[y * MAP_W + x] = Tile::Grass;
                n[k] -= 1;
            }
        }
        n
    }

    /// Map indices of the field's bounding box, row by row (crops only ever grow inside it).
    fn field_indices(&self) -> impl Iterator<Item = usize> {
        let (x0, y0, x1, y1) = self.field_box;
        (y0..=y1).filter(move |_| x0 <= x1).flat_map(move |y| (x0..=x1).map(move |x| y * MAP_W + x))
    }

    fn crop_count(&self) -> usize { self.field_indices().filter(|&i| matches!(self.map[i], Tile::Crop { .. })).count() }

    /// Turn the `n`-th crop (in map order) back into bare soil, without allocating a list of crops.
    fn flatten_crop(&mut self, n: usize) {
        if let Some(idx) = self.field_indices().filter(|&i| matches!(self.map[i], Tile::Crop { .. })).nth(n) {
            self.set((idx % MAP_W, idx / MAP_W), Tile::Soil);
        }
    }

    /// Recompute the field's bounding box from the map (after loading).
    fn refit_field_box(&mut self) {
        self.field_box = (usize::MAX, usize::MAX, 0, 0);
        for i in 0..self.map.len() {
            if matches!(self.map[i], Tile::Soil | Tile::Crop { .. }) { self.grow_field_box((i % MAP_W, i / MAP_W)); }
        }
    }

    fn grow_field_box(&mut self, (x, y): (usize, usize)) {
        let b = &mut self.field_box;
        *b = (b.0.min(x), b.1.min(y), b.2.max(x), b.3.max(y));
    }

    /// A storm flattens one growing crop.
    fn storm_damage(&mut self) {
        let n = self.crop_count();
        if n == 0 { return; }
        let pick = self.rand() as usize % n;
        self.flatten_crop(pick);
        self.storm_losses += 1;
        self.say("The storm flattened a crop.");
    }

    /// From day 10 a crow may peck a crop each night, until the scarecrow stands.
    fn raid_crows(&mut self) {
        // Biscuit on guard (Field guard, story) keeps them off like a scarecrow
        if self.day() < CROW_DAY || self.season() == Season::Winter || self.has(Building::Scarecrow)
            || (self.story.on && self.story.flag(story::FLAG_GUARD)) { return; }
        let n = self.crop_count();
        if n == 0 || self.rand().is_multiple_of(2) { return; }
        let pick = self.rand() as usize % n;
        self.flatten_crop(pick);
        self.crow_losses += 1;
        self.agent.memory.crow_lessons += 1;
        self.say("A crow ate a crop.");
    }

    /// Daily: saplings become trees, trees bear fruit in autumn and drop it when winter comes.
    fn grow_orchard(&mut self) {
        let season = self.season();
        for i in 0..MAX_TREES {
            let site = orchard_site(i);
            let next = match self.tile(site.0, site.1) {
                Tile::Sapling if season != Season::Winter && self.rand().is_multiple_of(3) => Tile::Apple { ripe: false },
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
            let text = format!("Year {} is over: {} harvested, {} orders, {} new goals, {} coins saved.",
                self.year() - 1, a.harvested - h, a.orders_done - o, (a.upgrades() + a.donations).saturating_sub(g), a.coins);
            self.diary.push(text.clone());
            self.year_summary = Some(text);
        }
        if (self.day() - 1).is_multiple_of(4 * SEASON_DAYS) {
            let a = &self.agent;
            self.year_start = (a.harvested, a.orders_done, a.upgrades() + a.donations);
        }
        if !first && (self.day() - 1).is_multiple_of(SEASON_DAYS) {
            let msg = format!("{} has begun.", self.season().label());
            self.say(&msg);
        }
        // Harvest festival on autumn day 20: a full larder wins a purse of coins.
        if self.festival_today() && self.agent.harvested > 0 {
            let prize = 5 + self.agent.stock() / 10;
            self.agent.coins += prize;
            self.say(&format!("Won a {prize}-coin prize at the harvest festival."));
            // and the biggest pumpkin contest: the more pumpkins to choose from, the better the prize
            if self.agent.pumpkins > 0 {
                let prize = 4 + 2 * self.agent.pumpkins.min(6);
                self.agent.coins += prize;
                self.say(&format!("Won {prize} coins in the pumpkin contest."));
            }
        }
        // Flower festival on spring day 14: every flower bed laid out earns a little.
        if self.flower_festival_today() && self.agent.beds > 0 {
            let prize = 3 + self.agent.beds / 3;
            self.agent.coins += prize;
            self.say(&format!("Won a {prize}-coin prize at the flower festival."));
        }
        // Fishing contest on summer day 21: the basket is weighed and paid.
        if self.fishing_festival_today() && self.agent.fish > 0 {
            let prize = 4 + self.agent.fish.min(10) / 2;
            self.agent.coins += prize;
            self.say(&format!("Won a {prize}-coin prize at the fishing contest."));
        }
        self.post_orders();
        self.weather = self.roll_weather();
        self.agent.memory.scared_today = false;
        if self.weather == Weather::Storm { self.say("A storm is expected today."); }
        // Stored carrots spoil slowly in mild weather; cold days preserve them.
        if self.day_temp() > 6.0 && !self.has(Building::Chest) {
            let lost = self.agent.carrots / 20;
            self.agent.carrots -= lost;
            let lost = self.agent.potatoes / 40; // potatoes keep longer
            self.agent.potatoes -= lost;
        }
        // Wild land stays wild but never fills up: nothing new appears once a kind reaches its cap.
        let mut wild = self.fade_wild();
        if self.season() == Season::Spring && wild[1] < WILD_CAP[1] {
            if let Some(p) = self.random_wild_grass(3.0) { self.set(p, Tile::Tree); wild[1] += 1; }
        }
        // Cold days: the stove burns one log a day; a cold house makes sleep less restful.
        if self.cold_day() {
            if self.agent.wood > 0 { self.agent.wood -= 1; } else { self.say("Out of wood, the house is cold."); }
        }
        // The greenhouse stove burns a log on cold days while beds are planted.
        if self.cold_day() && self.agent.wood > 0 && self.greenhouse.iter().any(|t| matches!(t, Tile::Crop { .. })) { self.agent.wood -= 1; }
        // With the windmill standing and no grain to sow, the village brings a sack of seed wheat.
        // First day of summer: a neighbour brings pumpkin seeds to a farmer who has none (the second field must be dug).
        if self.season() == Season::Summer && (self.day() - 1).is_multiple_of(SEASON_DAYS) && self.agent.pumpkin_seeds == 0 && self.has(Building::Windmill) {
            self.agent.pumpkin_seeds = 3;
            self.say("A neighbor brought three pumpkin seeds.");
        }
        if self.has(Building::Windmill) && self.agent.wheat + self.agent.flour == 0 && self.wheat_in_field() == 0 {
            self.agent.wheat = WHEAT_GIFT;
            self.say("The villagers brought a sack of wheat seeds for the mill.");
        }
        self.agent.fish = self.agent.fish.min(4); // fish spoil overnight
        self.agent.apples = self.agent.apples.min(4);
        self.grow_orchard();
        // The cow grazes from spring to autumn; every other day her milk becomes a cheese in the kitchen.
        if self.has(Building::Barn) && self.season() != Season::Winter && self.day().is_multiple_of(2) {
            self.agent.meals = (self.agent.meals + 1).min(MEAL_CAP);
        }
        // Bees fly on mild dry days, twice as busy in summer warmth; rain and cold keep them in the hive.
        if self.has(Building::Beehive) && self.day_temp() >= 9.0 && !self.raining_now() && self.weather != Weather::Storm {
            self.agent.honey += if self.day_temp() >= 17.0 { 2 } else { 1 };
        }
        // Rocks surface now and then, so stone never runs out for good.
        for _ in 0..2 {
            if wild[0] >= WILD_CAP[0] { break; }
            if let Some(p) = self.random_wild_grass(3.0) { self.set(p, Tile::Rock); wild[0] += 1; }
        }
        self.raid_crows();
        self.tend_chickens();
        let flowers = if self.day_temp() < 6.0 || self.snow > 0.3 { 0 } else { 3 };
        for _ in 0..flowers {
            if wild[2] >= WILD_CAP[2] { break; }
            let (x, y) = self.random_tile();
            if self.tile(x, y) == Tile::Grass && !reserved(x, y) { self.set((x, y), Tile::Flower); wild[2] += 1; }
        }
    }

    /// Village orders: a missed one lapses at dawn; every third day from ORDER_START_DAY the market posts a new
    /// one (carrots or potatoes, growing with the farm) that pays well above the market price.
    fn post_orders(&mut self) {
        let day = self.day();
        if let Some(o) = self.order.filter(|o| day > o.due) {
            self.order = None;
            let what = if o.kind == CropKind::Carrot { "carrots" } else { "potatoes" };
            self.say(&format!("The order for {} {} was not ready in time.", o.qty, what));
        }
        if self.order.is_none() && self.has(Building::Market) && day >= ORDER_START_DAY && day.is_multiple_of(3) {
            let kind = if hash(day as usize, 5).is_multiple_of(2) { CropKind::Carrot } else { CropKind::Potato };
            let qty = (6 + day / 3).min(24);
            let reward = qty * if kind == CropKind::Carrot { 3 } else { 4 }; // half again the market price
            self.order = Some(Order { kind, qty, due: day + 5, reward });
            let what = if kind == CropKind::Carrot { "carrots" } else { "potatoes" };
            self.say(&format!("Village order: {qty} {what} within 5 days ({reward} coins)."));
        }
    }

    /// Simulate ahead to `day` (1-based) at `phase` of that day (0 = midnight, 0.5 = noon), in the
    /// renderer's fixed steps so the result matches watching it live. Never goes back in time.
    pub fn advance_to(&mut self, day: u32, phase: f64) {
        let target = ((day.max(1) - 1) as f64 + phase.clamp(0.0, 0.999)) * DAY;
        while self.time < target { self.step(0.05); }
    }

    pub fn step(&mut self, dt: f32) {
        // a story scene stops the clock: only its lines move on, as they do on screen
        if self.story.active.is_some() { self.story_tick(dt); return; }
        self.time += dt as f64;

        if self.day() != self.last_day { self.start_day(); }

        // Weather on the ground (wind, soil water, snow, ice, frost), then crops grow by temperature and water.
        self.step_climate(dt);
        self.step_story(dt);
        // a storm hits when it breaks (around midday), not at dawn
        let p = self.phase();
        if self.storm_now() && p - (dt as f64 / DAY) < 0.4 { self.storm_damage(); }
        let rotted = self.grow_crops(dt);
        if rotted > 0 {
            self.withered += rotted;
            self.agent.memory.rot_lessons += rotted;
            self.say(&format!("{rotted} crops rotted in the field."));
        }

        let sleeping = matches!(self.agent.task, Some(Task { act: Act::Sleep, .. }))
            && dist(self.agent.x, self.agent.y, HOUSE) < 0.2;

        // Needs
        // Cold burns more food: outdoors by the air temperature, in bed by whether the stove is lit.
        let air = self.temperature();
        let warm_house = self.agent.wood > 0 || !self.cold_day();
        let cold = if sleeping { if warm_house { 1.05 } else { 1.3 } } else { 1.0 + ((8.0 - air) / 30.0).clamp(0.0, 0.4) };
        // Working in rain or snow is tiring, and so is the heat of a hot afternoon (the well's cool water halves it).
        let heat = ((air - 26.0) / 30.0).clamp(0.0, HEAT_DRAIN - 1.0) * if self.has(Building::Well) { 0.5 } else { 1.0 };
        let wet = if matches!(self.weather, Weather::Rain | Weather::Snow) { WET_DRAIN } else { 1.0 + heat };
        let a = &mut self.agent;
        a.food = (a.food - cold * dt * 100.0 / (DAY as f32 * 1.3)).max(0.0);
        let chill = if !warm_house { COLD_HOUSE_REST } else { 1.0 };
        if sleeping { a.energy = (a.energy + dt * chill * (1.0 + BED_BOOST * a.house_lvl as f32 + GARDEN_BOOST * a.beds as f32 / MAX_BEDS as f32) * 100.0 / (DAY as f32 * 0.25)).min(100.0); }
        else { a.energy = (a.energy - wet * dt * 100.0 / (DAY as f32 * AWAKE_DAYS)).max(0.0); }
        if a.food <= 0.0 || a.energy <= 0.0 { a.health -= dt * 3.0; } else { a.health = (a.health + dt * 0.5).min(100.0); }
        if a.health <= 0.0 {
            a.faints += 1; a.health = 40.0; a.food = 30.0; a.energy = 50.0; a.task = None;
            a.x = HOUSE.0 as f32 + 0.5; a.y = HOUSE.1 as f32 + 1.5;
            self.say("Fainted! Woke up at home.");
        }

        // A brush with starvation is remembered (at most once a day).
        if self.agent.food < 10.0 && !self.agent.memory.scared_today {
            let m = &mut self.agent.memory;
            m.scared_today = true;
            if m.hunger_scare < 0.4 {
                m.hunger_scare = (m.hunger_scare + 0.1).min(0.4);
                self.say("Got scared of going hungry. Will stock more food from now on.");
            }
        }

        // Emergency: starving with food in pocket interrupts the current task.
        let a = &self.agent;
        if a.food < 15.0 && a.stock() > 0 && !matches!(a.task, Some(Task { act: Act::Eat, .. })) {
            self.agent.task = None;
        }

        // during a story scene (and while it waits for the viewer) Wren stays put (the task in hand waits)
        if self.story.active.is_some() || self.story.waiting.is_some() { self.agent.moving = false; return; }
        let mut task = match self.agent.task { Some(t) => t, None => self.decide() };
        if let Some(i) = ALL_ACTS.iter().position(|a| *a == task.act) { self.act_time[i] += dt; }
        self.min_food = self.min_food.min(self.agent.food);
        if self.walk_step(&mut task, dt) { self.agent.task = Some(task); return; }

        if task.act == Act::Shelter {
            let storm = self.storm_now();
            self.agent.task = if storm { Some(task) } else { None };
            return;
        }
        if task.act == Act::Sleep {
            // Sleep lasts until dawn: a rested farmer stays in bed instead of working in the dark.
            // A daytime nap is short: up again once half rested.
            let (night, day) = (self.is_night(), self.daytime());
            let e = self.agent.energy;
            let done = (e >= 99.0 && !night) || (day && e >= NAP_WAKE);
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
