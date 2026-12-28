//! Save / load.

use super::*;

// ---- Save / load: a tiny hand-written binary format, no extra crates ----

/// "CFS2" saves start with the map's size, the house's place on it and the world seed; "CFS1" saves (before the
/// big map) were always 48x28 with the house at (22, 12).
const SAVE_MAGIC: &[u8; 4] = b"CFS2";
const OLD_MAGIC: &[u8; 4] = b"CFS1";
const OLD_MAP: (usize, usize, usize, usize) = (48, 28, 22, 12);
/// Old saves had no seed: their land outside the farm is generated from this one.
const OLD_SEED: u32 = 0x5eed;

struct Writer(Vec<u8>);
impl Writer {
    pub(super) fn u8(&mut self, v: u8) { self.0.push(v); }
    pub(super) fn u32(&mut self, v: u32) { self.0.extend_from_slice(&v.to_le_bytes()); }
    pub(super) fn f32(&mut self, v: f32) { self.0.extend_from_slice(&v.to_le_bytes()); }
    pub(super) fn f64(&mut self, v: f64) { self.0.extend_from_slice(&v.to_le_bytes()); }
}

struct Reader<'a>(&'a [u8]);
impl Reader<'_> {
    pub(super) fn take<const N: usize>(&mut self) -> Option<[u8; N]> {
        let (head, rest) = self.0.split_at_checked(N)?;
        self.0 = rest;
        head.try_into().ok()
    }
    pub(super) fn u8(&mut self) -> Option<u8> { Some(self.take::<1>()?[0]) }
    pub(super) fn u32(&mut self) -> Option<u32> { Some(u32::from_le_bytes(self.take()?)) }
    pub(super) fn f32(&mut self) -> Option<f32> { Some(f32::from_le_bytes(self.take()?)) }
    pub(super) fn f64(&mut self) -> Option<f64> { Some(f64::from_le_bytes(self.take()?)) }
}

fn write_tile(w: &mut Writer, t: Tile) {
    match t {
        Tile::Grass => w.u8(0), Tile::Flower => w.u8(1), Tile::Soil => w.u8(2),
        Tile::Crop { growth, kind } => { w.u8(3); w.f32(growth); w.u8(kind as u8); }
        Tile::House => w.u8(4), Tile::Tree => w.u8(5), Tile::Rock => w.u8(6),
        Tile::Chest => w.u8(7), Tile::Greenhouse => w.u8(8), Tile::Coop => w.u8(9), Tile::Fence => w.u8(10), Tile::Well => w.u8(11), Tile::Windmill => w.u8(12), Tile::Lantern => w.u8(13), Tile::Pond => w.u8(14), Tile::Market => w.u8(15), Tile::Beehive => w.u8(16), Tile::Garden => w.u8(17), Tile::Scarecrow => w.u8(18), Tile::Sapling => w.u8(19), Tile::Apple { ripe } => w.u8(20 + ripe as u8), Tile::Path => w.u8(22), Tile::Barn => w.u8(23), Tile::Wall => w.u8(24),
    }
}

fn read_tile(r: &mut Reader) -> Option<Tile> {
    Some(match r.u8()? {
        0 => Tile::Grass, 1 => Tile::Flower, 2 => Tile::Soil,
        3 => Tile::Crop { growth: r.f32()?, kind: [CropKind::Carrot, CropKind::Potato, CropKind::Wheat, CropKind::Pumpkin].get(r.u8()? as usize).copied()? },
        4 => Tile::House, 5 => Tile::Tree, 6 => Tile::Rock, 7 => Tile::Chest,
        8 => Tile::Greenhouse, 9 => Tile::Coop, 10 => Tile::Fence, 11 => Tile::Well, 12 => Tile::Windmill, 13 => Tile::Lantern, 14 => Tile::Pond, 15 => Tile::Market, 16 => Tile::Beehive, 17 => Tile::Garden, 18 => Tile::Scarecrow, 19 => Tile::Sapling, 20 => Tile::Apple { ripe: false }, 21 => Tile::Apple { ripe: true }, 22 => Tile::Path, 23 => Tile::Barn, 24 => Tile::Wall,
        _ => return None,
    })
}

