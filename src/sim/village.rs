//! Who lives where in the valley, what they do and when. A day is worked out from the clock, the weather, the season and
//! the story alone: nothing here is saved, changes the farm, or asks the dice, so Wren's balance and old saves are not
//! touched. The renderer walks everyone to where `World::stop_now` says they should be (render/villagers.rs).

use super::story::{first_scene, Place, Who, FLAG_APPRENTICE, FLAG_MILL_OPEN};
use super::*;

/// Someone of the valley: one of Millbrook's four villagers (by their look) or one of the story's people.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Soul { Villager(usize), Named(Who) }

/// Millbrook's villagers: the gardener, the woodcutter, an old neighbour and the road keeper.
pub const GARDENER: usize = 0;
pub const WOODCUTTER: usize = 1;
pub const NEIGHBOUR: usize = 2;
pub const ROAD_KEEPER: usize = 3;
pub const VILLAGERS: usize = 4;

/// Everyone, villagers first.
pub const SOULS: [Soul; 14] = {
    use Soul::*;
    [Villager(0), Villager(1), Villager(2), Villager(3), Named(Who::Rosalind), Named(Who::Pip), Named(Who::Marisol), Named(Who::Ezra), Named(Who::Bea),
     Named(Who::Hollis), Named(Who::Nell), Named(Who::June), Named(Who::Tobias), Named(Who::Agnes)]
};

/// What someone does where they are.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Doing {
    /// Indoors: at the spot they go in through the door.
    Indoors,
    /// Standing about: behind a counter's door, talking, resting.
    Stand,
    /// With their back to us: at the farm's stall, or drawing water.
    Turned,
    Chop, Water, Mend, Hoe, Fish,
    /// A place in the festival's ring round the square (0..RING).
    Dance(usize),
}

/// How fast the valley's people walk (Pip runs), in tiles per hour of the game's clock. A renderer second at 1x is
/// `TIME_SCALE` sim seconds, so this is about a tile and a half a second on screen.
pub fn pace(soul: Soul) -> f32 { if soul == Soul::Named(Who::Pip) { 39.0 } else { 30.0 } }

/// How many dance in the ring on festival days; whoever else comes looks on.
pub const RING: usize = 7;

/// Where the others stand on festival days, beside the ring and before the stalls (tiles from the well).
const LOOKERS_ON: [(f32, f32); 5] = [(-2.8, 3.3), (3.9, 3.3), (-2.9, 4.7), (4.0, 4.7), (5.2, 3.9)];

/// One entry of a day: from this hour on they are at `spot` (or on the way there).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Stop { pub hour: f32, pub spot: (f32, f32), pub doing: Doing, pub what: &'static str }

impl World {
    /// Every cottage in the valley, by its bottom-left tile: the village's five, then (story farms) the newer three and Tobias's.
    pub fn cottages(&self) -> Vec<(usize, usize)> {
        let mut v: Vec<_> = terrain::village_spots(self.seed)[1..6].iter().map(|s| (s.0, s.1)).collect();
        if self.story.on { v.extend(terrain::new_homes(self.seed)); v.push(terrain::TOBIAS); }
        v
    }

    /// Which of `cottages` someone lives in (None: Agnes, over the river). Those who keep a shop live in it.
    pub fn home_of(&self, soul: Soul) -> Option<usize> {
        Some(match soul {
            Soul::Villager(i) if !self.story.on => i % 5,
            Soul::Villager(WOODCUTTER) => 5, Soul::Villager(NEIGHBOUR) => 6, Soul::Villager(_) => 4,
            Soul::Named(who) => match who {
                Who::Ezra => 0, Who::Bea | Who::Marisol => 1, Who::Rosalind | Who::Pip => 2, Who::Hollis => 3, Who::Nell | Who::June => 7, Who::Tobias => 8,
                _ => return None,
            },
        })
    }

