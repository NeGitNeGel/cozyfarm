//! Carrying out a task: what each action does to the world, plus chickens and skills.

use super::*;

impl World {
    /// Daily: chickens eat a seed each and lay an egg; well-fed flocks grow;
    /// without a fence a fox may take one at night.
    pub(super) fn tend_chickens(&mut self) {
        if self.chickens == 0 { return; }
        let fed = self.chickens.min(self.agent.seeds);
        self.agent.seeds -= fed;
        // hens lay with the daylight: about half as often in the short days of winter
        let laid = if self.season() == Season::Winter { fed.div_ceil(2) } else { fed };
        self.agent.eggs = (self.agent.eggs + laid).min(12); // eggs don't keep
        if fed == self.chickens && self.chickens < MAX_CHICKENS && self.day().is_multiple_of(3) {
            self.chickens += 1;
            self.say("A chick hatched!");
        }
        if !self.has(Building::Fence) && self.rand().is_multiple_of(5) {
            self.chickens -= 1;
            self.agent.memory.fox_lessons += 1;
            self.say("A fox took a chicken in the night! Made a note to build a fence.");
        }
    }

    /// Sow or pick a greenhouse bed: carrots and potatoes under glass when it is too cold outdoors.
    fn tend_greenhouse(&mut self, act: Act) {
        if act == Act::Plant {
            let (Some(i), Some((_, kind))) = (self.greenhouse_plot(false), self.sowing_plan(None)) else { return };
            let a = &mut self.agent;
            match kind { CropKind::Potato => a.potato_seeds -= 1, _ => a.seeds -= 1 }
            if !self.today.iter().any(|m| m.starts_with("Sowing the greenhouse")) { self.say("Sowing the greenhouse beds."); }
            self.greenhouse[i] = Tile::Crop { growth: 0.0, kind };
        } else {
            let Some(i) = self.greenhouse_plot(true) else { return };
            let Tile::Crop { kind, .. } = self.greenhouse[i] else { return };
            self.greenhouse[i] = Tile::Soil;
            let bonus = if self.rand() % 6 < 1 + level(self.agent.farm_xp) { 2 } else { 1 };
            let a = &mut self.agent;
            match kind { CropKind::Potato => { a.potatoes += 1; a.potato_seeds += bonus; } _ => { a.carrots += 1; a.seeds += bonus; } }
            a.harvested += 1;
        }
        self.practice(Skill::Farming);
    }

    /// Gain practice in a skill and announce level-ups.
    pub(super) fn practice(&mut self, skill: Skill) {
        let a = &mut self.agent;
        let xp = match skill { Skill::Farming => &mut a.farm_xp, Skill::Wood => &mut a.wood_xp, Skill::Fishing => &mut a.fish_xp };
        let before = level(*xp);
        *xp += 1.0;
        let after = level(*xp);
        if after > before {
            let name = match skill { Skill::Farming => "Farming", Skill::Wood => "Woodcutting", Skill::Fishing => "Fishing" };
            self.say(&format!("{name} reached level {after}!"));
        }
    }