impl World {
    /// Serialise the whole world (except the event log).
    pub fn save(&self) -> Vec<u8> {
        let mut w = Writer(Vec::with_capacity(8192));
        w.0.extend_from_slice(SAVE_MAGIC);
        for v in [MAP_W, MAP_H, HOUSE.0, HOUSE.1] { w.u32(v as u32); }
        w.u32(self.seed);
        w.f64(self.time);
        w.u8(self.weather as u8);
        for v in [self.withered, self.chickens, self.rng, self.last_day] { w.u32(v); }
        // the map in runs of equal tiles (it is mostly grass): tile, then how many more follow (0-255)
        let mut i = 0;
        while i < self.map.len() {
            let t = self.map[i];
            let run = self.map[i + 1..].iter().take(255).take_while(|u| **u == t).count();
            write_tile(&mut w, t);
            w.u8(run as u8);
            i += run + 1;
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
        w.u8(32 + 4 + GH_PLOTS as u8);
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
        // the task in hand: action + 1 (0 = none), target x | y << 16, work left as f32 bits
        let t = a.task;
        w.u32(t.map_or(0, |t| ALL_ACTS.iter().position(|x| *x == t.act).unwrap_or(0) as u32 + 1));
        w.u32(t.map_or(0, |t| t.target.0 as u32 | (t.target.1 as u32) << 16));
        w.u32(t.map_or(0, |t| t.work.to_bits()));
        w.u32(self.layout);
        w.u32(a.wheat);
        w.u32(a.flour);
        w.u32(a.pumpkin_seeds);
        w.u32(a.pumpkins);
        w.u32(a.crafts);
        // climate (32-35): wind, soil water, snow, pond ice as f32 bits; then the greenhouse beds (36..): kind + 1
        // (0 = empty) in the low byte, growth * 1000 above it
        for v in [self.wind, self.soil_water, self.snow, self.ice] { w.u32(v.to_bits()); }
        for t in self.greenhouse { w.u32(match t { Tile::Crop { kind, growth } => (kind as u32 + 1) | (((growth.max(0.0) * 1000.0) as u32) << 8), _ => 0 }); }
        // the story's own block follows the fields (Classic farms have none)
        if self.story.on { self.story.write(&mut w.0); }
        w.0
    }

    /// Rebuild a world from `save()` output; `None` if the data is not a valid save.
    pub fn load(bytes: &[u8]) -> Option<World> {
        let mut r = Reader(bytes);
        let magic = r.take::<4>()?;
        let (old_w, old_h, old_hx, old_hy, seed, legacy) = if &magic == SAVE_MAGIC {
            let (mw, mh, hx, hy) = (r.u32()? as usize, r.u32()? as usize, r.u32()? as usize, r.u32()? as usize);
            (mw, mh, hx, hy, r.u32()?, false)
        } else if &magic == OLD_MAGIC {
            let (mw, mh, hx, hy) = OLD_MAP;
            (mw, mh, hx, hy, OLD_SEED, true)
        } else { return None; };
        // A saved map may be smaller than today's (an older update): it is moved so its house lands on today's
        // house, and the land around it comes from the seed. A bigger map than the game knows is not loaded.
        if old_w > MAP_W || old_h > MAP_H || old_hx > HOUSE.0 || old_hy > HOUSE.1
            || old_w - old_hx > MAP_W - HOUSE.0 || old_h - old_hy > MAP_H - HOUSE.1 { return None; }
        let (ox, oy) = (HOUSE.0 - old_hx, HOUSE.1 - old_hy);
        let mut w = World::new(seed);
        w.layout = 0; // saves without field 26 predate the farmyard layout
        w.log.clear();
        w.agent.traits = 0; // saves from before traits have a plain farmer
        w.story = Default::default(); // saves from before the story stay Classic farms unless their block says otherwise
        w.time = r.f64()?;
        w.weather = [Weather::Sunny, Weather::Rain, Weather::Storm, Weather::Snow].get(r.u8()? as usize).copied()?;
        w.withered = r.u32()?; w.chickens = r.u32()?; w.rng = r.u32()?; w.last_day = r.u32()?;
        let mut i = 0;
        while i < old_w * old_h {
            let t = read_tile(&mut r)?;
            let run = if legacy { 1 } else { r.u8()? as usize + 1 };
            // the old small map's wild land (grass, flowers, trees, rocks, the square pond) gives way to the new land
            let keep = !(legacy && matches!(t, Tile::Grass | Tile::Flower | Tile::Tree | Tile::Rock | Tile::Pond));
            for k in i..(i + run).min(old_w * old_h) {
                if keep { w.map[(k / old_w + oy) * MAP_W + k % old_w + ox] = t; }
            }
            i += run;
        }
        let a = &mut w.agent;
        for v in [&mut a.x, &mut a.y, &mut a.food, &mut a.energy, &mut a.health, &mut a.farm_xp, &mut a.wood_xp,
                  &mut a.memory.hunger_scare] { *v = r.f32()?; }
        for v in [&mut a.seeds, &mut a.carrots, &mut a.harvested, &mut a.faints, &mut a.potato_seeds, &mut a.potatoes,
                  &mut a.eggs, &mut a.wood, &mut a.stone, &mut a.memory.rot_lessons, &mut a.memory.fox_lessons] { *v = r.u32()?; }
        for v in [&mut a.hoe, &mut a.axe, &mut a.memory.scared_today] { *v = r.u8()? != 0; }
        a.x += ox as f32; a.y += oy as f32;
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
                        23 => w.agent.task = ALL_ACTS.get((v as usize).wrapping_sub(1)).map(|&act| Task { act, target: HOUSE, work: 0.0 }),
                        24 => if let Some(t) = w.agent.task.as_mut() { t.target = (((v & 0xffff) as usize + ox).min(MAP_W - 1), ((v >> 16) as usize + oy).min(MAP_H - 1)) },
                        25 => if let Some(t) = w.agent.task.as_mut() { t.work = f32::from_bits(v) },
                        26 => w.layout = v,
                        32 => w.wind = f32::from_bits(v), 33 => w.soil_water = f32::from_bits(v), 34 => w.snow = f32::from_bits(v), 35 => w.ice = f32::from_bits(v),
                        36.. if (i as usize) < 36 + GH_PLOTS => w.greenhouse[i as usize - 36] = match v & 0xff {
                            0 => Tile::Soil,
                            k => Tile::Crop { kind: [CropKind::Carrot, CropKind::Potato, CropKind::Wheat, CropKind::Pumpkin][(k as usize - 1).min(3)], growth: (v >> 8) as f32 / 1000.0 },
                        },
                        27 => w.agent.wheat = v, 28 => w.agent.flour = v, 29 => w.agent.pumpkin_seeds = v, 30 => w.agent.pumpkins = v, 31 => w.agent.crafts = v,
                        _ => {} }
                }
                // after the fields: the story block, or nothing (a Classic farm from before the story)
                if !r.0.is_empty() { w.story = super::story::Story::read(r.0)?; }
            }
        }
        if w.layout == 0 { w.lay_out_farmyard(); }
        if w.layout < 2 { super::terrain::build_village(&mut w.map, w.seed); w.layout = 2; }
        // story farms get Windmere's places (Classic farms keep the land they had)
        // layout 4 adds Mira's old well (Part 8), layout 5 the newer homes (terrain::new_homes): story saves get Windmere's newer places on load too
        if w.story.on && w.layout < 5 { super::terrain::build_windmere(&mut w.map, w.seed); w.layout = 5; }
        // farms from when the house was three tiles wide: today's footprints, in the yard, the village and Windmere
        if super::house_tiles().any(|(x, y)| w.tile(x, y) != Tile::Wall) {
            w.widen_buildings();
            super::terrain::build_village(&mut w.map, w.seed);
            if w.story.on { super::terrain::build_windmere(&mut w.map, w.seed); }
        }
        super::terrain::build_falls(&mut w.map, w.seed);
        w.field_tiles = w.count(|t| matches!(t, Tile::Soil | Tile::Crop { .. }))
            - (0..FIELD2.2 * FIELD2.3).map(field2_site).filter(|&(x, y)| matches!(w.tile(x, y), Tile::Soil | Tile::Crop { .. })).count();
        w.refit_field_box();
        let day = w.day();
        w.say(&format!("Save loaded. Continuing from day {day}."));
        // saves from before the big lake: flood the lake area wherever nothing was built
        for y in POND.1..POND.1 + POND.3 { for x in POND.0..POND.0 + POND.2 {
            if matches!(w.map[y * MAP_W + x], Tile::Grass | Tile::Flower | Tile::Tree | Tile::Rock) { w.map[y * MAP_W + x] = Tile::Pond; }
        } }
        Some(w)
    }
}