    /// Their own front door: where they step out in the morning and go in at night.
    pub fn door_of(&self, soul: Soul) -> (f32, f32) {
        match self.home_of(soul) {
            Some(i) => door_step(self.cottages()[i]),
            // Agnes's farmhouse stands back from the bank
            None => { let (x, y) = self.far_bank(); (x + 4.2, y - 0.4) }
        }
    }

    /// Whether someone is about in the valley at all: the villagers always, the story's people once Wren has met them.
    pub fn about(&self, soul: Soul) -> bool {
        let Soul::Named(who) = soul else { return true };
        self.story.on && first_scene(who).is_some_and(|s| self.story.played(s)) && !(who == Who::Marisol && self.marisol_away())
    }

    /// Someone's work, in a few words.
    pub fn job_of(&self, soul: Soul) -> &'static str {
        match soul {
            Soul::Villager(GARDENER) => "Tends Millbrook's flowers", Soul::Villager(WOODCUTTER) => "Keeps the village in firewood", Soul::Villager(NEIGHBOUR) => "Wren's best customer",
            Soul::Villager(ROAD_KEEPER) => "Mends the village road", Soul::Villager(_) => "",
            Soul::Named(who) => match who {
                Who::Ezra => "Postman and archivist", Who::Bea => "Keeps the Kettle", Who::Rosalind => "Baker at the Warm Crust",
                Who::Pip => if self.story.flag(FLAG_APPRENTICE) { "Hollis's apprentice" } else { "Kites and a secret fort" },
                Who::Hollis => if self.story.flag(FLAG_MILL_OPEN) { "The Whistler's miller" } else { "Carpenter at the Workshop" },
                Who::Marisol => "Studies the wind", Who::Nell => "Fishes at Stillwater", Who::June => "Helps Nell at the dock",
                Who::Tobias => "Farms next door", Who::Agnes => "Keeps sheep", _ => "",
            },
        }
    }

    /// Where someone lives, in words.
    pub fn home_name(&self, soul: Soul) -> &'static str {
        match soul {
            Soul::Villager(_) if !self.story.on => "A cottage in the village",
            Soul::Villager(WOODCUTTER) => "The cottage by the woods, west of Millbrook",
            Soul::Villager(NEIGHBOUR) => "The last cottage on the road",
            Soul::Villager(_) => "The cottage with the flower beds",
            Soul::Named(who) => match who {
                Who::Ezra => "Over the post office", Who::Bea => "The Kettle", Who::Marisol => "A room at the Kettle", Who::Rosalind | Who::Pip => "Over the bakery",
                Who::Hollis => "Behind the workshop", Who::Nell | Who::June => "The cabin at Stillwater", Who::Tobias => "The cottage next door", _ => "The Thorne farm, over the river",
            },
        }
    }

    /// Someone's whole day today, by the hour, in order: the first entry is at midnight, the last keeps them in for the night.
    pub fn plan_of(&self, soul: Soul) -> Vec<Stop> {
        let home = self.door_of(soul);
        let at = |hour: f32, spot: (f32, f32), doing: Doing, what: &'static str| Stop { hour, spot, doing, what };
        let mut v = vec![at(0.0, home, Doing::Indoors, "At home, asleep")];
        let last = |v: &mut Vec<Stop>, hour| v.push(at(hour, home, Doing::Indoors, "Home for the night"));
        let near = |p: Place, dx: f32, dy: f32| { let (x, y) = self.place_xy(p); (x as f32 + dx, y as f32 + dy) };
        let spots = terrain::village_spots(self.seed);
        let (wx, wy) = (spots[6].0 as f32, spots[6].1 as f32);
        let slot = SOULS.iter().position(|s| *s == soul).unwrap_or(0);
        // everyone keeps their own few steps of the square, between the board and the last house
        let square = (wx - 2.9 + (slot % 5) as f32 * 1.3 + (slot / 5) as f32 * 0.35, wy + 3.1 + (slot / 5) as f32 * 0.8);
        let far = matches!(soul, Soul::Named(Who::Tobias | Who::Agnes));

        // a festival: everybody near enough comes to the square
        let festival = self.festival_today() || self.fishing_festival_today() || self.flower_festival_today();
        if festival && !matches!(self.weather, Weather::Rain | Weather::Storm) && !far {
            let order = SOULS.iter().filter(|s| self.about(**s)).position(|s| *s == soul).unwrap_or(0);
            let (spot, doing, what) = if order < RING { (ring_spot((wx, wy), order as f32 / RING as f32 * std::f32::consts::TAU), Doing::Dance(order), "Dances at the festival") }
                else { let (dx, dy) = LOOKERS_ON[(order - RING) % LOOKERS_ON.len()]; ((wx + dx, wy + dy), Doing::Stand, "Looks on at the festival") };
            v.push(at(9.0 + slot as f32 * 0.07, spot, doing, what));
            last(&mut v, if matches!(soul, Soul::Named(Who::Nell | Who::June)) { 16.0 } else { 17.3 + slot as f32 * 0.05 });
            return v;
        }
        // a storm blows the festival off: everyone stays in
        if festival && self.weather == Weather::Storm {
            v.push(at(6.5, home, Doing::Indoors, "No festival in this weather"));
            last(&mut v, 18.5);
            return v;
        }
        // rain: the postman goes his round all the same, everyone else has work indoors
        if self.raining_now() && soul != Soul::Named(Who::Ezra) {
            v.push(at(6.5, home, Doing::Indoors, "Indoors, out of the rain"));
            last(&mut v, 18.5);
            return v;
        }

        let day = self.day();
        let (winter, ice) = (self.season() == Season::Winter || self.snow > 0.3, self.ice > 0.5);
        let stall = |i: usize| (HOUSE.0 as f32 + 1.4 + (i % 3) as f32 * 0.6, HOUSE.1 as f32 + 4.7);
        let open = self.has(Building::Market);
        // the way from the stall back to a door in Millbrook takes some two and a half hours
        match soul {
            Soul::Villager(GARDENER) => {
                let (spot, what) = if self.story.on { let b = terrain::beds(self.seed); ((b.0 as f32 + 0.4, (b.1 + b.3) as f32 + 0.45), "Waters the flower beds") }
                    else { ((home.0 + 1.6, home.1 + 0.3), "Waters the flowers by the door") };
                // nothing to water in the snow
                if winter { v.push(at(8.5, (home.0 + 1.2, home.1 + 0.2), Doing::Stand, "Looks over the sleeping garden")); }
                else { v.push(at(6.8, spot, Doing::Water, what)); }
                if open && !day.is_multiple_of(2) {
                    v.push(at(9.0, stall(0), Doing::Turned, "Shops at Wren's stall"));
                    v.push(at(12.3, square, Doing::Stand, "Swaps news on the square"));
                } else {
                    v.push(at(9.8, (wx + 0.5, wy + 1.15), Doing::Turned, "Draws water at the well"));
                    v.push(at(10.8, square, Doing::Stand, "Swaps news on the square"));
                    if !winter { v.push(at(12.5, spot, Doing::Water, what)); }
                }
                last(&mut v, 17.2);
            }
            Soul::Villager(WOODCUTTER) => {
                let (spot, what) = if self.story.on { let (_, b) = terrain::woodyard(self.seed); ((b.0 as f32 - 0.45, b.1 as f32 + 0.8), Doing::Chop) } else { ((home.0 - 1.4, home.1 + 0.4), Doing::Stand) };
                let chops = if what == Doing::Chop { "Splits logs by the woodpile" } else { "Stacks firewood by the door" };
                v.push(at(7.0, spot, what, chops));
                if open && day.is_multiple_of(3) { v.push(at(10.5, stall(1), Doing::Turned, "Shops at Wren's stall")); v.push(at(12.7, spot, what, chops)); }
                else { v.push(at(11.0, square, Doing::Stand, "Has lunch on the square")); v.push(at(12.8, spot, what, chops)); }
                v.push(at(16.2, square, Doing::Stand, "An evening word on the square"));
                last(&mut v, 17.4);
            }
            Soul::Villager(NEIGHBOUR) => {
                if open { v.push(at(7.4, stall(2), Doing::Turned, "Shops at Wren's stall")); v.push(at(11.0, square, Doing::Stand, "Rests on the square")); }
                else { v.push(at(9.0, square, Doing::Stand, "Rests on the square")); }
                v.push(at(15.4, (home.0 - 1.3, home.1 + 0.3), Doing::Stand, "Watches the road from the door"));
                last(&mut v, 17.6);
            }
            Soul::Villager(_) => {
                // a stretch on each side of the bridge: the mended road is his doorstep
                let road = |dx: usize| { let x = HOUSE.0 + dx; (x as f32 + 0.5, terrain::road_y(x, self.seed) as f32 + 0.75) };
                v.push(at(7.2, road(50), Doing::Mend, "Mends the road east of the bridge"));
                if open && day.is_multiple_of(2) { v.push(at(10.6, stall(0), Doing::Turned, "Shops at Wren's stall")); v.push(at(12.7, road(28), Doing::Mend, "Mends the road west of the bridge")); }
                else { v.push(at(11.0, road(28), Doing::Mend, "Mends the road west of the bridge")); v.push(at(14.0, road(53), Doing::Mend, "Mends the road in the village")); }
                last(&mut v, 16.2);
            }
            Soul::Named(Who::Ezra) => {
                let post = near(Place::PostOffice, 1.7, 0.8);
                v.push(at(6.5, post, Doing::Stand, "Sorts the post"));
                v.push(at(8.2, near(Place::WarmCrust, 0.5, 1.0), Doing::Turned, "Post for the Warm Crust"));
                v.push(at(8.9, near(Place::Kettle, 0.5, 1.0), Doing::Turned, "Post for the Kettle"));
                if day.is_multiple_of(2) { v.push(at(9.6, (HOUSE.0 as f32 + 1.9, HOUSE.1 as f32 + 1.8), Doing::Turned, "Letters for the farm")); v.push(at(12.4, post, Doing::Stand, "The post office is open")); }
                else { v.push(at(9.6, (home.0, home.1 + 0.4), Doing::Stand, "The post office is open")); }
                v.push(at(16.6, if self.raining_now() { post } else { square }, Doing::Stand, "Hears the day's news"));
                last(&mut v, 17.6);
            }
            Soul::Named(Who::Bea) => {
                let front = near(Place::Kettle, 1.7, 0.8);
                v.push(at(6.6, front, Doing::Stand, "Opens the Kettle"));
                v.push(at(8.0, near(Place::WarmCrust, -1.9, 1.1), Doing::Stand, "Fetches the day's bread"));
                v.push(at(9.4, front, Doing::Stand, "Minds the Kettle"));
                v.push(at(13.0, (wx - 0.55, wy + 1.1), Doing::Turned, "Draws water at the well"));
                v.push(at(14.0, front, Doing::Stand, "Minds the Kettle"));
                last(&mut v, 17.9);
            }
            Soul::Named(Who::Marisol) => {
                v.push(at(7.4, near(Place::Kettle, -1.0, 1.2), Doing::Stand, "Breakfast outside the Kettle"));
                v.push(at(8.8, near(Place::Whistler, -1.6, 0.9), Doing::Stand, "Measures the wind on the hill"));
                v.push(at(13.6, square, Doing::Stand, "Watches the weather from the square"));
                v.push(at(16.0, near(Place::Kettle, -1.0, 1.2), Doing::Stand, "Writes up the day's wind"));
                last(&mut v, 17.8);
            }
            Soul::Named(Who::Rosalind) => {
                let front = near(Place::WarmCrust, -0.7, 0.8);
                v.push(at(4.3, home, Doing::Indoors, "Baking, long before light"));
                v.push(at(6.6, front, Doing::Stand, "Sells the first loaves"));
                v.push(at(12.4, square, Doing::Stand, "A breath of air on the square"));
                v.push(at(13.6, front, Doing::Stand, "Minds the bakery"));
                last(&mut v, 17.7);
            }
            Soul::Named(Who::Pip) => {
                let front = near(Place::WarmCrust, 1.7, 0.9);
                v.push(at(7.4, front, Doing::Stand, "Breakfast at the bakery door"));
                if self.mill_day() { v.push(at(8.4, near(Place::Whistler, 1.7, 0.9), Doing::Stand, "Learns the mill at the Whistler")); }
                else {
                    let x = HOUSE.0 + 51;
                    v.push(at(8.6, (x as f32 + 0.5, terrain::road_y(x, self.seed) as f32 + 1.6), Doing::Stand, "Measures the wind, in Pips"));
                    v.push(at(11.5, front, Doing::Stand, "Lunch at the bakery door"));
                    v.push(at(13.0, near(Place::PostOffice, -1.3, 1.1), Doing::Stand, "Asks Ezra a hundred questions"));
                }
                v.push(at(15.2, square, Doing::Stand, "Plays on the square"));
                last(&mut v, 17.3);
            }
            Soul::Named(Who::Hollis) => {
                let bench = (home.0 - 1.5, home.1 + 0.4);
                // he keeps away from the locked mill until he opens its door again
                if self.story.flag(FLAG_MILL_OPEN) { v.push(at(7.0, near(Place::Whistler, 2.6, 0.6), Doing::Stand, "Looks after the Whistler")); }
                else {
                    v.push(at(7.0, bench, Doing::Mend, "Knocks a chair together at the workshop door"));
                    v.push(at(12.2, square, Doing::Stand, "Has lunch on the square"));
                }
                v.push(at(if self.story.flag(FLAG_MILL_OPEN) { 14.6 } else { 13.4 }, bench, Doing::Mend, "Knocks a bench together at the workshop door"));
                last(&mut v, 17.8);
            }
            Soul::Named(who @ (Who::Nell | Who::June)) => {
                let nell = who == Who::Nell;
                let dock = near(Place::StillwaterDock, if nell { 0.5 } else { -0.8 }, if nell { 1.4 } else { -0.5 });
                // through the ice nobody casts a line
                let (doing, what) = if !nell { (Doing::Stand, "Keeps Nell company at the dock") } else if ice { (Doing::Stand, "Looks out over the ice") } else { (Doing::Fish, "Fishes from the dock") };
                v.push(at(if nell { 6.4 } else { 8.0 }, dock, doing, what));
                v.push(at(11.4, (home.0 + if nell { 1.4 } else { -1.3 }, home.1 + 0.3), Doing::Stand, if nell { "Rests by the cabin" } else { "Lunch by the cabin" }));
                v.push(at(13.4, dock, doing, what));
                last(&mut v, 17.6);
            }
            Soul::Named(Who::Tobias) => {
                let f = terrain::TOBIAS_FIELD;
                let row = (f.0 as f32 + f.2 as f32 * 0.5 + 0.5, (f.1 + f.3) as f32 - 0.35);
                let by = (row.0, (f.1 + f.3) as f32 + 0.6);
                let (spot, doing, what) = if winter { (by, Doing::Stand, "Looks over his covered rows") } else { (row, Doing::Hoe, "Hoes his rows") };
                v.push(at(6.6, spot, doing, what));
                v.push(at(11.3, (home.0 + 1.5, home.1 + 0.3), Doing::Stand, "Rests by his door"));
                v.push(at(12.8, spot, doing, what));
                last(&mut v, 17.6);
            }
            Soul::Named(_) => {
                v.push(at(7.2, self.far_bank(), Doing::Stand, "Watches the river with Pepper"));
                last(&mut v, 17.4);
            }
        }
        v
    }

    /// The entry of someone's day that holds now; None while they are not in the valley. A storm sends everyone in.
    pub fn stop_now(&self, soul: Soul) -> Option<Stop> {
        if !self.about(soul) { return None; }
        let hour = (self.phase() * 24.0) as f32;
        if self.storm_now() { return Some(Stop { hour, spot: self.door_of(soul), doing: Doing::Indoors, what: "Indoors, out of the storm" }); }
        self.plan_of(soul).into_iter().rev().find(|s| s.hour <= hour)
    }

    /// Where the scene waiting or playing wants someone who has lines in it.
    pub fn called_to(&self, soul: Soul) -> Option<(f32, f32)> {
        let Soul::Named(who) = soul else { return None };
        if self.story_has(who) { self.speaker_xy(who) } else { None }
    }

    /// Pip's days at the mill: Saturdays, once Hollis has taken an apprentice.
    pub fn mill_day(&self) -> bool { self.story.flag(FLAG_APPRENTICE) && self.day_of_year().is_multiple_of(7) }
}

