//! Climate: air temperature, wind, soil water, snow and ice, and what each crop needs.
//! Everything moves smoothly and persists: the temperature follows the sun through the year and the day plus
//! warm and cold spells that last days, the wind drifts between calm and breezy spells over game hours (it never
//! flickers), the soil dries out between rains, snow settles only when it is cold enough and melts when it thaws.
//! The noise here is a pure function of time and seed, so it never draws from the farmer's random stream.

use super::*;

/// One game hour in sim seconds.
pub const HOUR: f32 = DAY as f32 / 24.0;
/// Wind (0 calm .. 1 storm) below which a windmill's sails stand still ...
pub const SAIL_CUT_IN: f32 = 0.16;
/// ... and above which the miller furls the sails and sets the brake (a storm would wreck them).
pub const SAIL_FURL: f32 = 0.8;
/// Plots under the greenhouse glass (its 3x2 footprint).
pub const GH_PLOTS: usize = 6;
/// Growth-rate scale: with temperature, water and crop needs all at their best a crop grows this much faster than
/// GROW_SECS. Picked so a year's harvest matches the old season multipliers (spring 1.2, summer 1, autumn 0.8).
pub const GROWTH_K: f32 = 1.45;
/// Below this air temperature (deg C) frost kills frost-tender crops (potatoes, pumpkins) still growing outdoors.
pub const FROST_KILL: f32 = -0.5;
/// Soil water the well keeps the field at: the farmer waters from it.
pub const WELL_WATER: f32 = 0.55;
/// Days of the year (4 seasons).
const YEAR: f64 = (4 * SEASON_DAYS) as f64;

/// What a crop needs: it starts growing above `base` (deg C), grows fastest between `opt.0` and `opt.1`, stops at
/// `max`; `hardy` crops shrug off frost (carrots, wheat), tender ones die in it.
#[derive(Clone, Copy, Debug)]
pub struct Needs { pub base: f32, pub opt: (f32, f32), pub max: f32, pub hardy: bool }

impl CropKind {
    pub fn needs(self) -> Needs {
        match self {
            CropKind::Carrot => Needs { base: 4.0, opt: (15.0, 24.0), max: 31.0, hardy: true },
            CropKind::Potato => Needs { base: 6.0, opt: (14.0, 22.0), max: 29.0, hardy: false },
            CropKind::Wheat => Needs { base: 3.0, opt: (14.0, 23.0), max: 33.0, hardy: true },
            CropKind::Pumpkin => Needs { base: 11.0, opt: (20.0, 30.0), max: 37.0, hardy: false },
        }
    }
    /// How fast a ripe crop goes over in the ground (1 = the old pace of a third of a day): roots and pumpkins keep
    /// for days in the field, grain a little less.
    pub fn spoil_rate(self) -> f32 {
        match self { CropKind::Carrot => 0.3, CropKind::Potato => 0.2, CropKind::Wheat => 0.35, CropKind::Pumpkin => 0.15 }
    }
    /// 0..1: how well the crop grows at `t` deg C.
    pub fn temp_growth(self, t: f32) -> f32 {
        let n = self.needs();
        if t <= n.base || t >= n.max { 0.0 }
        else if t < n.opt.0 { (t - n.base) / (n.opt.0 - n.base) }
        else if t <= n.opt.1 { 1.0 }
        else { (n.max - t) / (n.max - n.opt.1) }
    }
}

/// Smooth value noise in -1..1, one bump per unit of `x`; the same for the same `key`.
pub fn smooth_noise(key: u32, x: f64) -> f32 {
    let i = x.floor();
    let f = (x - i) as f32;
    let h = |k: f64| (hash(k.max(0.0) as usize, key as usize) % 2001) as f32 / 1000.0 - 1.0;
    let s = f * f * (3.0 - 2.0 * f);
    h(i) + (h(i + 1.0) - h(i)) * s
}

/// Climate normal: the long-run mean air temperature at `time`: about 5 deg C as spring begins, 22 at the height of
/// summer, around freezing as autumn ends and -2 deep in winter.
pub fn normal_temp(time: f64) -> f32 {
    let pos = (time / DAY / YEAR).rem_euclid(1.0);
    10.0 + 12.0 * (std::f64::consts::TAU * (pos - 0.33)).cos() as f32
}