    /// Apply the effect of a finished action.
    pub(super) fn perform(&mut self, task: Task) {
        if task.target == Building::Greenhouse.site() && matches!(task.act, Act::Plant | Act::Harvest) { return self.tend_greenhouse(task.act); }
        let t = self.tile(task.target.0, task.target.1);
        let succeeded = match task.act {
            Act::Harvest => self.is_ripe(t),
            Act::Plant => t == Tile::Soil && if in_field2(task.target.0, task.target.1) { self.agent.wheat + self.agent.pumpkin_seeds > 0 } else { self.agent.seeds + self.agent.potato_seeds > 0 },
            Act::Till => t == Tile::Grass || (t == Tile::Flower && in_field2(task.target.0, task.target.1)),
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
                let fed = a.food;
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
                } else if a.pumpkins > 0 && a.food < 40.0 {
                    a.pumpkins -= 1;
                    a.food = (a.food + PUMPKIN_FOOD * boost).min(100.0);
                } else if a.carrots + a.potatoes > 0 {
                    let kind = if a.carrots == 0 || (a.potatoes > 0 && a.food < 40.0) { CropKind::Potato } else { CropKind::Carrot };
                    match kind { CropKind::Carrot => a.carrots -= 1, _ => a.potatoes -= 1 }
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
                } else if a.pumpkins > 0 {
                    a.pumpkins -= 1;
                    a.food = (a.food + PUMPKIN_FOOD * boost).min(100.0);
                } else {
                    a.meals -= 1;
                    a.food = (a.food + MEAL_FOOD * boost).min(100.0);
                }
                // A good meal also picks the farmer up: no need to lie down in the middle of the day.
                a.energy = (a.energy + (a.food - fed) * EAT_ENERGY).min(100.0);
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
                    CropKind::Wheat => a.wheat += 2 + extra,
                    CropKind::Pumpkin => { a.pumpkins += 1; a.pumpkin_seeds += 1 + extra; }
                }
                a.harvested += 1;
                let n = a.harvested;
                if first_potato { self.say("Harvested the first potato!"); }
                if kind == CropKind::Pumpkin && self.pumpkins_in_field() == 0 {
                    let n = self.agent.pumpkins;
                    self.say(&format!("Pumpkin harvest done: {n} pumpkins in the pantry."));
                }
                if n == 1 { self.say("Harvested the first carrot!"); }
                else if [10, 25, 50, 100, 200, 500].contains(&n) { self.say(&format!("Harvest number {n}!")); }
            }
            Act::Plant if t == Tile::Soil && in_field2(task.target.0, task.target.1) => {
                if self.agent.pumpkin_seeds > 0 && self.pumpkins_in_field() < PUMPKIN_PLOTS && self.sow_outdoors_ok(CropKind::Pumpkin) {
                    self.agent.pumpkin_seeds -= 1;
                    self.set(task.target, Tile::Crop { growth: 0.0, kind: CropKind::Pumpkin });
                } else if self.agent.wheat > 0 && self.sow_outdoors_ok(CropKind::Wheat) {
                    self.agent.wheat -= 1;
                    self.set(task.target, Tile::Crop { growth: 0.0, kind: CropKind::Wheat });
                }
            }
            Act::Plant if t == Tile::Soil && self.agent.seeds + self.agent.potato_seeds > 0 => {
                // the crop that suits the weather outdoors (see sowing_plan); if none does now, the seed is kept
                let Some((at, kind)) = self.sowing_plan(Some(task.target)) else { return };
                if at != task.target { return; }
                let a = &mut self.agent;
                match kind { CropKind::Carrot => a.seeds -= 1, _ => a.potato_seeds -= 1 }
                self.set(task.target, Tile::Crop { growth: 0.0, kind });
            }
            Act::Till if t == Tile::Grass || (t == Tile::Flower && in_field2(task.target.0, task.target.1)) => {
                self.set(task.target, Tile::Soil);
                let field = self.field_size();
                if field.is_multiple_of(5) { self.say(&format!("Grew the field to {field} tiles.")); }
            }
            Act::Forage if t == Tile::Flower => {
                self.set(task.target, Tile::Grass);
                // In autumn mushrooms grow among the flowers: a quick snack on the spot.
                if self.season() == Season::Autumn && self.rand().is_multiple_of(3) {
                    self.agent.food = (self.agent.food + MUSHROOM_FOOD).min(100.0);
                }
                // Wild flowers sometimes hide a potato seed.
                if self.rand().is_multiple_of(4) {
                    if self.agent.potato_seeds == 0 && self.agent.potatoes == 0 { self.say("Found a wild potato seed!"); }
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
                // Sitting quietly on the pier is restful too (a little).
                self.agent.energy = (self.agent.energy + FISH_ENERGY).min(100.0);
                // A practiced angler now and then lands a golden fish that sells for a purse of coins.
                if level(self.agent.fish_xp) >= GOLDEN_FISH_LEVEL && self.rand().is_multiple_of(20) {
                    self.agent.coins += GOLDEN_FISH_COINS;
                    self.agent.golden += 1;
                    self.say("Caught a golden fish!");
                }
            }
            Act::Sell => {
                if self.order_ready() {
                    let o = self.order.take().unwrap();
                    let a = &mut self.agent;
                    match o.kind { CropKind::Carrot => a.carrots -= o.qty, CropKind::Potato => a.potatoes -= o.qty, CropKind::Wheat => a.wheat -= o.qty, CropKind::Pumpkin => a.pumpkins -= o.qty }
                    a.coins += o.reward;
                    a.orders_done += 1;
                    self.say(&format!("Delivered the village order: {} coins.", o.reward));
                }
                let (c, p, e, f, h, ap, m) = self.surplus();
                let fl = self.agent.flour.saturating_sub(FLOUR_KEEP);
                let pk = self.agent.pumpkins.saturating_sub(PUMPKIN_KEEP);
                let cr = self.agent.crafts;
                let earned = c * 2 + p * 3 + e * 2 + f * fish_price(level(self.agent.fish_xp)) + h * HONEY_PRICE + ap * 2 + m * MEAL_PRICE + fl * FLOUR_PRICE + pk * PUMPKIN_PRICE + cr * CRAFT_PRICE;
                let earned = if self.trader_today() { earned * 3 / 2 } else { earned };
                let a = &mut self.agent;
                a.carrots -= c; a.potatoes -= p; a.eggs -= e; a.fish -= f; a.honey = 0; a.apples -= ap; a.meals -= m; a.flour -= fl; a.pumpkins -= pk; a.crafts = 0;
                a.coins += earned;
                if earned >= 10 { self.say(&format!("Earned {earned} coins at the market.")); }
            }
            Act::Upgrade if self.can_upgrade() && self.agent.upgrades() >= MAX_UPGRADES => {
                self.agent.coins -= DONATION;
                self.agent.donations += 1;
                self.say(&format!("Donated {DONATION} coins to the village square. The villagers are delighted."));
            }
            Act::Upgrade if self.can_upgrade() => {
                let c = self.upgrade_goal().unwrap();
                let a = &mut self.agent;
                a.coins -= c.0; a.wood -= c.1; a.stone -= c.2;
                if a.house_lvl < MAX_HOUSE { a.house_lvl += 1; } else if !a.steel { a.steel = true; } else if !a.flag { a.flag = true; } else if !a.vane { a.vane = true; } else { a.decor += 1; }
                let msg = ["Extended the house. The kitchen can cook meals now.", "Added a cozy porch to the house.", "Finished the house. Sleeps soundly now.", "Made a steel hoe and axe. Work goes much faster.", "Raised a flag over the house. The village admires it.", "Fixed a weather vane to the roof. Now knows which way the wind blows.",
                    "Put a bench by the door. Sits there in the evenings.", "Hung a birdhouse. Sparrows moved in.", "Made a fountain in the garden. The sound of water is so calming.", "Put up a statue in the middle of the farm. The farm is complete!"][a.upgrades() as usize - 1];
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
                if self.agent.beds == MAX_BEDS { self.say("The garden is finished. Flowers everywhere."); }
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
                else if a.eggs >= 1 && a.carrots >= 1 { a.eggs -= 1; a.carrots -= 1; }
                else { a.flour -= 1; } // a loaf of bread
                a.meals += 1;
            }
            Act::Whittle if self.agent.wood >= 1 && self.agent.crafts < CRAFT_CAP => {
                self.agent.wood -= 1;
                self.agent.crafts = (self.agent.crafts + 2).min(CRAFT_CAP); // a log makes a spoon and a bowl
            }
            Act::Mill if self.can_mill() => {
                let a = &mut self.agent;
                a.wheat -= 2;
                a.flour += 1;
                if a.flour == 1 { self.say("Milled the first flour."); }
            }
            Act::Craft if self.can_craft() => {
                let a = &mut self.agent;
                if !a.hoe && a.wood >= Self::HOE_COST.0 && a.stone >= Self::HOE_COST.1 {
                    a.wood -= Self::HOE_COST.0; a.stone -= Self::HOE_COST.1; a.hoe = true;
                    self.say("Made a hoe. Field work is faster.");
                } else {
                    a.wood -= Self::AXE_COST.0; a.stone -= Self::AXE_COST.1; a.axe = true;
                    self.say("Made an axe. Wood and stone work is faster.");
                }
            }
            Act::Build => if let Some(b) = self.can_build() {
                let a = &mut self.agent;
                a.wood -= b.cost().0; a.stone -= b.cost().1;
                self.place(b);
                let msg = match b {
                    Building::Chest => "Built a chest. Carrots no longer spoil.",
                    Building::Greenhouse => "Built a greenhouse. Crops grow in winter too.",
                    Building::Coop => "Built a coop. Two chickens arrived!",
                    Building::Fence => "Put a fence around the coop. Foxes can't get in.",
                    Building::Lantern => "Hung a lantern. Can work comfortably at night too.",
                    Building::Well => "Dug a well. Crops grow faster.",
                    Building::Windmill => "Built a windmill. Meals are more filling.",
                    Building::Market => "Set up a market stall. Can sell spare food now.",
                    Building::Beehive => "Set up a beehive. The bees will make honey.",
                    Building::Barn => "Built a barn. A cow arrived, there will be cheese!",
                    Building::Scarecrow => "Put up a scarecrow. Crows can't touch the crops anymore.",
                };
                if b == Building::Coop { self.chickens = 2; }
                self.say(msg);
            }
            _ => {} // target changed meanwhile; just re-decide
        }
    }
}