/// The step before a cottage's door.
pub fn door_step((x, y): (usize, usize)) -> (f32, f32) { (x as f32 + HOUSE_WIDE as f32 / 2.0, y as f32 + 1.2) }

/// The dancers' ring before the well at (wx, wy), at this angle.
pub fn ring_spot((wx, wy): (f32, f32), a: f32) -> (f32, f32) { (wx + 0.5 + a.cos() * 2.1, wy + 3.6 + a.sin() * 1.2) }

#[cfg(test)]
mod tests {
    use super::*;

    /// A story farm in its second year with everyone met, at midnight of `day`.
    fn valley(seed: u32, day: u32, weather: Weather) -> World {
        let mut w = World::new(seed);
        w.story.done = [u32::MAX; 4];
        // with the mill open and an apprentice in it, and without
        if day.is_multiple_of(2) { w.story.flags |= FLAG_MILL_OPEN | FLAG_APPRENTICE; }
        w.place(Building::Market);
        w.time = (day - 1) as f64 * DAY;
        w.weather = weather;
        w
    }

    fn length(from: (f32, f32), way: &[(f32, f32)]) -> f32 {
        way.iter().fold((0.0, from), |(d, a), b| (d + (b.0 - a.0).hypot(b.1 - a.1), *b)).0
    }

