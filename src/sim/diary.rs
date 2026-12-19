//! The daily CSV report and the farmer's diary.

use super::*;

impl World {
    pub const REPORT_HEADER: &'static str = "day,season,weather,food,energy,health,min_food,carrots,potatoes,eggs,fish,coins,house,seeds,potato_seeds,harvested_today,rotted_today,wood,stone,hoe,axe,buildings,chickens,field,farm_lvl,wood_lvl,faints,hunger_scare,rot_lessons,fox_lessons,t_eat,t_sleep,t_harvest,t_plant,t_till,t_forage,t_shelter,t_chop,t_mine,t_craft,t_build,t_wander,t_fish,t_sell,t_upgrade,t_garden,t_orchard,t_cook,t_mill,t_whittle,meals,orders_done,decor,rocks,trees,flowers,wheat,flour,pumpkins,crafts";

    /// One CSV row describing the day that just ended (call before write_diary resets counters).
    pub(super) fn report_row(&self) -> String {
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
        let [rocks, trees, flowers] = self.wild_counts();
        row.push_str(&format!(",{},{},{},{rocks},{trees},{flowers},{},{},{},{}", a.meals, a.orders_done, a.decor, a.wheat, a.flour, a.pumpkins, a.crafts));
        row
    }

    /// Write yesterday's diary entry from what changed during the day. Template-based, no network.
    pub(super) fn write_diary(&mut self) {
        let a = &self.agent;
        let (h0, w0, wood0, stone0) = self.day_start;
        let harvested = a.harvested.saturating_sub(h0);
        let rotted = self.withered.saturating_sub(w0);
        let gathered = (a.wood + a.stone) as i64 - (wood0 + stone0) as i64;
        let mut parts = vec![format!("Day {} ({}, {}):", self.last_day, season_of(self.last_day).label(), self.weather.label().to_ascii_lowercase())];
        // the story first: the morning plan and what happened in its scenes
        // (a day with scenes tells them instead of the plan: a journal line holds 255 letters)
        if self.story.journal.is_empty() && !self.story.today.is_empty() { parts.push(self.story.today.clone()); }
        parts.extend(self.story.journal.iter().take(3).cloned());
        parts.push(match harvested {
            0 => "Didn't manage to harvest anything today.".into(),
            1..=9 => format!("Gathered {harvested} crops."),
            _ => format!("A bountiful day, I gathered {harvested} crops!"),
        });
        if rotted > 0 { parts.push(format!("{rotted} crops rotted, I should pick them sooner.")); }
        if gathered > 0 { parts.push("I stocked up on wood and stone too.".into()); }
        // the day's events, in the farmer's own words (at most two)
        let mut told = 0;
        for m in &self.today {
            let line = if m.contains("Delivered the village order") { "I finished the village order, they were so happy." }
                else if m.contains("not ready in time") { "I couldn't finish the order in time. How embarrassing." }
                else if m.contains("Built a") || m.contains("Set up a") { "I finished a new building, the farm is growing." }
                else if m.contains("Donated") { "I made a donation to the village square. Everyone waved." }
                else if m.contains("A fox") { "A fox came in the night, I was so upset." }
                else if m.contains("A crow") { "The crows went after my crops." }
                else if m.contains("golden fish") { "I caught a golden fish today!" }
                else if m.contains("prize") { "I won a prize at the festival, what a lovely day." }
                else if m.contains("reached level") { "I'm getting better at my work." }
                else if m.contains("bench") || m.contains("birdhouse") || m.contains("fountain") || m.contains("statue") { "I added a new ornament to the garden." }
                else { continue };
            if !parts.iter().any(|p| p == line) { parts.push(line.into()); told += 1; }
            if told == 2 { break; }
        }
        // what most of the waking day went to
        if let Some((i, t)) = self.act_time.iter().enumerate().filter(|(i, _)| ALL_ACTS[*i] != Act::Sleep).max_by(|x, y| x.1.total_cmp(y.1)) {
            if *t > DAY as f32 * 0.15 { parts.push(format!("Most of my day went to \"{}\".", ALL_ACTS[i].label().to_ascii_lowercase())); }
        }
        let mood = if a.food < 30.0 { "I'm so hungry." }
            else if self.weather == Weather::Storm { "The storm scared me." }
            else if a.traits & SLEEPY != 0 && a.energy < 60.0 { "Sleepy again, I miss my bed." }
            else if a.traits & ANGLER != 0 && self.act_time[Act::Fish as usize] > DAY as f32 * 0.1 { "The lakeshore is the most beautiful place in the world." }
            else if a.health > 90.0 && a.food > 60.0 { ["I feel wonderful.", "A peaceful day.", "The farm is getting prettier."][(self.rand() % 3) as usize] }
            else { "A little tired." };
        parts.push(mood.into());
        let mut line = parts.join(" ");
        // the save keeps at most 255 bytes a line: cut on a letter boundary (a non-ASCII letter takes two bytes)
        while line.len() > 255 { line.pop(); }
        self.diary.push(line);
        if self.diary.len() > 60 { self.diary.remove(0); }
        self.today.clear();
        self.story.journal.clear();
        self.story.today.clear();
        let a = &self.agent;
        self.day_start = (a.harvested, self.withered, a.wood, a.stone);
        self.act_time = [0.0; NACTS];
        self.min_food = a.food;
    }
}
