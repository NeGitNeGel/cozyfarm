//! The farmer's utility AI: every action gets a score, the best one becomes the next task.

use super::*;

impl World {
    /// Utility AI: score every action, return the best with its target tile.
    pub(super) fn decide(&mut self) -> Task {
        let a = &self.agent;
        let (ax, ay) = (a.x, a.y);
        let here = (ax as usize, ay as usize);
        let hunger = 1.0 - a.food / 100.0;
        let tired = 1.0 - a.energy / 100.0;
        let night_now = self.is_night();
        let night = if night_now { 1.0 } else { 0.0 };
        let winter = self.season() == Season::Winter;
        let storm = self.storm_now();
        let Scan { ripe: field_ripe, empty_soil, flower, tree, rock, grass, field, growing, soil, soil2, wheat_growing, pumpkin_growing } = self.scan(ax, ay);
        // greenhouse beds: a ripe one counts like a ripe field crop (the farmer walks to the glasshouse door)
        let ripe = field_ripe.or(self.greenhouse_plot(true).map(|_| Building::Greenhouse.site()));
        let gh_growing = self.greenhouse.iter().filter(|t| matches!(t, Tile::Crop { .. })).count() as u32;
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

        // The second field: dug once the windmill stands, sown with wheat while the mill's stock is short.
        let dig2 = self.next_field2();
        // In summer a few of its plots go to pumpkins.
        let sow_pumpkin = a.pumpkin_seeds > 0 && pumpkin_growing < PUMPKIN_PLOTS && soil2.is_some() && self.sow_outdoors_ok(CropKind::Pumpkin);
        let sow_wheat = soil2.filter(|_| sow_pumpkin || (a.wheat >= 1 && a.wheat + (wheat_growing as u32) < WHEAT_GOAL && self.sow_outdoors_ok(CropKind::Wheat)));
        // Sow what the weather allows: outdoors when warm enough (and no frost ahead for tender crops), else under glass.
        let sow = self.sowing_plan(empty_soil).map(|s| s.0);
        let main_plant = if sow.is_some() { if stock + growing + gh_growing >= larder_goal { 0.0 } else { 0.5 } } else { 0.0 };
        let (plant, plant_at) = if main_plant == 0.0 && sow_wheat.is_some() { (0.4, sow_wheat) } else { (main_plant, sow) };
        let main_till = if field < self.field_goal() && (a.seeds as usize) + 1 > soil { 0.35 + 0.5 * (1.0 - field as f32 / self.field_goal() as f32) } else { 0.0 };
        let (till, till_at) = if main_till == 0.0 && dig2.is_some() { (0.3, dig2) } else { (main_till, grass) };

        // Evening carving wants a few spare logs beyond the goals' needs.
        let carve_wood = a.house_lvl >= 1 && a.crafts < CRAFT_CAP && a.wood < self.material_need_wood() + 3;

        let errand = self.story_goal().filter(|_| self.daytime() && a.food > 40.0 && a.energy > 30.0 && !storm);
        let mut opts: [Candidate; NACTS] = [
            (Act::Eat, if a.stock() > 0 { hunger * hunger * 1.6 + if a.food < 25.0 { 0.6 } else { 0.0 } } else { 0.0 }, Some(here)),
            // Sleep is for the night (and the late evening); by day only an exhausted farmer lies down.
            (Act::Sleep, if self.daytime() && a.energy >= NAP_ENERGY { 0.0 } else { tired * tired * 1.2 + night * tired * 0.9 }, Some(HOUSE)),
            (Act::Harvest, if ripe.is_some() { harvest_prio } else { 0.0 }, ripe),
            // Nothing grows in winter, so seeds are kept for spring.
            (Act::Plant, plant, plant_at),
            (Act::Till, till, till_at),
            // Curiosity: a comfortable farmer who has never found potatoes searches wild flowers for them.
            (Act::Forage, if flower.is_some() {
                if a.seeds == 0 { 0.55 } else if a.potato_seeds + a.potatoes == 0 && stock >= 10 { 0.56 } else { 0.15 }
            } else { 0.0 }, flower),
            (Act::Shelter, if storm { 1.0 } else { 0.0 }, Some(HOUSE)),
            // Tools are urgent (they speed up everything); buildings are long-term goals.
            (Act::Chop, if tree.is_some() { if need_wood > 0 { if tools_missing { 0.6 } else { build_prio } } else if winter && a.wood < 3 { 0.45 } else if garden_wood { 0.24 } else if carve_wood { 0.21 } else if a.wood < 20 { 0.12 } else { 0.0 } } else { 0.0 }, tree),
            (Act::Mine, if rock.is_some() { if need_stone > 0 { if tools_missing { 0.6 } else { build_prio } } else if a.stone < 20 { 0.12 } else { 0.0 } } else { 0.0 }, rock),
            (Act::Craft, if self.can_craft() { 0.7 } else { 0.0 }, Some(HOUSE)),
            (Act::Build, if build.is_some() { 0.7 } else { 0.0 }, build.map(|b| b.site())),
            // Spare time goes to the pond; fish don't keep, so only a few are stocked.
            (Act::Fish, if self.tile(DOCK.0 - 1, DOCK.1) == Tile::Pond && (!night_now || self.has(Building::Lantern)) && !storm && a.fish < fish_cap { 0.2 } else { 0.0 }, Some(DOCK)),
            (Act::Sell, { let (c, p, e, f, h, ap, m) = self.surplus(); if self.order_ready() { 0.5 } else if self.has(Building::Market) && c + p + e + f + h + ap + m + a.flour.saturating_sub(FLOUR_KEEP) + a.pumpkins.saturating_sub(PUMPKIN_KEEP) + a.crafts >= 4 && self.upgrade_goal().is_some_and(|g| a.coins < g.0) { if self.trader_today() { 0.45 } else { 0.4 } } else { 0.0 } }, Some(Building::Market.site())),
            (Act::Upgrade, if self.can_upgrade() { 0.7 } else { 0.0 }, Some(HOUSE)),
            (Act::Garden, if bed.is_some() { 0.25 } else { 0.0 }, bed),
            // a sapling (one a day at most) beats spare-time fishing and cooking, which are always on offer now
            (Act::Orchard, if pick.is_some() { 0.3 } else if sapling.is_some() { 0.26 } else { 0.0 }, pick.or(sapling)),
            // Spoiling fish, apples and eggs become meals that keep.
            (Act::Cook, if self.can_cook() { 0.23 } else { 0.0 }, Some(HOUSE)),
            // Grain becomes flour at the windmill (above spare-time fishing).
            // Evenings by the stove: a log becomes spoons and bowls for the market.
            (Act::Whittle, if self.can_whittle() { 0.45 } else { 0.0 }, Some(HOUSE)),
            (Act::Mill, if self.can_mill() { if a.wheat >= WHEAT_PILE { 0.32 } else { 0.26 } } else { 0.0 }, Some(Building::Windmill.site())),
            // A story errand (the next scene's place) beats spare-time jobs by day; otherwise a stroll.
            match errand {
                Some(p) => (Act::Wander, 0.9, Some(p)),
                None => (Act::Wander, 0.05, Some((HOME.0 + (self.rand() as usize) % HOME.2, HOME.1 + (self.rand() as usize) % HOME.3))),
            },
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
                Act::Wander if tr & HARDWORKING != 0 && errand.is_none() => o.1 *= 0.5,
                _ => {}
            }
        }
        if low_food {
            for o in opts.iter_mut().filter(|o| o.1 > 0.0 && matches!(o.0, Act::Harvest | Act::Plant | Act::Forage | Act::Fish)) { o.1 += 0.3; }
        }
        // Low energy slows everything except rest.
        for o in opts.iter_mut().filter(|o| !matches!(o.0, Act::Sleep | Act::Eat | Act::Shelter)) { o.1 *= 1.0 - tired * 0.5; }
        // Frozen or snow-covered ground can't be dug.
        if self.day_temp() < 2.0 || self.snow > 0.3 { for o in opts.iter_mut().filter(|o| o.0 == Act::Till) { o.1 = 0.0; } }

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
}