    /// Every day of every person can be walked: each spot is open ground they can reach, they are there a while before
    /// they have to move on, and everybody is indoors at their own door before dark.
    #[test]
    fn everyone_can_walk_their_day_and_is_home_before_dark() {
        for seed in [7, 1, 42, 13, 99, 1234] {
            for (day, weather) in [(113 + 20, Weather::Sunny), (113 + 21, Weather::Sunny), (113 + 27, Weather::Sunny), (113 + 30, Weather::Rain), (113 + 48, Weather::Sunny), (113 + 100, Weather::Snow)] {
                let w = valley(seed, day, weather);
                for soul in SOULS {
                    let plan = w.plan_of(soul);
                    let home = w.door_of(soul);
                    assert_eq!((plan[0].hour, plan[0].spot, plan[0].doing), (0.0, home, Doing::Indoors));
                    for (i, p) in plan.windows(2).enumerate() {
                        let (a, b) = (p[0], p[1]);
                        let what = format!("seed {seed} day {day} {soul:?}: {} -> {}", a.what, b.what);
                        assert!(a.hour < b.hour, "{what}: out of order");
                        let hoeing = b.doing == Doing::Hoe;
                        assert!(hoeing || w.walkable(b.spot.0, b.spot.1), "{what}: stands on {:?} at {:?}", w.tile(b.spot.0 as usize, b.spot.1 as usize), b.spot);
                        let Some(way) = w.folk_route(a.spot, b.spot) else { panic!("{what}: no way from {:?} to {:?}", a.spot, b.spot) };
                        let there = b.hour + length(a.spot, &way) / pace(soul);
                        // (Agnes's meadow is wild land; everyone else walks clear of trees and crops)
                        let next = plan.get(i + 2).map_or(19.3, |n| n.hour - 0.25);
                        assert!(there <= next, "{what}: arrives at {there:.1}, should be there by {next:.1}");
                        for q in way.windows(2) { for k in 0..=20 {
                            let f = k as f32 / 20.0;
                            let (x, y) = (q[0].0 + (q[1].0 - q[0].0) * f, q[0].1 + (q[1].1 - q[0].1) * f);
                            let t = w.tile(x as usize, y as usize);
                            assert!(!matches!(t, Tile::Pond | Tile::Soil | Tile::Crop { .. } | Tile::Garden) && (hoeing || a.doing == Doing::Hoe || t != Tile::Wall), "{what}: walks over {t:?} at {x:.1},{y:.1}");
                        } }
                    }
                    let end = plan.last().unwrap();
                    assert_eq!((end.spot, end.doing), (home, Doing::Indoors), "{soul:?} does not go home");
                }
            }
        }
    }