/// -1 at 3 in the morning .. 1 at 3 in the afternoon: the daily swing of the air temperature.
fn diurnal(phase: f64) -> f32 { (std::f64::consts::TAU * (phase - 0.625)).cos() as f32 }

/// 0 at night .. 1 at noon: how strongly the sun shines.
pub fn sun_height(phase: f64) -> f32 { ((phase - 0.25) * std::f64::consts::TAU).sin().max(0.0) as f32 }

impl World {
    /// A warm or cold spell (deg C): drifts over several days, so a cold snap or a mild week persists.
    pub fn spell(&self, time: f64) -> f32 {
        let d = time / DAY;
        3.0 * smooth_noise(self.seed ^ 0x7e57, d / 3.0) + 1.0 * smooth_noise(self.seed ^ 0x7e58, d)
    }

    /// Today's mean air temperature before the day's weather: the normal plus the current spell.
    pub fn dry_temp(&self) -> f32 { normal_temp(self.time) + self.spell(self.time) }

    /// Today's mean air temperature: clouds and rain keep it cooler, a heat wave hotter.
    pub fn day_temp(&self) -> f32 {
        let wx = match self.weather { Weather::Sunny => 0.0, Weather::Rain => -1.5, Weather::Storm => -2.5, Weather::Snow => -1.5 };
        self.dry_temp() + wx + if self.heat_wave() { 6.0 } else { 0.0 }
    }

    /// Air temperature now (deg C): the day's mean plus the swing from the cold small hours to the warm afternoon,
    /// which clouds and rain flatten.
    pub fn temperature(&self) -> f32 {
        let swing = if self.weather == Weather::Sunny { 5.0 } else { 2.0 };
        self.day_temp() + swing * diurnal(self.phase())
    }

    /// Inside the greenhouse: the sun warms the air under the glass, and in the cold months a small stove keeps it
    /// frost-free while there is firewood.
    pub fn greenhouse_temp(&self) -> f32 {
        let sun = sun_height(self.phase()) * if self.weather == Weather::Sunny { 1.0 } else { 0.4 };
        let t = self.temperature() + 4.0 + 10.0 * sun;
        if self.agent.wood > 0 { t.max(10.0) } else { t }
    }

    /// What the farmer expects the temperature to be at `time`: the normal, today's spell fading over three days, and
    /// a clear-sky daily swing (the coldest case for frost).
    /// Warm spells are not trusted past tonight.
    pub fn forecast_temp(&self, time: f64) -> f32 {
        let ahead = ((time - self.time) / DAY).max(0.0) as f32;
        // a careful farmer trusts a cold spell to last but not a warm one beyond tonight
        let spell = self.spell(self.time);
        let spell = if spell > 0.0 && ahead > 0.3 { 0.0 } else { spell * (1.0 - ahead / 3.0).max(0.0) };
        normal_temp(time) + spell + 5.0 * diurnal((time / DAY).fract())
    }

    /// Whether a crop sown outdoors now would come up and ripen: the soil must be warm enough to germinate today,
    /// and a frost-tender crop must not meet a frost before it is ripe. Hardy crops may overwinter (winter wheat).
    pub fn sow_outdoors_ok(&self, kind: CropKind) -> bool {
        let n = kind.needs();
        if self.day_temp() < n.base + 1.0 || self.snow > 0.3 { return false; }
        if n.hardy { return true; }
        let step = 2.0 * HOUR as f64;
        let mut g = 0.0;
        for k in 1..=(18.0 * DAY / step) as usize {
            let t = self.forecast_temp(self.time + k as f64 * step);
            // Tobias's Frost Book: forty years of nights, so Wren trusts a closer margin
            let margin = if self.story.flag(story::FLAG_FROST_BOOK) { 1.5 } else { 2.5 };
            if t < FROST_KILL + margin { return false; }
            g += step as f32 / GROW_SECS * GROWTH_K * 1.3 * kind.temp_growth(t) * kind.speed(); // typical watered soil
            if g >= RIPE { return true; }
        }
        false
    }

    /// 0.35 (dry) .. 1.5 (moist): how soil water speeds growth.
    pub fn water_growth(&self) -> f32 {
        let m = ((self.soil_water - 0.05) / 0.5).clamp(0.0, 1.0);
        0.35 + 1.15 * m * m * (3.0 - 2.0 * m)
    }

