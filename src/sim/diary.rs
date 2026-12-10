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
}