    /// Two people never stand in the same spot at the same hour.
    #[test]
    fn nobody_stands_in_somebody_elses_place() {
        for seed in [7, 1, 42] { for day in 113..113 + 28 {
            let mut w = valley(seed, day, Weather::Sunny);
            for half in 12..38 {
                w.time = (day - 1) as f64 * DAY + half as f64 / 48.0 * DAY;
                let out: Vec<_> = SOULS.iter().filter_map(|s| w.stop_now(*s).filter(|p| p.doing != Doing::Indoors).map(|p| (*s, p))).collect();
                for (i, a) in out.iter().enumerate() { for b in &out[..i] {
                    let d = (a.1.spot.0 - b.1.spot.0).hypot(a.1.spot.1 - b.1.spot.1);
                    assert!(d > 0.5, "seed {seed} day {day} {}:{:02}: {:?} ({}) and {:?} ({}) are {d:.2} apart", half / 2, half % 2 * 30, a.0, a.1.what, b.0, b.1.what);
                } }
            }
        } }
    }

    /// Storms send everyone in, rain all but the postman, nobody waters in winter or fishes through ice, and the
    /// people of the story are not about before Wren has met them.
    #[test]
    fn days_follow_the_weather_the_season_and_the_story() {
        let noon = |w: &mut World| w.time += DAY * 0.45;
        let mut w = valley(7, 140, Weather::Storm);
        noon(&mut w);
        assert!(SOULS.iter().all(|s| w.stop_now(*s).unwrap().doing == Doing::Indoors));
        let mut w = valley(7, 140, Weather::Rain);
        noon(&mut w);
        let out: Vec<_> = SOULS.iter().filter(|s| w.stop_now(**s).unwrap().doing != Doing::Indoors).collect();
        assert_eq!(out, [&Soul::Named(Who::Ezra)]);
        let mut w = valley(7, 113 + 100, Weather::Snow);
        w.ice = 1.0;
        assert!(SOULS.iter().flat_map(|s| w.plan_of(*s)).all(|p| !matches!(p.doing, Doing::Water | Doing::Fish | Doing::Hoe)));
        w = World::new(7);
        assert_eq!(SOULS.iter().filter(|s| w.stop_now(**s).is_some()).count(), VILLAGERS);
        w.story.on = false;
        assert!(SOULS[..VILLAGERS].iter().all(|s| w.stop_now(*s).is_some()), "a Classic farm keeps its villagers");
    }

    /// Everybody in Millbrook has a roof of their own household, and nobody on a Classic farm shares one.
    #[test]
    fn everyone_has_a_home() {
        let mut w = valley(42, 130, Weather::Sunny);
        let homes = w.cottages();
        for soul in SOULS { if let Some(i) = w.home_of(soul) { assert_eq!(w.tile(homes[i].0 + 2, homes[i].1), Tile::Wall, "{soul:?}"); } }
        for i in 0..homes.len() { assert!(SOULS.iter().any(|s| w.home_of(*s) == Some(i)), "cottage {i} stands empty"); }
        w.story.on = false;
        let own: std::collections::HashSet<_> = SOULS[..VILLAGERS].iter().map(|s| w.home_of(*s)).collect();
        assert_eq!(own.len(), VILLAGERS);
    }
}