    /// Where the wind is heading: calm and breezy spells over a few game hours, calmest in the small hours and
    /// strongest in the afternoon, windier in autumn and winter, gusty under rain and a gale in a storm.
    pub fn wind_target(&self) -> f32 {
        let season = match self.season() { Season::Spring => 0.34, Season::Summer => 0.25, Season::Autumn => 0.38, Season::Winter => 0.4 };
        let p = self.phase();
        let daily = 0.82 + 0.3 * (std::f64::consts::TAU * (p - 0.6)).cos() as f32;
        let wx = match self.weather {
            Weather::Sunny => 1.0, Weather::Rain => 1.35, Weather::Snow => 1.25,
            Weather::Storm => if self.storm_now() { 2.6 } else if (0.3..0.75).contains(&p) { 1.6 } else { 1.2 },
        };
        let t = self.time / HOUR as f64;
        let spells = 1.0 + 0.45 * smooth_noise(self.seed ^ 0xa1, t / 3.0) + 0.12 * smooth_noise(self.seed ^ 0xa2, t / 0.8);
        (season * daily * wx * spells).clamp(0.0, 1.0)
    }

    /// Direction the wind blows towards (radians, 0 = east): mostly westerlies, veering slowly over half a day,
    /// sometimes swinging round to an easterly for a while.
    pub fn wind_dir(&self) -> f32 {
        1.9 * smooth_noise(self.seed ^ 0xb3, self.time / (14.0 * HOUR) as f64)
    }

    /// 0..1: how fast the windmill's sails turn: still below the cut-in wind, furled in a gale.
    pub fn sail_speed(&self) -> f32 {
        if self.wind < SAIL_CUT_IN || self.wind > SAIL_FURL { 0.0 } else { ((self.wind - SAIL_CUT_IN) / (0.6 - SAIL_CUT_IN)).min(1.0) }
    }

    /// One step of the weather on the ground: wind, soil water, snow and pond ice, and frost on tender crops.
    pub(super) fn step_climate(&mut self, dt: f32) {
        // the wind eases towards where the weather pushes it over about an hour, so it never flickers
        self.wind += (self.wind_target() - self.wind) * (1.0 - (-dt / (0.75 * HOUR)).exp());
        let t = self.temperature();
        let day = DAY as f32;
        // soil water: rain soaks it in a couple of hours; sun, warmth and wind dry it out over a day or two
        let rain = if self.storm_now() { 2.0 } else if self.raining_now() { 1.0 } else { 0.0 };
        let sun = 0.4 + 1.2 * sun_height(self.phase()) * if self.weather == Weather::Sunny { 1.0 } else { 0.4 };
        let dry = (0.03 + 0.012 * t.max(0.0)) * sun * (1.0 + 0.6 * self.wind) * if self.snow > 0.3 || self.ice > 0.5 { 0.2 } else { 1.0 };
        let mut w = self.soil_water + dt / day * (rain * 10.0 - dry);
        // snow settles when it snows in the cold and melts in a thaw (faster in rain), its water going into the soil
        if self.weather == Weather::Snow && t < 1.5 { self.snow += dt / (0.5 * day); }
        if t > 0.5 && self.snow > 0.0 {
            let melt = (dt / day * 0.15 * (t - 0.5) * (1.0 + rain)).min(self.snow);
            self.snow -= melt;
            w += melt * 0.6;
        }
        self.snow = self.snow.clamp(0.0, 1.0);
        // the pond freezes over in a sustained frost and thaws when it warms
        self.ice = (self.ice + dt / day * if t < 0.0 { 0.12 * -t } else { -0.15 * t }).clamp(0.0, 1.0);
        if self.has(Building::Well) && !self.is_night() { w = w.max(WELL_WATER); }
        self.soil_water = w.clamp(0.0, 1.0);
        // a hard frost kills frost-tender crops still growing outdoors (once a night is enough)
        if t < FROST_KILL && self.frost_day != self.day() {
            self.frost_day = self.day();
            let mut killed = 0;
            for i in self.field_indices().collect::<Vec<_>>() {
                if let Tile::Crop { growth, kind } = self.map[i] {
                    if growth < RIPE && !kind.needs().hardy { self.set((i % MAP_W, i / MAP_W), Tile::Soil); killed += 1; }
                }
            }
            for i in 0..FIELD2.2 * FIELD2.3 {
                let p = field2_site(i);
                if let Tile::Crop { growth, kind } = self.tile(p.0, p.1) {
                    if growth < RIPE && !kind.needs().hardy { self.set(p, Tile::Soil); killed += 1; }
                }
            }
            if self.greenhouse_temp() < FROST_KILL {
                for t in self.greenhouse.iter_mut() {
                    if matches!(*t, Tile::Crop { growth, kind } if growth < RIPE && !kind.needs().hardy) { *t = Tile::Soil; killed += 1; }
                }
            }
            if killed > 0 {
                self.frost_losses += killed as u32;
                self.say(&format!("A frost killed {killed} tender plants."));
            }
        }
    }

    /// Crop growth for one step: outdoors by air temperature and soil water, in the greenhouse by its own warmth
    /// (watered by hand). Ripe crops age (and at last rot) by day only, slower in the cold.
    pub(super) fn grow_crops(&mut self, dt: f32) -> u32 {
        let (t, gh_t) = (self.temperature(), self.greenhouse_temp());
        let rate = dt / GROW_SECS * GROWTH_K * self.water_growth();
        let gh_rate = dt / GROW_SECS * GROWTH_K * 1.3;
        let cool = |t: f32| (0.35 + t / 25.0).clamp(0.25, 1.3);
        let age = if self.is_night() { 0.0 } else { dt / GROW_SECS };
        let mut rotted = 0;
        let (x0, y0, x1, y1) = self.field_box;
        let rows = if x0 <= x1 { self.map[y0 * MAP_W..(y1 + 1) * MAP_W].chunks_mut(MAP_W) } else { self.map[..0].chunks_mut(MAP_W) };
        let grow = |tile: &mut Tile, rate: f32, t: f32, rotted: &mut u32| {
            if let Tile::Crop { growth, kind } = tile {
                *growth += if *growth >= RIPE { age * cool(t) * kind.spoil_rate() } else { rate * kind.speed() * kind.temp_growth(t) };
                if *growth >= RIPE + WITHER { *tile = Tile::Soil; *rotted += 1; }
            }
        };
        for tile in rows.flat_map(|row| row[x0.min(x1)..=x1].iter_mut()) { grow(tile, rate, t, &mut rotted); }
        if self.has(Building::Greenhouse) {
            for tile in self.greenhouse.iter_mut() { grow(tile, gh_rate, gh_t, &mut rotted); }
        }
        rotted
    }

    /// The greenhouse plot to work: a ripe crop to pick, or an empty bed to sow.
    pub fn greenhouse_plot(&self, ripe: bool) -> Option<usize> {
        if !self.has(Building::Greenhouse) { return None; }
        self.greenhouse.iter().position(|t| if ripe { self.is_ripe(*t) } else { *t == Tile::Soil })
    }

    /// What to sow in the main field (carrots or potatoes) and where: outdoors where the weather allows it, under
    /// glass where it doesn't (winter, frost ahead) and a greenhouse bed is free; None keeps the seeds for later.
    pub fn sowing_plan(&self, empty_soil: Option<(usize, usize)>) -> Option<((usize, usize), CropKind)> {
        let a = &self.agent;
        if a.seeds + a.potato_seeds == 0 { return None; }
        // potatoes are slow but filling: favoured in autumn to stock up for winter, and whenever the potato store is
        // small compared to carrots
        let ordered = self.order.filter(|o| a.crop(o.kind) < o.qty + 10).map(|o| o.kind);
        let want_potato = a.potato_seeds > 0 && ordered != Some(CropKind::Carrot)
            && (self.season() == Season::Autumn || a.potatoes * 2 < a.carrots || a.seeds == 0 || ordered == Some(CropKind::Potato));
        let order = if want_potato { [CropKind::Potato, CropKind::Carrot] } else { [CropKind::Carrot, CropKind::Potato] };
        let gh = self.greenhouse_plot(false).map(|_| Building::Greenhouse.site());
        for kind in order.into_iter().filter(|k| if *k == CropKind::Potato { a.potato_seeds > 0 } else { a.seeds > 0 }) {
            if let Some(p) = empty_soil.filter(|_| self.sow_outdoors_ok(kind)) { return Some((p, kind)); }
        }
        for kind in order.into_iter().filter(|k| if *k == CropKind::Potato { a.potato_seeds > 0 } else { a.seeds > 0 }) {
            if let Some(p) = gh.filter(|_| self.agent.wood > 0 || self.greenhouse_temp() > kind.needs().base) { return Some((p, kind)); }
        }
        None
    }
}
