//! Cozy farm: a self-driven farmer lives on its own; the player only watches.
//! All art lives in src/sprites.rs as text, no asset files.
//! Controls: 1-4 set game speed (1x, 4x, 16x, 64x), P pauses; the HUD buttons do the same by click or tap.

mod platform;
mod sim;
mod sprites;
use macroquad::prelude::*;
use sim::*;
use sprites::*;

/// HUD size in its own (logical) pixels; on narrow screens the whole HUD is scaled down to fit.
const HUD_H: f32 = 220.0;
const HUD_W: f32 = 1150.0;
const SIM_STEP: f32 = 0.05; // fixed simulation step in seconds
const LOG_DIR: &str = "logs";
const KEEP_SHOTS: u32 = 14; // keep the last two weeks of daily screenshots

// The pixel font from sprites.rs replaces macroquad's text functions everywhere in this file:
// it has the Turkish letters, and one small texture never grows (WebGL lost growing font atlases).
thread_local! {
    // per glyph: atlas slot, first lit column, advance in font pixels (proportional; digits keep full width)
    static GLYPHS: (Texture2D, std::collections::HashMap<char, (usize, usize, usize)>) = {
        let (cw, ch) = (FONT_W + 2, FONT_H + 2); // a clear border keeps neighbours out of the filtered edge
        let (w, h) = (cw * 16, ch * FONT.len().div_ceil(16));
        let mut px = vec![0u8; w * h * 4];
        let mut index = std::collections::HashMap::new();
        for (i, (c, g)) in FONT.iter().enumerate() {
            let cols: Vec<usize> = (0..FONT_W).filter(|&x| g.split('/').any(|r| r.as_bytes()[x] == b'#')).collect();
            let (first, last) = match (cols.first(), cols.last()) { (Some(&a), Some(&b)) if !c.is_ascii_digit() => (a, b), _ => (0, FONT_W - 1) };
            let adv = if *c == ' ' { 3 } else { last - first + 2 };
            index.insert(*c, (i, first, adv));
            for (r, row) in g.split('/').enumerate() {
                for (col, _) in row.bytes().enumerate().filter(|(_, b)| *b == b'#') {
                    let (x, y) = ((i % 16) * cw + 1 + col, (i / 16) * ch + 1 + r);
                    px[(y * w + x) * 4..][..4].copy_from_slice(&[255; 4]);
                }
            }
        }
        let tex = Texture2D::from_rgba8(w as u16, h as u16, &px);
        tex.set_filter(FilterMode::Linear);
        (tex, index)
    };
}

/// Pixels per font pixel for a given text size; lines come out about as wide as with the old font.
fn font_px(size: f32) -> f32 { size * 0.09 }

/// Same use as macroquad's: `y` is the baseline.
fn draw_text(text: impl AsRef<str>, x: f32, y: f32, size: f32, color: Color) -> TextDimensions {
    let s = font_px(size);
    GLYPHS.with(|(tex, index)| {
        let (cw, ch) = ((FONT_W + 2) as f32, (FONT_H + 2) as f32);
        let mut cx = x;
        for c in text.as_ref().chars() {
            let Some(&(i, first, adv)) = index.get(&c).or_else(|| index.get(&'?')) else { continue };
            if c != ' ' {
                let w = (FONT_W - first) as f32;
                let src = Rect::new((i % 16) as f32 * cw + 1.0 + first as f32, (i / 16) as f32 * ch + 1.0, w, FONT_H as f32);
                draw_texture_ex(tex, cx, y - FONT_BASE as f32 * s, color, DrawTextureParams {
                    dest_size: Some(vec2(w * s, FONT_H as f32 * s)), source: Some(src), ..Default::default() });
            }
            cx += adv as f32 * s;
        }
    });
    measure_text(text, None, size as u16, 1.0)
}

fn measure_text(text: impl AsRef<str>, _font: Option<&Font>, size: u16, scale: f32) -> TextDimensions {
    let s = font_px(size as f32 * scale);
    let n: usize = GLYPHS.with(|(_, index)| text.as_ref().chars().filter_map(|c| index.get(&c).or_else(|| index.get(&'?'))).map(|g| g.2).sum());
    let cap = (FONT_BASE - 2) as f32 * s;
    TextDimensions { width: n.saturating_sub(1) as f32 * s, height: cap, offset_y: cap }
}

/// Packs all sprites into one atlas texture; returns the texture and each sprite's source rect.
fn build_atlas(sprites: &[Vec<&str>]) -> (Texture2D, Vec<Rect>) {
    let w = (TILE * sprites.len()) as u16;
    let h = sprites.iter().map(|s| s.len()).max().unwrap() as u16;
    let mut img = Image::gen_image_color(w, h, Color::new(0., 0., 0., 0.));
    let mut rects = Vec::new();
    for (i, s) in sprites.iter().enumerate() {
        let ox = (i * TILE) as u32;
        for (y, row) in s.iter().enumerate() {
            assert_eq!(row.len(), TILE, "sprite {i} row {y} is not {TILE} wide");
            for (x, c) in row.bytes().enumerate() {
                let [r, g, b, a] = color_of(c);
                img.set_pixel(ox + x as u32, y as u32, Color::from_rgba(r, g, b, a));
            }
        }
        rects.push(Rect::new(ox as f32, 0., TILE as f32, s.len() as f32));
    }
    let tex = Texture2D::from_image(&img);
    tex.set_filter(FilterMode::Nearest);
    (tex, rects)
}

// atlas indices
const S_GRASS: usize = 0; const S_FLOWER: usize = 1; const S_SOIL: usize = 2;
const S_SPROUT: usize = 3; const S_LEAFY: usize = 4; const S_CARROT: usize = 5;
const S_HOUSE: usize = 6;
const S_TREE: usize = 7; const S_ROCK: usize = 8;
const S_CHEST: usize = 9; const S_GREENHOUSE: usize = 10;
const S_POTATO: usize = 11;
const S_COOP: usize = 12; const S_CHICKEN: usize = 13; const S_FENCE: usize = 14;
const S_FARMER: usize = 15; // 15, 16, 17 = idle, walk A, walk B
const S_WELL: usize = 18; const S_WINDMILL: usize = 19; const S_LANTERN: usize = 20; const S_WINDMILL_B: usize = 21;
const S_WATER: usize = 22; // 22, 23 = two ripple frames
const S_MARKET: usize = 24; const S_HOUSE_UP: usize = 25; // 25..=27 upgrade overlays
const S_BEEHIVE: usize = 28; const S_GARDEN: usize = 29; const S_SCARECROW: usize = 30;
const S_PATH: usize = 34; const S_DOG: usize = 35;
/// Garden decor bought after the weathervane, in DECOR order: bench, birdhouse, fountain, statue.
const S_DECOR: usize = 36; const S_BARN: usize = 40; const S_COW: usize = 41;
const S_SAPLING: usize = 31; const S_APPLE: usize = 32; const S_APPLE_RIPE: usize = 33;

fn window_conf() -> Conf {
    Conf {
        window_title: "Cozy Farm".into(),
        window_width: 1152,
        window_height: 842,
        fullscreen: true,
        window_resizable: false,
        ..Default::default()
    }
}

/// Darkness overlay alpha for the current time of day.
/// Daylight hours (heat veils are drawn only then).
fn p_day_ok(phase: f64) -> bool { (0.25..0.8).contains(&phase) }

fn darkness(phase: f64) -> f32 {
    // brightest at noon (0.5), darkest at midnight (0.0)
    let light = (phase * std::f64::consts::TAU - std::f64::consts::PI).cos() as f32; // -1 midnight .. 1 noon
    ((0.3 - light) * 0.55).clamp(0.0, 0.6)
}

fn bar(x: f32, y: f32, label: &str, v: f32, col: Color) {
    draw_text(label, x, y + 14., 20., WHITE);
    draw_rectangle(x + 70., y + 2., 120., 14., Color::new(0.2, 0.2, 0.2, 1.));
    draw_rectangle(x + 70., y + 2., 120. * v / 100., 14., col);
    // a bar below 25 pulses red-white so a worrying need is noticed at a glance
    if v < 25. {
        let pulse = (get_time() as f32 * 6.0).sin() * 0.5 + 0.5;
        draw_rectangle_lines(x + 70., y + 2., 120., 14., 2., Color::new(1.0, 0.3 + 0.7 * pulse, 0.3 + 0.7 * pulse, 1.0));
    }
    // quarter ticks make the level easier to read
    for q in 1..4 { draw_rectangle(x + 70. + 30. * q as f32, y + 2., 1., 14., Color::new(0., 0., 0., 0.45)); }
}

/// Opt-in anonymous feedback. The web page (web/index.html) owns the form address and the
/// consent flag; with no address configured nothing is ever sent. Native builds send nothing.
#[cfg(target_arch = "wasm32")]
mod feedback {
    extern "C" { fn cozy_fb_enabled() -> i32; fn cozy_fb_consent() -> i32; fn cozy_fb_set_consent(v: i32); fn cozy_fb_send(ptr: *const u8, len: usize); }
    /// A feedback form is configured on the page.
    pub fn available() -> bool { unsafe { cozy_fb_enabled() != 0 } }
    /// 0 = not asked yet, 1 = yes, 2 = no.
    pub fn consent() -> i32 { unsafe { cozy_fb_consent() } }
    pub fn set_consent(v: i32) { unsafe { cozy_fb_set_consent(v) } }
    pub fn send(text: &str) { unsafe { cozy_fb_send(text.as_ptr(), text.len()) } }
}
#[cfg(not(target_arch = "wasm32"))]
mod feedback {
    pub fn available() -> bool { false }
    pub fn consent() -> i32 { 2 }
    pub fn set_consent(_: i32) {}
    pub fn send(_: &str) {}
}

fn append(path: &str, line: &str) {
    use std::io::Write;
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(f, "{line}");
    }
}

/// Top panel: clock, needs bars, inventory, goal, memory, decision scores and the event log.
/// One minimap pixel colour per tile kind.
fn minimap_color(t: Tile) -> Color {
    match t {
        Tile::Grass | Tile::Flower => Color::from_rgba(70, 120, 60, 255),
        Tile::Soil => Color::from_rgba(120, 85, 50, 255),
        Tile::Crop { .. } => Color::from_rgba(150, 190, 60, 255),
        Tile::Tree | Tile::Sapling | Tile::Apple { .. } => Color::from_rgba(30, 80, 40, 255),
        Tile::Rock => Color::from_rgba(130, 130, 135, 255),
        Tile::Pond => Color::from_rgba(60, 110, 190, 255),
        Tile::Path => Color::from_rgba(170, 160, 140, 255),
        Tile::Fence | Tile::Garden => Color::from_rgba(150, 110, 70, 255),
        _ => Color::from_rgba(210, 90, 70, 255), // buildings
    }
}

/// Tiny whole-map overview in the HUD's top-right corner (2 px per tile); the farmer is a white dot.
fn draw_minimap(world: &World, lw: f32) {
    let (w, h) = (MAP_W as f32 * 2.0, MAP_H as f32 * 2.0);
    if lw < HUD_W + w { return; } // the HUD text runs about 1100 px wide
    let (ox, oy) = (lw - w - 10.0, 8.0);
    draw_rectangle(ox - 2.0, oy - 2.0, w + 4.0, h + 4.0, Color::from_rgba(15, 10, 15, 255));
    for y in 0..MAP_H {
        for x in 0..MAP_W {
            draw_rectangle(ox + x as f32 * 2.0, oy + y as f32 * 2.0, 2.0, 2.0, minimap_color(world.tile(x, y)));
        }
    }
    let blink = if (get_time() * 2.0) as i64 % 2 == 0 { WHITE } else { YELLOW };
    draw_rectangle(ox + world.agent.x * 2.0 - 1.0, oy + world.agent.y * 2.0 - 1.0, 4.0, 4.0, blink);
}

/// The four best-scoring actions, best first (ties keep decision order); no allocation, runs every frame.
fn top_scores(scores: &[(Act, f32)]) -> [Option<&(Act, f32)>; 4] {
    let mut top: [Option<&(Act, f32)>; 4] = [None; 4];
    for e in scores {
        let (mut cur, mut bumped) = (e, false);
        for slot in top.iter_mut() {
            // the new entry goes behind equal scores (it is later in decision order); a bumped one goes before them
            match slot {
                Some(o) if o.1 > cur.1 || (!bumped && o.1 == cur.1) => {}
                _ => { bumped = true; match slot.replace(cur) { Some(p) => cur = p, None => break } }
            }
        }
    }
    top
}

/// Clickable HUD buttons along the bottom of the HUD; a tap on a phone works like a click.
const BUTTONS: [&str; 7] = ["1x", "4x", "16x", "64x", "Durdur", "Günlük", "Tam ekran"];

/// Where button `i` sits, in HUD pixels.
fn button_rect(i: usize) -> Rect {
    let x = 10. + (0..i).map(|j| if j < 4 { 52. } else { 96. }).sum::<f32>();
    Rect::new(x, HUD_H - 26., if i < 4 { 48. } else { 92. }, 22.)
}

/// The HUD button under a point given in HUD pixels.
fn button_at(x: f32, y: f32) -> Option<usize> { (0..BUTTONS.len()).find(|&i| button_rect(i).contains(vec2(x, y))) }

/// Draw the HUD in its own pixels, scaled by `ui` (1.0 on wide screens, smaller on narrow ones).
fn draw_hud(world: &World, speed: f32, paused: bool, active: [bool; 7], ui: f32) {
    let (lw, lh) = (screen_width() / ui, screen_height() / ui);
    set_camera(&Camera2D::from_display_rect(Rect::new(0., lh, lw, -lh)));
    draw_hud_panel(world, speed, paused, lw);
    for (i, label) in BUTTONS.iter().enumerate() {
        let r = button_rect(i);
        draw_rectangle(r.x, r.y, r.w, r.h, if active[i] { Color::from_rgba(200, 160, 70, 255) } else { Color::from_rgba(70, 55, 60, 255) });
        draw_rectangle_lines(r.x, r.y, r.w, r.h, 1., Color::from_rgba(150, 120, 110, 255));
        let tw = measure_text(label, None, 18, 1.0).width;
        draw_text(label, r.x + (r.w - tw) / 2., r.y + 16., 18., if active[i] { BLACK } else { WHITE });
    }
    set_default_camera();
}

fn draw_hud_panel(world: &World, speed: f32, paused: bool, lw: f32) {
    let a = &world.agent;
    draw_rectangle(0., 0., lw, HUD_H, Color::from_rgba(40, 30, 35, 255));
    draw_minimap(world, lw);
    let hours = (world.phase() * 24.0) as u32;
    let mins = ((world.phase() * 24.0).fract() * 60.0) as u32;
    let spd = if paused { "DURDU".to_string() } else { format!("{}x", speed) };
    draw_text(format!("Yıl {}  Gün {}  {:02}:{:02}  {} ({})  {}   Hız: {}   Tuşlar: 1-4 P S D F Esc",
        world.year(), world.day(), hours, mins, world.season().label(), season_days_left(world.day()), world.weather.label(), spd), 10., 22., 22., WHITE);
    let tag = if world.heat_wave() { Some(("SICAK DALGASI", ORANGE)) } else if world.festival_today() { Some(("HASAT ŞENLİĞİ", GOLD)) } else if world.fishing_festival_today() { Some(("BALIK YARIŞMASI", SKYBLUE)) } else if world.flower_festival_today() { Some(("ÇİÇEK ŞENLİĞİ", PINK)) } else if world.trader_today() && world.has(Building::Market) { Some(("GEZGİN TÜCCAR", SKYBLUE)) } else { None };
    // right column, left of the minimap when there is room for one
    let rx = if lw >= HUD_W + MAP_W as f32 * 2.0 { lw - MAP_W as f32 * 2.0 - 190. } else { lw - 160. };
    if let Some((t, c)) = tag { draw_text(t, rx, 44., 18., c); }
    let (fname, fdays) = next_festival(world.day());
    draw_text(format!("Şenlik: {} ({})", fname, fdays), rx, 62., 16., LIGHTGRAY);

    bar(10., 34., "Tokluk", a.food, ORANGE);
    bar(10., 56., "Enerji", a.energy, SKYBLUE);
    bar(10., 78., "Sağlık", a.health, RED);
    draw_text(format!("Tohum: {}/{}  Havuç: {}  Patates: {}  Balık: {}  Bal: {}  Yemek: {}  Altın: {}  Ev: {}  Hasat: {}  Çürüyen: {}  Tarla: {}/{}",
        a.seeds, a.potato_seeds, a.carrots, a.potatoes, a.fish, a.honey, a.meals, a.coins, a.house_lvl, a.harvested, world.withered,
        world.field_size(),
        world.field_goal()), 10., 120., 20., WHITE);
    let tools = match (a.hoe, a.axe) {
        (true, true) => "çapa, balta", (true, false) => "çapa", (false, true) => "balta", _ => "yok",
    };
    let goal = match world.next_building() {
        Some(b) => format!("Hedef: {} ({} odun, {} taş)", b.label(), b.cost().0, b.cost().1),
        None => match (a.upgrades() < MAX_UPGRADES).then(|| upgrade_cost(a.upgrades())) {
            Some(c) => format!("Hedef: {} ({} altın, {} odun, {} taş)", if a.house_lvl < MAX_HOUSE { format!("ev {}", a.house_lvl + 1) } else if !a.steel { "çelik alet".to_string() } else if !a.flag { "bayrak".to_string() } else if !a.vane { "yelkovan".to_string() } else { DECOR[a.decor as usize].to_string() }, c.0, c.1, c.2),
            None if a.upgrades() >= MAX_UPGRADES => format!("Hedef: köy meydanına bağış ({} altın, {} kez verdi)", DONATION, a.donations),
            None if a.trees < MAX_TREES && world.day() >= 22 => format!("Hedef: meyve ağacı {}/{} (2 odun)", a.trees, MAX_TREES),
            None => "Hedef: her şey tamam".to_string(),
        },
    };
    draw_text(format!("Odun: {}{}  Taş: {}  Aletler: {}   {}", a.wood, if world.season() == Season::Winter && a.wood == 0 { " (soba sönük!)" } else { "" }, a.stone, tools, goal), 10., 140., 20., if world.goal_ready() { GREEN } else { WHITE });
    draw_text(format!("Çiftçilik {}/{}  Odun {}/{}  Balık {}/{}  Tavuk: {}  Yumurta: {}  Bahçe: {}/{}  Ağaç: {}  Elma: {}  Yol: {}/{}  Karga: {}",
        level(a.farm_xp), MAX_LEVEL, level(a.wood_xp), MAX_LEVEL, level(a.fish_xp), MAX_LEVEL, world.chickens, a.eggs, a.beds, MAX_BEDS, a.trees, a.apples, a.paved, PATH_LEN, world.crow_losses), 10., 160., 20., GOLD);
    // day clock: a strip that fills through the day, dark during the night hours
    let (cx, cw) = (10., 180.);
    draw_rectangle(cx, 100., cw, 8., Color::new(0.2, 0.2, 0.2, 1.));
    draw_rectangle(cx, 100., cw * 0.2, 8., Color::new(0.1, 0.1, 0.3, 1.));
    draw_rectangle(cx + cw * 0.8, 100., cw * 0.2, 8., Color::new(0.1, 0.1, 0.3, 1.));
    // a sun by day, a pale moon at night rides along the strip
    let (mx, my) = (cx + cw * world.phase() as f32, 104.);
    if world.is_night() {
        draw_circle(mx, my, 5., Color::new(0.85, 0.88, 1.0, 1.));
        draw_circle(mx + 2., my - 1., 4., Color::new(0.1, 0.1, 0.3, 1.));
    } else {
        draw_circle(mx, my, 5., GOLD);
    }
    // coin goal progress: fills as coins approach the price of the next house/tool/flag goal
    if let Some(price) = world.upgrade_goal().map(|c| c.0) {
        draw_rectangle(640., 174., 100., 8., Color::new(0.2, 0.2, 0.2, 1.));
        draw_rectangle(640., 174., 100. * (a.coins as f32 / price as f32).min(1.0), 8., GOLD);
        draw_text(format!("{}/{} altın", a.coins, price), 746., 182., 16., GOLD);
    }
    if let Some(o) = world.order {
        let what = if o.kind == CropKind::Carrot { "havuç" } else { "patates" };
        let left = (o.due + 1).saturating_sub(world.day());
        draw_text(format!("Sipariş: {} {} ({}/{}), {} gün, {} altın", o.qty, what, a.crop(o.kind).min(o.qty), o.qty, left, o.reward), 860., 182., 16., if world.order_ready() { GREEN } else { SKYBLUE });
    }
    let m = a.memory;
    draw_text(format!("Karakter: {}   Hafıza: açlık {:.1}  çürüyen {}  tilki {}  karga {}", trait_names(a.traits), m.hunger_scare, m.rot_lessons, m.fox_lessons, m.crow_lessons),
        10., 180., 18., GRAY);

    // decision scores: why it chose what it chose
    let top = top_scores(&a.scores);
    draw_text("Karar puanları:", 260., 44., 18., GRAY);
    // three rows fit above the inventory line
    for (i, (act, s)) in top.iter().flatten().take(3).enumerate() {
        let c = if i == 0 { YELLOW } else { LIGHTGRAY };
        draw_text(format!("{:<15} {:.2}", act.label(), s), 260., 62. + i as f32 * 18., 18., c);
    }

    draw_text("Günlük:", 560., 44., 18., GRAY);
    for (i, l) in world.log.iter().take(3).enumerate() {
        // cut long lines before they run into the festival column
        let mut end = l.len();
        while end > 0 && (!l.is_char_boundary(end) || measure_text(&l[..end], None, 18, 1.0).width > rx - 575.) { end -= 1; }
        draw_text(&l[..end], 560., 62. + i as f32 * 18., 18., if i == 0 { WHITE } else { LIGHTGRAY });
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let sheet = sheet();
    let (atlas, rects) = build_atlas(&sheet);
    // Continue from the autosave if there is one, unless the URL / environment asks for a given world.
    let opts = platform::Options::read();
    let saved = if opts.new { None } else { platform::load_save().and_then(|b| World::load(&b)) };
    let first_visit = saved.is_none() && !opts.new;
    if opts.new && opts.seed.is_none() && opts.day.is_none() { platform::clear_save(); } // ?new=1 starts the farm over
    // A shared or jumped-ahead world (?seed=, ?day=) is a guest: it never overwrites the player's own save.
    let guest = opts.seed.is_some() || opts.day.is_some();
    let mut world = saved.unwrap_or_else(|| {
        let mut w = World::new(opts.seed.unwrap_or(macroquad::miniquad::date::now() as u32));
        if let Some(d) = opts.day { w.advance_to(d, opts.phase.unwrap_or(50) as f64 / 100.0); }
        if let Some(i) = opts.weather { w.weather = [Weather::Sunny, Weather::Rain, Weather::Storm, Weather::Snow][i as usize]; }
        w
    });
    let mut saved_day = world.day();
    let mut show_diary = false;
    let mut welcome = first_visit && !opts.quiet;
    let mut speed = opts.speed.filter(|s| *s > 0).map_or(1.0, |s| s as f32);
    let mut paused = opts.speed == Some(0);
    let mut acc = 0.0f32;
    if platform::FILES { let _ = std::fs::create_dir_all(format!("{LOG_DIR}/shots")); }
    let stats_path = format!("{LOG_DIR}/days.csv");
    if platform::FILES && !std::path::Path::new(&stats_path).exists() {
        let _ = std::fs::write(&stats_path, format!("{}
", World::REPORT_HEADER));
    }
    let mut shot_day = 0u32;
    let mut fullscreen = cfg!(not(target_arch = "wasm32")); // the web page starts windowed
    let mut dog = (HOUSE.0 as f32, HOUSE.1 as f32 + 1.5); // render-only companion, not part of the sim
    let mut dog_flip = false;
    let mut prints: Vec<(f32, f32, f64)> = Vec::new(); // (x, y, time) footprints in the snow, render-only
    let mut banner = (0u32, -1e9_f64); // (day shown, wall-clock start) of the day banner, render-only
    let mut last_rain = -1e9_f64; // sim time of the last rain, for the rainbow (render-only)

    loop {
        if is_key_pressed(KeyCode::F) || is_key_pressed(KeyCode::F11) {
            fullscreen = !fullscreen;
            set_fullscreen(fullscreen);
        }
        if is_key_pressed(KeyCode::Escape) { break; }
        // HUD scale: 1.0 on wide screens; on narrow ones (phones) the HUD shrinks, but never below half size.
        let ui = (screen_width() / HUD_W).clamp(0.5, 1.0);
        let hud_h = HUD_H * ui;
        let asking = feedback::available() && feedback::consent() == 0;
        if asking {
            // the consent card below takes this tap
        } else if welcome && (is_mouse_button_pressed(MouseButton::Left) || get_last_key_pressed().is_some()) {
            welcome = false;
        } else if is_mouse_button_pressed(MouseButton::Left) {
            let (mx, my) = mouse_position();
            match button_at(mx / ui, my / ui) {
                Some(i @ 0..=3) => { speed = [1., 4., 16., 64.][i]; paused = false; }
                Some(4) => paused = !paused,
                Some(5) => show_diary = !show_diary,
                Some(6) => { fullscreen = !fullscreen; set_fullscreen(fullscreen); }
                _ => {}
            }
        }
        // Largest whole-number pixel scale that still shows about 14 tiles of height.
        let scale = ((screen_height() - hud_h) / (14.0 * TILE as f32)).floor().max(2.0);
        let ts = TILE as f32 * scale;
        for (k, s) in [(KeyCode::Key1, 1.), (KeyCode::Key2, 4.), (KeyCode::Key3, 16.), (KeyCode::Key4, 64.)] {
            if is_key_pressed(k) { speed = s; paused = false; }
        }
        if is_key_pressed(KeyCode::P) { paused = !paused; }
        if is_key_pressed(KeyCode::D) { show_diary = !show_diary; }

        if !paused {
            acc += get_frame_time().min(0.1) * speed;
            while acc >= SIM_STEP { world.step(SIM_STEP); acc -= SIM_STEP; }
        }
        // Autosave once per in-game day, and on demand with S.
        if !guest && (world.day() != saved_day || is_key_pressed(KeyCode::S)) {
            saved_day = world.day();
            platform::store_save(&world.save());
        }

        clear_background(BLACK);

        // Follow camera, clamped to the map and snapped to whole screen pixels so art stays crisp.
        let (view_w, view_h) = (screen_width(), screen_height() - hud_h);
        let (vis_w, vis_h) = ((view_w / ts) as usize + 1, (view_h / ts) as usize + 1);
        let cam_x = (world.agent.x * ts - view_w / 2.0).clamp(0.0, (MAP_W as f32 * ts - view_w).max(0.0)).round();
        let cam_y = (world.agent.y * ts - view_h / 2.0).clamp(0.0, (MAP_H as f32 * ts - view_h).max(0.0)).round();
        let (tx0, ty0) = ((cam_x / ts) as usize, (cam_y / ts) as usize);
        let draw = |idx: usize, x: f32, y: f32, flip_x: bool| {
            let r = rects[idx];
            draw_texture_ex(&atlas, x, y, WHITE, DrawTextureParams {
                source: Some(r), dest_size: Some(vec2(r.w * scale, r.h * scale)), flip_x, ..Default::default()
            });
        };

        // in a storm the wind pushes trees, apple trees and the scarecrow one pixel to and fro
        let storm = world.storm_now();
        let gust = |x: usize, y: usize| -> f32 {
            if !storm { return 0.0; }
            ((get_time() as f32 * 5.0 + (hash(x, y) % 7) as f32).sin().round()) * scale
        };
        for y in ty0..(ty0 + vis_h + 1).min(MAP_H) {
            for x in tx0..(tx0 + vis_w + 1).min(MAP_W) {
                let (px, py) = (x as f32 * ts - cam_x, y as f32 * ts + hud_h - cam_y);
                match world.tile(x, y) {
                    Tile::Grass => draw(S_GRASS, px, py, false),
                    Tile::Flower => draw(S_FLOWER, px, py, false),
                    Tile::Soil => draw(S_SOIL, px, py, false),
                    Tile::House => {
                        draw(S_GRASS, px, py, false); draw(S_HOUSE, px, py, false);
                        for l in 0..world.agent.house_lvl as usize { draw(S_HOUSE_UP + l, px, py, false); }
                        if world.agent.flag {
                            // flagpole on the roof, the cloth ripples in the wind
                            let t = get_time() as f32 * 4.0;
                            draw_rectangle(px + 3.0 * scale, py - 6.0 * scale, scale, 9.0 * scale, Color::new(0.35, 0.25, 0.2, 1.0));
                            for i in 0..5 {
                                draw_rectangle(px + (4 + i) as f32 * scale, py - 6.0 * scale + (t + i as f32 * 0.8).sin() * 0.6 * scale, scale, 3.0 * scale, Color::new(0.9, 0.25 + 0.1 * i as f32 * 0.5, 0.2, 1.0));
                            }
                        }
                        if world.agent.vane {
                            // weathervane: a cock that swings slowly with the wind
                            let sway = (get_time() as f32 * 0.7).sin();
                            let c = Color::new(0.2, 0.2, 0.25, 1.0);
                            draw_rectangle(px + 12.0 * scale, py - 3.0 * scale, scale, 5.0 * scale, c);
                            draw_rectangle(px + (10.0 + sway) * scale, py - 4.0 * scale, 5.0 * scale, scale, c);
                            draw_rectangle(px + (14.0 + sway) * scale, py - 5.0 * scale, scale, 2.0 * scale, Color::new(0.8, 0.3, 0.2, 1.0));
                        }
                    }
                    Tile::Tree => { draw(S_GRASS, px, py, false); draw(S_TREE, px + gust(x, y), py, false); }
                    Tile::Rock => { draw(S_GRASS, px, py, false); draw(S_ROCK, px, py, false); }
                    Tile::Chest => { draw(S_GRASS, px, py, false); draw(S_CHEST, px, py, false); }
                    Tile::Greenhouse => { draw(S_GRASS, px, py, false); draw(S_GREENHOUSE, px, py, false); }
                    Tile::Coop => { draw(S_GRASS, px, py, false); draw(S_COOP, px, py, false); }
                    Tile::Fence => { draw(S_GRASS, px, py, false); draw(S_FENCE, px, py, false); }
                    Tile::Lantern => { draw(S_GRASS, px, py, false); draw(S_LANTERN, px, py, false); }
                    Tile::Pond => {
                        draw(S_WATER + (get_time() * 1.5) as usize % 2, px, py, false);
                        // winter ice
                        if world.season() == Season::Winter { draw_rectangle(px, py, ts, ts, Color::new(0.88, 0.95, 1.0, 0.6)); }
                    }
                    Tile::Beehive => { draw(S_GRASS, px, py, false); draw(S_BEEHIVE, px, py, false); }
                    Tile::Barn => { draw(S_GRASS, px, py, false); draw(S_BARN, px, py, false); }
                    Tile::Garden => { draw(S_GRASS, px, py, false); draw(S_GARDEN, px, py, false); }
                    Tile::Scarecrow => { draw(S_GRASS, px, py, false); draw(S_SCARECROW, px + gust(x, y), py, false); }
                    Tile::Path => { draw(S_GRASS, px, py, false); draw(S_PATH, px, py, false); }
                    Tile::Sapling => { draw(S_GRASS, px, py, false); draw(S_SAPLING, px, py, false); }
                    Tile::Apple { ripe } => { draw(S_GRASS, px, py, false); draw(if ripe { S_APPLE_RIPE } else { S_APPLE }, px + gust(x, y), py, false); }
                    Tile::Market => { draw(S_GRASS, px, py, false); draw(S_MARKET, px, py, false); }
                    Tile::Well => { draw(S_GRASS, px, py, false); draw(S_WELL, px, py, false); }
                    Tile::Windmill => {
                        // Blades turn on real time so they stay smooth at any game speed.
                        let frame = if ((get_time() * 3.0) as u64).is_multiple_of(2) { S_WINDMILL } else { S_WINDMILL_B };
                        draw(S_GRASS, px, py, false);
                        draw(frame, px, py, false);
                    }
                    Tile::Crop { growth, kind } => {
                        draw(S_SOIL, px, py, false);
                        let ripe = if kind == CropKind::Potato { S_POTATO } else { S_CARROT };
                        draw([S_SPROUT, S_LEAFY, ripe][(growth as usize).min(2)], px, py, false);
                        // ripe crops glint now and then so they catch the eye
                        if growth >= RIPE {
                            let t = get_time() as f32 * 1.2 + (hash(x, y) % 100) as f32;
                            if t.fract() < 0.25 { draw_rectangle(px + (3 + hash(y, x) % 9) as f32 * scale, py + (3 + hash(x, y) % 6) as f32 * scale, scale, scale, Color::new(1.0, 1.0, 0.8, 1.0 - t.fract() * 4.0)); }
                        }
                    }
                }
            }
        }

        // garden decor the farmer bought after the weathervane; the fountain sparkles
        for i in 0..world.agent.decor as usize {
            let (dx, dy) = decor_site(i);
            let (px, py) = (dx as f32 * ts - cam_x, dy as f32 * ts + hud_h - cam_y);
            draw(S_DECOR + i, px, py, false);
            if i == 2 && world.season() != Season::Winter && (get_time() * 3.0).fract() < 0.5 {
                draw_rectangle(px + 7.0 * scale, py + scale, scale, scale, Color::new(0.85, 0.95, 1.0, 0.9));
            }
        }

        // the cow grazes beside the barn by day (render-only); in winter she stays inside
        if world.has(Building::Barn) && world.season() != Season::Winter && darkness(world.phase()) < 0.5 {
            let (bx, by) = Building::Barn.site();
            let t = world.time as f32 * 0.15;
            let ox = (t.sin() * 0.8 + 1.1) * ts;
            draw(S_COW, bx as f32 * ts + ox - cam_x, by as f32 * ts + hud_h + 0.2 * ts - cam_y, t.cos() < 0.0);
        }

        // chickens peck around the coop
        // (at dusk they roam less and less and huddle by the coop door through the night)
        let (cx, cy) = Building::Coop.site();
        let roam = 1.0 - darkness(world.phase());
        for i in 0..world.chickens as usize {
            let t = world.time as f32 * 0.4 + i as f32 * 2.1;
            let ox = (t.sin() * 0.9 * roam + (hash(i, 3) % 7) as f32 * 0.1 - 0.3) * ts;
            let oy = (((t * 0.7).cos() * 0.6 * roam) + 0.9) * ts;
            draw(S_CHICKEN, cx as f32 * ts + ox - cam_x, cy as f32 * ts + hud_h + oy - cam_y, t.cos() < 0.0);
        }

        if world.season() == Season::Winter {
            let a = &world.agent;
            if a.moving && prints.last().is_none_or(|p| (p.0 - a.x).hypot(p.1 - a.y) > 0.5) { prints.push((a.x, a.y + 0.3, world.time)); }
            prints.retain(|p| world.time - p.2 < 20.0);
            for p in &prints {
                draw_rectangle(p.0 * ts - cam_x, p.1 * ts + hud_h - cam_y, 2.0 * scale, 1.5 * scale, Color::new(0.45, 0.5, 0.6, 0.5 * (1.0 - ((world.time - p.2) / 20.0) as f32)));
            }
        } else if !prints.is_empty() { prints.clear(); }

        // wooden pier: planks over the pond edge and the dock tile, so fishing happens over water
        for tx in [DOCK.0 - 2, DOCK.0 - 1, DOCK.0] {
            let (qx, qy) = (tx as f32 * ts - cam_x, DOCK.1 as f32 * ts + hud_h - cam_y);
            draw_rectangle(qx, qy + ts * 0.2, ts, ts * 0.6, Color::new(0.55, 0.38, 0.2, 1.0));
            for k in 1..4 { draw_rectangle(qx + k as f32 * ts * 0.25, qy + ts * 0.2, scale * 0.6, ts * 0.6, Color::new(0.38, 0.25, 0.13, 1.0)); }
        }
        draw_rectangle((DOCK.0 - 2) as f32 * ts - cam_x, DOCK.1 as f32 * ts + hud_h - cam_y + ts * 0.15, scale * 1.5, ts * 0.7, Color::new(0.3, 0.2, 0.1, 1.0));
        let a = &world.agent;
        // while fishing the farmer stands out on the pier, not on the grass
        let ax = a.x - if matches!(a.task, Some(Task { act: Act::Fish, .. })) && !a.moving { 1.5 } else { 0.0 };
        let sleeping_inside = matches!(a.task, Some(Task { act: Act::Sleep, .. })) && !a.moving;
        let (fx, fy) = (ax * ts - ts * 0.5 - cam_x, a.y * ts - 20.0 * scale + hud_h - cam_y);
        if !sleeping_inside {
            // soft shadow under the farmer, fainter at night
            draw_ellipse(ax * ts - cam_x, a.y * ts + hud_h - cam_y + 0.3 * ts, 0.3 * ts, 0.1 * ts, 0.0, Color::new(0.0, 0.0, 0.0, 0.25 * (1.0 - darkness(world.phase()))));
            let frame = if a.moving { 1 + ((world.time * 8.0) as usize % 2) } else { 0 };
            // working (digging, chopping, casting) is a quick up-and-down bob
            let busy = !a.moving && matches!(a.task, Some(Task { act: Act::Till | Act::Plant | Act::Harvest | Act::Chop | Act::Mine | Act::Fish | Act::Garden | Act::Build, .. }));
            // work debris at the target tile: dirt, wood chips, stone dust or water drops
            if let (true, Some(task)) = (busy, a.task) {
                let col = match task.act { Act::Chop => Color::new(0.65, 0.45, 0.25, 1.0), Act::Mine => Color::new(0.7, 0.7, 0.72, 1.0), Act::Fish => Color::new(0.6, 0.8, 1.0, 1.0), _ => Color::new(0.5, 0.35, 0.2, 1.0) };
                let (bx, by) = ((task.target.0 as f32 + 0.5) * ts - cam_x, (task.target.1 as f32 + 0.6) * ts + hud_h - cam_y);
                let t = get_time() as f32 * 3.0;
                for i in 0..4 {
                    let f = (t + i as f32 * 0.25).fract();
                    let dir = if i % 2 == 0 { 1.0 } else { -1.0 } * (0.4 + (i / 2) as f32 * 0.5);
                    draw_rectangle(bx + dir * f * 0.6 * ts, by - (f * (1.0 - f)) * 1.6 * ts, scale, scale, Color { a: 1.0 - f, ..col });
                }
            }
            let bob = if busy { (get_time() as f32 * 12.0).sin().abs() * 1.5 * scale } else { 0.0 };
            draw(S_FARMER + frame, fx, fy - bob, a.flip);
            // out in the rain the farmer holds up a little red umbrella
            if world.raining_now() && !busy {
                let (ux, uy) = (fx + (if a.flip { 5.0 } else { 11.0 }) * scale, fy - bob);
                draw_line(ux, uy + 4.0 * scale, ux, uy + 10.0 * scale, scale * 0.8, Color::new(0.3, 0.2, 0.15, 1.0));
                draw_triangle(vec2(ux - 6.0 * scale, uy + 4.0 * scale), vec2(ux + 6.0 * scale, uy + 4.0 * scale), vec2(ux, uy - 1.0 * scale), Color::new(0.85, 0.2, 0.2, 1.0));
                draw_line(ux - 6.0 * scale, uy + 4.0 * scale, ux + 6.0 * scale, uy + 4.0 * scale, scale * 0.8, Color::new(0.95, 0.85, 0.85, 1.0));
            }
        }

        // a snowman stands by the house all winter
        if world.season() == Season::Winter {
            let (sx, sy) = ((HOUSE.0 as f32 - 1.2) * ts - cam_x, (HOUSE.1 as f32 + 1.9) * ts + hud_h - cam_y);
            let snow = Color::new(0.96, 0.98, 1.0, 1.0);
            draw_ellipse(sx, sy + 0.05 * ts, 0.3 * ts, 0.07 * ts, 0.0, Color::new(0.0, 0.0, 0.0, 0.18));
            draw_circle(sx, sy - 0.12 * ts, 0.2 * ts, snow);
            draw_circle(sx, sy - 0.42 * ts, 0.14 * ts, snow);
            let u = scale;
            draw_rectangle(sx - 2.0 * u, sy - 0.47 * ts, u, u, Color::new(0.1, 0.1, 0.1, 1.0));
            draw_rectangle(sx + u, sy - 0.47 * ts, u, u, Color::new(0.1, 0.1, 0.1, 1.0));
            draw_rectangle(sx - u * 0.5, sy - 0.42 * ts, 3.0 * u, u, Color::new(1.0, 0.5, 0.1, 1.0));
            draw_rectangle(sx - 3.0 * u, sy - 0.58 * ts, 6.0 * u, u, Color::new(0.2, 0.2, 0.25, 1.0));
        }

        // the dog trots after the farmer and waits by the door while they sleep
        {
            let (gx, gy) = if sleeping_inside { (HOUSE.0 as f32 + 0.3, HOUSE.1 as f32 + 1.4) } else { (a.x - if a.flip { -0.9 } else { 0.9 }, a.y + 0.2) };
            let (ddx, ddy) = (gx - dog.0, gy - dog.1);
            let dd = (ddx * ddx + ddy * ddy).sqrt();
            let running = dd > 0.35;
            if running {
                let step = (4.2 * get_frame_time()).min(dd);
                dog.0 += ddx / dd * step; dog.1 += ddy / dd * step;
                if ddx.abs() > 0.02 { dog_flip = ddx < 0.0; }
            }
            let bob = if running { (get_time() as f32 * 14.0).sin().abs() * 1.5 * scale } else { 0.0 };
            draw_ellipse(dog.0 * ts - cam_x, dog.1 * ts + hud_h - cam_y + 0.3 * ts, 0.25 * ts, 0.08 * ts, 0.0, Color::new(0.0, 0.0, 0.0, 0.2));
            draw(S_DOG, dog.0 * ts - ts * 0.5 - cam_x, dog.1 * ts - 0.6 * ts + hud_h - cam_y - bob, dog_flip);
            // a little heart floats up when the dog has caught up with the farmer and they both stand still
            if !running && !a.moving && !sleeping_inside {
                let age = (get_time() as f32 * 0.5).fract();
                let (hx, hy) = (dog.0 * ts - cam_x + (age * 9.0).sin() * 2.0 * scale, dog.1 * ts - 0.7 * ts + hud_h - cam_y - age * 0.6 * ts);
                let c = Color::new(0.95, 0.3, 0.4, 1.0 - age);
                draw_circle(hx - scale, hy, scale * 1.2, c);
                draw_circle(hx + scale, hy, scale * 1.2, c);
                draw_triangle(vec2(hx - 2.2 * scale, hy + 0.4 * scale), vec2(hx + 2.2 * scale, hy + 0.4 * scale), vec2(hx, hy + 2.8 * scale), c);
            }
        }

        // while the farmer sleeps, little z's float up from the chimney side of the house
        if sleeping_inside {
            let t = get_time() as f32;
            for i in 0..3 {
                let age = (t * 0.5 + i as f32 / 3.0).fract();
                let (zx, zy) = ((HOUSE.0 as f32 + 0.9) * ts - cam_x + (age * 5.0).sin() * 3.0 * scale, HOUSE.1 as f32 * ts + hud_h - cam_y - age * 1.6 * ts);
                let px = (10.0 + age * 12.0) * scale / 2.0 + 10.0;
                draw_text("z", zx, zy, px, Color::new(1.0, 1.0, 1.0, 1.0 - age));
            }
        }

        // fishing line and bobber
        if matches!(a.task, Some(Task { act: Act::Fish, .. })) && !a.moving {
            let t = get_time() as f32;
            let (bx, by) = ((DOCK.0 as f32 - 3.0 + (t * 1.3).sin() * 0.05) * ts - cam_x + ts * 0.5, (DOCK.1 as f32 + 0.5 + (t * 2.0).sin() * 0.04) * ts + hud_h - cam_y);
            draw_line(fx + ts * 0.7, fy + ts * 0.35, bx, by, 1.0, Color::new(0.9, 0.9, 0.9, 0.9));
            draw_circle(bx, by, 0.6 * scale, RED);
        }

        // Chimney smoke: thicker while the farmer is home or it is cold; drifts with real time.
        {
            let cold = world.season() == Season::Winter || world.is_night();
            let puffs = if sleeping_inside || cold { 6 } else { 3 };
            let (hx, hy) = (HOUSE.0 as f32 * ts - cam_x + ts * 0.68, HOUSE.1 as f32 * ts + hud_h - cam_y + 4.0 * scale);
            for i in 0..puffs {
                let t = ((get_time() as f32 * 0.35) + i as f32 / puffs as f32).fract(); // 0 = chimney, 1 = gone
                let x = hx + (t * 9.0 + i as f32).sin() * 2.0 * scale + t * 6.0 * scale;
                let y = hy - t * 14.0 * scale;
                let r = (1.0 + t * 2.5) * scale;
                draw_circle(x, y, r, Color::new(0.85, 0.85, 0.88, 0.55 * (1.0 - t)));
            }
        }

        // soft cloud shadows drift across the ground on sunny days
        if world.weather == Weather::Sunny && darkness(world.phase()) < 0.2 {
            let t = get_time() as f32;
            for i in 0..5 {
                let h = hash(i, 733) as f32;
                let x = (t * (9.0 + h % 7.0) + h * 5.0) % (screen_width() + 600.0) - 300.0;
                let y = hud_h + (h * 0.37 % 1.0) * (screen_height() - hud_h) * 0.9 + (t * 0.3 + h).sin() * 12.0;
                draw_ellipse(x, y, 130.0 + h % 50.0, 36.0 + h % 14.0, 0.0, Color::new(0.0, 0.05, 0.15, 0.07));
            }
        }

        // season tint and weather over the world
        let (wy, wh) = (hud_h, screen_height() - hud_h);
        let tint = match world.season() {
            Season::Spring => Color::new(1.0, 0.85, 0.9, 0.06),
            Season::Summer => Color::new(1.0, 0.95, 0.6, 0.06),
            Season::Autumn => Color::new(0.9, 0.5, 0.15, 0.16),
            Season::Winter => Color::new(0.92, 0.95, 1.0, 0.38),
        };
        draw_rectangle(0., wy, screen_width(), wh, tint);
        if world.raining_now() || world.weather == Weather::Snow {
            let snow = world.weather == Weather::Snow;
            let n = if world.storm_now() { 260 } else { 120 };
            for i in 0..n {
                let h = hash(i, 17) as f32;
                let fall = (world.time as f32 * if snow { 40. } else { 380. } + h) % wh;
                let x = (h * 0.37 + world.time as f32 * if snow { 12. } else { 60. }) % screen_width();
                if snow { draw_rectangle(x, wy + fall, 3., 3., WHITE); }
                else { draw_line(x, wy + fall, x - 3., wy + fall + 9., 1.5, Color::new(0.7, 0.8, 1.0, 0.6)); }
            }
        }

        // winter frost creeps in from the screen edges, thickest at night
        if world.season() == Season::Winter {
            let a = 0.10 + darkness(world.phase()) * 0.12;
            for i in 0..8 {
                let k = i as f32 / 8.0;
                let c = Color::new(0.85, 0.93, 1.0, a * (1.0 - k));
                let d = 3.0 + i as f32 * 5.0 * scale.max(1.0) * 0.5;
                draw_rectangle(0., wy, d, wh, c);
                draw_rectangle(screen_width() - d, wy, d, wh, c);
                draw_rectangle(0., wy, screen_width(), d, c);
                draw_rectangle(0., screen_height() - d, screen_width(), d, c);
            }
        }

        // autumn pumpkins ripen beside the house, with a little stem
        if world.season() == Season::Autumn {
            for i in 0..3 {
                let (px, py) = (HOUSE.0 as f32 - 1.6 + i as f32 * 0.55, HOUSE.1 as f32 + 1.15 + (i % 2) as f32 * 0.12);
                let (sx, sy) = (px * ts - cam_x, py * ts + hud_h - cam_y);
                draw_ellipse(sx, sy, 3.2 * scale, 2.6 * scale, 0.0, Color::new(0.95, 0.5, 0.1, 1.0));
                draw_ellipse(sx, sy, 1.4 * scale, 2.6 * scale, 0.0, Color::new(0.8, 0.38, 0.05, 1.0));
                draw_rectangle(sx - 0.5 * scale, sy - 3.6 * scale, scale, 1.4 * scale, Color::new(0.25, 0.5, 0.15, 1.0));
            }
        }

        // a little red mailbox on a post by the path to the house; its flag goes up on trader days
        {
            let (sx, sy) = ((HOUSE.0 as f32 + 2.9) * ts - cam_x, (HOUSE.1 as f32 + 1.2) * ts + hud_h - cam_y);
            draw_rectangle(sx - 0.5 * scale, sy - 5. * scale, scale, 5. * scale, Color::new(0.4, 0.27, 0.15, 1.0));
            draw_rectangle(sx - 2.5 * scale, sy - 8. * scale, 5. * scale, 3. * scale, Color::new(0.75, 0.15, 0.15, 1.0));
            if world.trader_today() { draw_rectangle(sx + 2.5 * scale, sy - 10. * scale, scale, 4. * scale, Color::new(0.95, 0.85, 0.2, 1.0)); }
        }

        // summer sunflowers stand tall beside the house and turn their faces with the sun
        if world.season() == Season::Summer {
            for i in 0..3 {
                let (px, py) = (HOUSE.0 as f32 + 1.7 + i as f32 * 0.5, HOUSE.1 as f32 + 1.1 + (i % 2) as f32 * 0.1);
                let (sx, sy) = (px * ts - cam_x, py * ts + hud_h - cam_y);
                draw_rectangle(sx - 0.5 * scale, sy - 7. * scale, scale, 7. * scale, Color::new(0.25, 0.5, 0.15, 1.0));
                let lean = (world.phase() as f32 - 0.5) * 2.0 * scale;
                draw_circle(sx + lean, sy - 8. * scale, 3. * scale, Color::new(0.98, 0.78, 0.1, 1.0));
                draw_circle(sx + lean, sy - 8. * scale, 1.4 * scale, Color::new(0.35, 0.2, 0.08, 1.0));
            }
        }

        // spring tulips open beside the house door
        if world.season() == Season::Spring {
            for i in 0..4 {
                let (px, py) = (HOUSE.0 as f32 - 2.4 + i as f32 * 0.4, HOUSE.1 as f32 + 1.2 + (i % 2) as f32 * 0.12);
                let (sx, sy) = (px * ts - cam_x, py * ts + hud_h - cam_y);
                let sway = (get_time() as f32 * 1.5 + i as f32).sin() * 0.4 * scale;
                draw_rectangle(sx - 0.5 * scale, sy - 3. * scale, scale, 3. * scale, Color::new(0.25, 0.55, 0.2, 1.0));
                let col = [Color::new(0.95, 0.25, 0.3, 1.0), Color::new(0.98, 0.85, 0.2, 1.0), Color::new(0.9, 0.4, 0.85, 1.0), Color::new(0.97, 0.6, 0.2, 1.0)][i];
                draw_ellipse(sx + sway, sy - 4. * scale, 1.5 * scale, 2. * scale, 0.0, col);
            }
        }

        // fishing contest day: bunting is strung from the dock to the pond bank, flags rippling
        if world.fishing_festival_today() {
            let (x0, x1) = ((POND.0 as f32) * ts - cam_x, (DOCK.0 as f32 + 1.0) * ts - cam_x);
            let y0 = (DOCK.1 as f32 - 0.3) * ts + hud_h - cam_y;
            let cols = [Color::new(0.9, 0.2, 0.2, 1.0), Color::new(0.95, 0.85, 0.2, 1.0), Color::new(0.2, 0.6, 0.9, 1.0), Color::new(0.3, 0.75, 0.3, 1.0)];
            for i in 0..12 {
                let u = i as f32 / 11.0;
                let (fx, fy) = (x0 + (x1 - x0) * u, y0 + (u * std::f32::consts::PI).sin() * 0.5 * ts);
                let flap = (get_time() as f32 * 3.0 + i as f32).sin() * 0.6 * scale;
                draw_triangle(vec2(fx - 2. * scale, fy), vec2(fx + 2. * scale, fy), vec2(fx + flap, fy + 4. * scale), cols[i % 4]);
            }
        }

        // puddles gleam on the ground while it rains
        if world.raining_now() {
            for i in 0..14 {
                let (tx, ty) = (hash(i, 61) as usize % MAP_W, hash(i, 67) as usize % MAP_H);
                if world.tile(tx, ty) != Tile::Grass { continue; }
                let (px, py) = ((tx as f32 + 0.5) * ts - cam_x, (ty as f32 + 0.7) * ts + hud_h - cam_y);
                draw_ellipse(px, py, 0.3 * ts, 0.11 * ts, 0.0, Color::new(0.55, 0.7, 0.9, 0.4));
                draw_ellipse(px - 0.08 * ts, py - 0.02 * ts, 0.1 * ts, 0.03 * ts, 0.0, Color::new(0.9, 0.95, 1.0, 0.45));
            }
        }

        // rain splashes: tiny rings pop up on random ground tiles and fade
        if world.raining_now() {
            let t = get_time() as f32;
            let n = if world.storm_now() { 40 } else { 18 };
            for i in 0..n {
                let slot = (t * 3.0) as usize + i * 7;
                let age = (t * 3.0).fract();
                let h = hash(slot, i + 91);
                let (x, y) = (h as f32 % screen_width(), wy + (h >> 12) as f32 % wh);
                draw_circle_lines(x, y, (1.0 + age * 3.0) * scale / 2.0, 1.0, Color::new(0.8, 0.9, 1.0, 0.5 * (1.0 - age)));
            }
        }
        // snow settles on the roofs in winter
        if world.season() == Season::Winter {
            for (tx, ty) in [HOUSE, Building::Coop.site(), Building::Market.site()] {
                let (px, py) = (tx as f32 * ts - cam_x, ty as f32 * ts + hud_h - cam_y);
                draw_rectangle(px + 2.0 * scale, py + 1.0 * scale, 12.0 * scale, 2.0 * scale, Color::new(0.97, 0.98, 1.0, 0.9));
                // icicles hang from the snow on a few spots, longer on colder (snowy) days
                let len = if world.weather == Weather::Snow { 3.0 } else { 2.0 };
                for k in 0..4 {
                    let ix = px + (3.0 + k as f32 * 3.0) * scale;
                    draw_rectangle(ix, py + 3.0 * scale, scale, (len - (k % 2) as f32) * scale, Color::new(0.75, 0.9, 1.0, 0.85));
                }
            }
        }
        // heat wave: a hazy yellow veil with shimmering bands
        if world.heat_wave() && p_day_ok(world.phase()) {
            draw_rectangle(0., wy, screen_width(), wh, Color::new(1.0, 0.85, 0.3, 0.10));
            for i in 0..6 {
                let y = wy + wh * (0.55 + 0.07 * i as f32) + (get_time() as f32 * 1.5 + i as f32).sin() * 3.0;
                draw_rectangle(0., y, screen_width(), 2.0, Color::new(1.0, 0.95, 0.6, 0.12));
            }
        }
        // harvest festival: confetti drifts down all day
        if world.festival_today() {
            let t = get_time() as f32;
            for i in 0..60u32 {
                let h = hash(i as usize, 11);
                let x = (h % 1000) as f32 / 1000.0 * screen_width() + (t * 0.7 + i as f32).sin() * 12.0;
                let y = wy + ((t * (20.0 + (h % 30) as f32) + (h >> 8) as f32 % wh) % wh);
                let c = [Color::new(1.0, 0.4, 0.4, 0.9), Color::new(1.0, 0.85, 0.3, 0.9), Color::new(0.4, 0.8, 1.0, 0.9), Color::new(0.5, 1.0, 0.5, 0.9)][(h >> 4) as usize % 4];
                draw_rectangle(x, y, 3.0, 5.0, c);
            }
        }
        let p = world.phase() as f32;
        // a rainbow arches over the field when the sun returns after rain
        if world.raining_now() { last_rain = world.time; }
        {
            let since = (world.time - last_rain) as f32;
            if world.weather == Weather::Sunny && since < DAY as f32 * 0.3 && world.season() != Season::Winter && darkness(world.phase()) < 0.2 {
                let fade = (1.0 - since / (DAY as f32 * 0.3)).min(1.0) * 0.35;
                let (cx, cy) = (screen_width() * 0.62, wy + wh * 0.7);
                let bands = [(1.0, 0.2, 0.2), (1.0, 0.6, 0.1), (1.0, 0.95, 0.2), (0.3, 0.8, 0.3), (0.3, 0.5, 1.0), (0.6, 0.3, 0.9)];
                for (k, (r, g, b)) in bands.iter().enumerate() {
                    let rad = (180.0 - k as f32 * 6.0) * scale;
                    let c = Color::new(*r, *g, *b, fade);
                    let mut prev = (cx - rad, cy);
                    for j in 1..=24 {
                        let ang = std::f32::consts::PI * (1.0 - j as f32 / 24.0);
                        let pt = (cx + rad * ang.cos(), cy - rad * ang.sin() * 0.8);
                        draw_line(prev.0, prev.1, pt.0, pt.1, 1.6 * scale, c);
                        prev = pt;
                    }
                }
            }
        }

        // slanting sunbeams fall through the morning haze on clear spring to autumn days
        {
            let beam = (1.0 - (p - 0.33).abs() / 0.09).max(0.0);
            if beam > 0.0 && world.weather == Weather::Sunny && world.season() != Season::Winter {
                let t = get_time() as f32;
                for i in 0..4 {
                    let x0 = screen_width() * (0.12 + i as f32 * 0.24) + (t * 0.3 + i as f32).sin() * 12.0;
                    let a = (0.05 + 0.02 * (t * 0.5 + i as f32 * 2.0).sin()) * beam;
                    let w = 34.0 * scale;
                    let (x1, y1) = (x0 + wh * 0.35, wy + wh);
                    draw_triangle(vec2(x0, wy), vec2(x0 + w, wy), vec2(x1 + w * 0.6, y1), Color::new(1.0, 0.95, 0.7, a));
                    draw_triangle(vec2(x0, wy), vec2(x1 + w * 0.6, y1), vec2(x1, y1), Color::new(1.0, 0.95, 0.7, a));
                }
            }
        }

        // warm light at dawn and dusk
        let warm = (1.0 - (p - 0.22).abs() / 0.07).max(0.0) + (1.0 - (p - 0.78).abs() / 0.07).max(0.0);
        if warm > 0.0 { draw_rectangle(0., wy, screen_width(), wh, Color::new(1.0, 0.55, 0.2, 0.2 * warm)); }

        // low mist hangs over the ground at dawn on cool or damp mornings
        {
            let mist = (1.0 - (p - 0.28).abs() / 0.1).max(0.0);
            if mist > 0.0 && (world.weather != Weather::Sunny || matches!(world.season(), Season::Autumn | Season::Winter)) {
                let t = get_time() as f32;
                for i in 0..6 {
                    let y = wy + wh * (0.45 + i as f32 * 0.09);
                    let off = (t * 6.0 + i as f32 * 140.0) % (screen_width() + 300.0) - 150.0;
                    draw_ellipse(off, y, 260.0, 18.0 * scale, 0.0, Color::new(0.92, 0.94, 1.0, 0.10 * mist));
                }
            }
        }

        // night overlay over the world only
        let dark = darkness(world.phase()) + if world.storm_now() { 0.2 } else { 0.0 };
        draw_rectangle(0., hud_h, screen_width(), screen_height() - hud_h, Color::new(0.02, 0.03, 0.12, dark));

        // with a lantern built the farmer carries a warm glow through the night
        if dark > 0.15 && world.has(Building::Lantern) && !sleeping_inside {
            let (gx, gy) = (world.agent.x * ts - cam_x, world.agent.y * ts + hud_h - cam_y - 0.4 * ts);
            for i in 0..5 { draw_circle(gx, gy, (2.6 - i as f32 * 0.45) * ts, Color::new(1.0, 0.8, 0.4, dark * 0.09)); }
        }

        // storms: now and then lightning lights up the whole view
        if world.storm_now() {
            let (slot, f) = ((get_time() / 4.0) as usize, (get_time() as f32 / 4.0).fract());
            if hash(slot, 7).is_multiple_of(3) && f < 0.1 { draw_rectangle(0., wy, screen_width(), wh, Color::new(0.95, 0.95, 1.0, 0.45 * (1.0 - f * 10.0))); }
        }

        // stars twinkle and a moon rides the night sky on clear nights
        if dark > 0.3 && !world.raining_now() && world.weather != Weather::Snow {
            let t = get_time() as f32;
            let fade = ((dark - 0.3) * 3.0).min(1.0);
            for i in 0..40 {
                let h = hash(i, 55);
                let (x, y) = ((h % 1000) as f32 / 1000.0 * screen_width(), wy + ((h >> 10) % 1000) as f32 / 1000.0 * wh * 0.4);
                let tw = ((t * 1.5 + i as f32).sin() * 0.5 + 0.5) * 0.6 + 0.3;
                draw_rectangle(x, y, scale.max(2.0) * 0.6, scale.max(2.0) * 0.6, Color::new(1.0, 1.0, 0.9, tw * fade));
            }
            // now and then a shooting star streaks across the sky
            let (slot, f) = ((t / 6.0) as usize, (t / 6.0).fract());
            if hash(slot, 91).is_multiple_of(4) && f < 0.12 {
                let h = hash(slot, 92);
                let (sx, sy) = ((h % 700) as f32 / 1000.0 * screen_width() + 0.2 * screen_width() * f * 8.0, wy + ((h >> 8) % 300) as f32 / 1000.0 * wh + 90.0 * f * 8.0);
                for k in 0..6 { draw_rectangle(sx - k as f32 * 7.0, sy - k as f32 * 3.5, 3.0, 3.0, Color::new(1.0, 1.0, 0.9, (1.0 - k as f32 / 6.0) * (1.0 - f / 0.12) * fade)); }
            }
            let mx = screen_width() * (0.15 + 0.7 * ((world.phase() as f32 + 0.2) % 1.0 / 0.4).min(1.0));
            draw_circle(mx, wy + wh * 0.12, 5.0 * scale, Color::new(0.95, 0.95, 0.8, 0.85 * fade));
            draw_circle(mx + 2.0 * scale, wy + wh * 0.12 - scale, 4.5 * scale, Color::new(0.02, 0.03, 0.12, 0.9 * fade));
        }

        // autumn leaves drift down on the wind
        if world.season() == Season::Autumn && !world.raining_now() {
            let t = get_time() as f32;
            for i in 0..24 {
                let h = hash(i, 123) as f32;
                let y = wy + (t * (18.0 + h % 13.0) + h) % wh;
                let x = (h * 0.31 + t * 14.0 + (t * 1.7 + h).sin() * 14.0).rem_euclid(screen_width());
                let c = if i % 3 == 0 { Color::new(0.8, 0.3, 0.1, 0.9) } else { Color::new(0.9, 0.6, 0.15, 0.9) };
                draw_rectangle(x, y, 1.5 * scale, 1.0 * scale, c);
            }
        }

        // spring petals drift on the breeze, summer butterflies flutter over the field by day
        if dark < 0.2 && !world.raining_now() {
            let t = get_time() as f32;
            match world.season() {
                Season::Spring => for i in 0..20 {
                    let h = hash(i, 211) as f32;
                    let y = wy + (t * (14.0 + h % 9.0) + h) % wh;
                    let x = (h * 0.29 + t * 20.0 + (t * 1.3 + h).sin() * 10.0).rem_euclid(screen_width());
                    draw_rectangle(x, y, 1.2 * scale, 1.2 * scale, Color::new(1.0, 0.75, 0.85, 0.9));
                },
                Season::Summer => for i in 0..5 {
                    let h = hash(i, 307) as f32;
                    let x = (FIELD_ANCHOR.0 * ts - cam_x) + ((t * 0.4 + h).sin() * 4.0 + (h % 5.0) - 2.0) * ts;
                    let y = (FIELD_ANCHOR.1 * ts + hud_h - cam_y) + ((t * 0.6 + h * 0.7).cos() * 2.5) * ts + (t * 7.0 + h).sin() * 2.0 * scale;
                    let wing = if (t * 9.0 + h) % 2.0 < 1.0 { 1.6 } else { 0.8 } * scale;
                    draw_rectangle(x - wing, y, wing, scale, Color::new(1.0, 0.85, 0.3, 0.95));
                    draw_rectangle(x, y, wing, scale, Color::new(1.0, 0.85, 0.3, 0.95));
                },
                _ => {}
            }
        }

        // ripples spread over the pond; rain makes many, a calm day a few
        {
            let t = get_time() as f32;
            let n = if world.raining_now() { 7 } else { 3 };
            let (px0, py0, pw, ph) = POND;
            for i in 0..n {
                let h = hash(i, 419) as f32;
                let age = (t * 0.5 + h * 0.13).fract();
                let cx = (px0 as f32 + (h % 100.0) / 100.0 * pw as f32) * ts - cam_x;
                let cy = (py0 as f32 + (h * 0.7 % 100.0) / 100.0 * ph as f32) * ts + hud_h - cam_y;
                if world.season() == Season::Winter { break; } // frozen
                draw_circle_lines(cx, cy, age * 0.45 * ts, scale * 0.6, Color::new(0.85, 0.95, 1.0, 0.7 * (1.0 - age)));
            }
        }

        // lily pads float on the pond from spring to autumn; now and then a fish leaps
        if world.season() != Season::Winter {
            let t = get_time() as f32;
            let (px0, py0, pw, ph) = POND;
            let at = |fx: f32, fy: f32| ((px0 as f32 + fx * pw as f32) * ts - cam_x, (py0 as f32 + fy * ph as f32) * ts + hud_h - cam_y);
            for i in 0..5 {
                let h = hash(i, 733) as f32;
                let (cx, cy) = at((h % 90.0) / 100.0 + 0.05, (h * 0.37 % 80.0) / 100.0 + 0.1);
                let bob = (t * 0.8 + h).sin() * 0.4 * scale;
                draw_ellipse(cx, cy + bob, 0.16 * ts, 0.09 * ts, 0.0, Color::new(0.2, 0.55, 0.25, 0.95));
                if i % 2 == 0 && world.season() == Season::Summer { draw_circle(cx + 0.04 * ts, cy + bob - scale, scale * 1.2, Color::new(1.0, 0.7, 0.8, 1.0)); }
            }
            let leap = (t / 9.0).fract() * 9.0 / 0.9; // 0..1 during the first 0.9 s of every 9 s cycle
            if leap < 1.0 && dark < 0.5 {
                let cyc = (t / 9.0) as u32;
                let h = hash(cyc as usize, 911) as f32;
                let (cx, cy) = at((h % 70.0) / 100.0 + 0.15, (h * 0.31 % 60.0) / 100.0 + 0.2);
                let rise = (leap * std::f32::consts::PI).sin();
                draw_ellipse(cx + (leap - 0.5) * 0.5 * ts, cy - rise * 0.5 * ts, 0.1 * ts, 0.045 * ts, 0.0, Color::new(0.8, 0.85, 0.9, 1.0));
                if !(0.15..=0.85).contains(&leap) { draw_circle_lines(cx + (leap - 0.5) * 0.5 * ts, cy, 0.18 * ts, scale * 0.6, Color::new(0.85, 0.95, 1.0, 0.8)); }
            }
        }

        // dark fish shadows glide slowly under the pond surface by day (not under winter ice)
        if world.season() != Season::Winter && dark < 0.4 {
            let t = get_time() as f32;
            let (px0, py0, pw, ph) = POND;
            for i in 0..3 {
                let h = hash(i, 389) as f32;
                let u = (t * (0.03 + i as f32 * 0.01) + h * 0.01).fract(); // 0..1 across the pond
                let cx = (px0 as f32 + (0.1 + 0.8 * u) * pw as f32) * ts - cam_x;
                let cy = (py0 as f32 + (0.25 + (h % 50.0) / 100.0 + (t * 0.5 + h).sin() * 0.04) * ph as f32) * ts + hud_h - cam_y;
                draw_ellipse(cx, cy, 0.14 * ts, 0.05 * ts, 0.0, Color::new(0.02, 0.1, 0.2, 0.28));
                draw_triangle(vec2(cx - 0.12 * ts, cy), vec2(cx - 0.2 * ts, cy - 0.04 * ts), vec2(cx - 0.2 * ts, cy + 0.04 * ts), Color::new(0.02, 0.1, 0.2, 0.28));
            }
        }

        // on clear nights the moon glitters in short silver dashes on the open water
        if dark > 0.3 && world.weather == Weather::Sunny && world.season() != Season::Winter {
            let t = get_time() as f32;
            let fade = ((dark - 0.3) * 3.0).min(1.0);
            let (px0, py0, pw, ph) = POND;
            for i in 0..9 {
                let h = hash(i, 617) as f32;
                let tw = ((t * 1.3 + h).sin() * 0.5 + 0.5).powi(3);
                let cx = (px0 as f32 + (h % 90.0) / 100.0 * pw as f32 + 0.05 * pw as f32) * ts - cam_x;
                let cy = (py0 as f32 + (h * 0.43 % 80.0) / 100.0 * ph as f32 + 0.1 * ph as f32) * ts + hud_h - cam_y;
                draw_rectangle(cx, cy, scale * 3.0, scale * 0.7, Color::new(0.9, 0.95, 1.0, 0.7 * tw * fade));
            }
        }

        // a few birds cross the sky on clear days
        if dark < 0.2 && world.weather == Weather::Sunny {
            let t = get_time() as f32;
            for i in 0..3 {
                let h = hash(i, 523) as f32;
                let x = (t * (30.0 + h % 17.0) + h * 3.0) % (screen_width() + 80.0) - 40.0;
                let y = hud_h + 30.0 + (h % 60.0) + (t * 0.8 + h).sin() * 6.0;
                let flap = (t * 8.0 + h).sin() * 2.5 * scale;
                let c = Color::new(0.1, 0.1, 0.12, 0.8);
                draw_line(x - 4.0 * scale, y + flap, x, y, scale * 0.7, c);
                draw_line(x, y, x + 4.0 * scale, y + flap, scale * 0.7, c);
            }
        }

        // bees circle the hive by day
        if world.has(Building::Beehive) && dark < 0.2 && world.season() != Season::Winter {
            let (bx0, by0) = Building::Beehive.site();
            let (cx, cy) = ((bx0 as f32 + 0.5) * ts - cam_x, (by0 as f32 + 0.4) * ts + hud_h - cam_y);
            let t = get_time() as f32;
            for i in 0..4 {
                let ph = t * (2.0 + i as f32 * 0.7) + i as f32 * 1.9;
                draw_rectangle(cx + ph.cos() * ts * 0.7, cy + (ph * 1.3).sin() * ts * 0.4, scale, scale, Color::new(0.1, 0.07, 0.05, 1.0));
            }
        }

        // in winter the farmer's breath puffs up in little clouds, now and then
        if world.season() == Season::Winter && !sleeping_inside {
            let t = get_time() as f32;
            for k in 0..3 {
                let age = (t * 0.8 + k as f32 / 3.0).fract();
                let (px, py) = (fx + ts * 0.55 + age * ts * 0.4, fy + ts * 0.25 - age * ts * 0.35);
                draw_circle(px, py, scale * (0.6 + age), Color::new(1.0, 1.0, 1.0, 0.45 * (1.0 - age)));
            }
        }
        // dew sparkles on the grass in the cool light of early morning
        if (0.2..0.4).contains(&world.phase()) && world.weather == Weather::Sunny && world.season() != Season::Winter {
            let t = get_time() as f32;
            for i in 0..18 {
                let h = hash(i, 53) as f32;
                let blink = ((t * 1.5 + h).sin() * 0.5 + 0.5).powi(6);
                let (x, y) = (h.rem_euclid(screen_width()), wy + (h * 0.61).rem_euclid(wh));
                draw_rectangle(x, y, scale * 0.8, scale * 0.8, Color::new(1.0, 1.0, 0.9, 0.8 * blink));
            }
        }
        // until a scarecrow stands, two crows hop and peck around the field in the morning
        if world.day() >= CROW_DAY && !world.has(Building::Scarecrow) && (0.22..0.5).contains(&world.phase()) && !world.raining_now() {
            let t = get_time() as f32;
            let ink = Color::new(0.07, 0.07, 0.1, 1.0);
            for i in 0..2 {
                let h = hash(i, 271) as f32;
                let hop = (t * 1.6 + h).sin().max(0.0) * 0.12; // little hops between pecks
                let (gx, gy) = (FIELD_ANCHOR.0 + (h % 5.0) - 2.0 + (t * 0.15 + h).sin() * 0.8, FIELD_ANCHOR.1 + (h * 0.3 % 3.0) - 1.0);
                let (cx, cy) = (gx * ts - cam_x, gy * ts + hud_h - cam_y - hop * ts);
                draw_ellipse(cx, cy, 0.14 * ts, 0.09 * ts, 0.0, ink);
                draw_circle(cx + 0.12 * ts, cy - 0.06 * ts, 0.06 * ts, ink);
                draw_rectangle(cx + 0.17 * ts, cy - 0.06 * ts, 0.07 * ts, scale * 0.8, Color::new(0.9, 0.7, 0.2, 1.0));
            }
        }
        // yellow pollen motes rise from the flower beds on warm, dry days
        if world.agent.beds > 0 && dark < 0.2 && matches!(world.season(), Season::Spring | Season::Summer) && !world.raining_now() {
            let t = get_time() as f32;
            for i in 0..world.agent.beds.min(8) {
                let (bx, by) = bed_site(i);
                let age = (t * 0.3 + hash(i as usize, 41) as f32 * 0.07).fract();
                let (px, py) = ((bx as f32 + 0.5 + (age * 7.0 + i as f32).sin() * 0.25) * ts - cam_x, (by as f32 + 0.4 - age * 0.9) * ts + hud_h - cam_y);
                draw_rectangle(px, py, scale, scale, Color::new(1.0, 0.9, 0.3, 0.8 * (1.0 - age)));
            }
        }
        // on trader days a little covered cart stands beside the market stall
        if world.trader_today() && world.has(Building::Market) && !world.is_night() {
            let (mx, my) = Building::Market.site();
            let (cx0, cy0) = ((mx as f32 + 1.2) * ts - cam_x, (my as f32 + 0.4) * ts + hud_h - cam_y);
            draw_rectangle(cx0, cy0, ts * 0.9, ts * 0.35, Color::new(0.45, 0.28, 0.12, 1.0));
            draw_rectangle(cx0 + ts * 0.05, cy0 - ts * 0.3, ts * 0.8, ts * 0.3, Color::new(0.9, 0.85, 0.7, 1.0));
            draw_circle(cx0 + ts * 0.2, cy0 + ts * 0.38, ts * 0.12, Color::new(0.2, 0.12, 0.05, 1.0));
            draw_circle(cx0 + ts * 0.7, cy0 + ts * 0.38, ts * 0.12, Color::new(0.2, 0.12, 0.05, 1.0));
        }
        // bats flutter across the sky at dusk and dawn on mild evenings
        let ph = world.phase();
        if ((0.76..0.88).contains(&ph) || (0.12..0.22).contains(&ph)) && world.season() != Season::Winter && !world.raining_now() {
            let t = get_time() as f32;
            for i in 0..3 {
                let h = hash(i, 29) as f32;
                let x = (t * (30.0 + h % 20.0) + h * 7.0).rem_euclid(screen_width() + 40.0) - 20.0;
                let y = wy + wh * 0.25 + (h % 50.0) + (t * 3.0 + h).sin() * 14.0;
                let flap = (t * 14.0 + h).sin() * 2.0 * scale / 2.0;
                let c = Color::new(0.08, 0.06, 0.12, 0.9);
                draw_circle(x, y, scale * 0.8, c);
                draw_triangle(vec2(x - 1.0, y), vec2(x - 5.0 * scale / 2.0, y - flap), vec2(x - 2.0, y + 2.0), c);
                draw_triangle(vec2(x + 1.0, y), vec2(x + 5.0 * scale / 2.0, y - flap), vec2(x + 2.0, y + 2.0), c);
            }
        }
        // an owl perches on the market roof on calm nights and blinks now and then
        if dark > 0.4 && !world.raining_now() && world.has(Building::Market) {
            let (mx, my) = Building::Market.site();
            let (ox, oy) = ((mx as f32 + 0.55) * ts - cam_x, (my as f32 + 0.02) * ts + hud_h - cam_y);
            let t = get_time() as f32;
            let blink = (t * 0.4).fract() < 0.04;
            draw_rectangle(ox, oy - 3.0 * scale, 3.0 * scale, 4.0 * scale, Color::new(0.45, 0.35, 0.25, 1.0));
            draw_rectangle(ox, oy - 4.0 * scale, scale, scale, Color::new(0.45, 0.35, 0.25, 1.0));
            draw_rectangle(ox + 2.0 * scale, oy - 4.0 * scale, scale, scale, Color::new(0.45, 0.35, 0.25, 1.0));
            if !blink {
                draw_rectangle(ox, oy - 3.0 * scale, scale, scale, Color::new(1.0, 0.9, 0.3, 1.0));
                draw_rectangle(ox + 2.0 * scale, oy - 3.0 * scale, scale, scale, Color::new(1.0, 0.9, 0.3, 1.0));
            }
        }
        // a moth circles the lantern flame at night
        if dark > 0.3 && world.has(Building::Lantern) && !world.raining_now() {
            let t = get_time() as f32;
            let (lx, ly) = Building::Lantern.site();
            let (cx, cy) = ((lx as f32 + 0.5) * ts - cam_x, (ly as f32 + 0.3) * ts + hud_h - cam_y);
            let a = t * 2.6;
            let r = ts * (0.35 + 0.1 * (t * 0.7).sin());
            let (mx, my) = (cx + a.cos() * r, cy + a.sin() * r * 0.6);
            let flap = (t * 30.0).sin().abs() * scale;
            let c = Color::new(0.9, 0.85, 0.7, 0.9);
            draw_rectangle(mx - scale * 0.5, my - scale * 0.5, scale, scale, c);
            draw_rectangle(mx - scale * 1.5, my - flap, scale, scale, c);
            draw_rectangle(mx + scale * 0.5, my - flap, scale, scale, c);
        }
        // frogs sit on the pond bank on warm rainy days and hop now and then
        if world.weather == Weather::Rain && matches!(world.season(), Season::Spring | Season::Summer) {
            let t = get_time() as f32;
            let (px0, py0, _, ph) = POND;
            for i in 0..3 {
                let h = hash(i, 517) as f32;
                let hop = ((t * 0.5 + h).fract() * 3.0).min(1.0);
                let up = (hop * std::f32::consts::PI).sin() * 0.25 * ts * if hop < 1.0 { 1.0 } else { 0.0 };
                let x = (px0 as f32 + 0.4 + (h % 5.0)) * ts - cam_x;
                let y = (py0 + ph) as f32 * ts + hud_h - cam_y - scale - up;
                let g = Color::new(0.25, 0.65, 0.25, 1.0);
                draw_rectangle(x, y, scale * 3.0, scale * 2.0, g);
                draw_rectangle(x, y - scale, scale, scale, g);
                draw_rectangle(x + scale * 2.0, y - scale, scale, scale, g);
            }
        }
        // sun glints sparkle on the snow on clear winter days
        if world.season() == Season::Winter && world.weather == Weather::Sunny && dark < 0.3 {
            let t = get_time() as f32;
            for i in 0..16 {
                let h = hash(i, 613) as f32;
                let tw = ((t * 1.5 + h).sin() * 0.5 + 0.5).powi(6);
                let x = (h * 0.37).rem_euclid(screen_width());
                let y = wy + (h * 0.21).rem_euclid(wh);
                draw_rectangle(x, y, scale, scale, Color::new(1.0, 1.0, 1.0, 0.9 * tw));
            }
        }
        // windfall: a few apples lie in the grass under every bearing apple tree in autumn
        if world.season() == Season::Autumn {
            for i in 0..12u32 {
                let (ox, oy) = orchard_site(i);
                if !matches!(world.tile(ox, oy), Tile::Apple { .. }) { continue; }
                let h = hash(ox, oy);
                for k in 0..2u32 {
                    let hk = h.wrapping_add(k * 7919);
                    let x = (ox as f32 + 0.15 + (hk % 7) as f32 / 10.0) * ts - cam_x;
                    let y = (oy as f32 + 0.8 + (hk / 7 % 2) as f32 / 10.0) * ts + hud_h - cam_y;
                    draw_circle(x, y, scale * 1.1, Color::new(0.8, 0.15, 0.1, 1.0));
                    draw_rectangle(x - scale * 0.2, y - scale * 1.6, scale * 0.4, scale * 0.6, Color::new(0.3, 0.2, 0.1, 1.0));
                }
            }
        }
        // wind streaks sweep across the screen during storms
        if world.storm_now() {
            let t = get_time() as f32;
            for i in 0..10 {
                let h = hash(i, 271) as f32;
                let x = ((t * 420.0 + h * 13.0) % (screen_width() + 160.0)) - 80.0;
                let y = wy + (h * 0.173 + (t * 0.5 + h).sin() * 6.0).rem_euclid(wh);
                draw_line(x, y, x + 36.0 * scale / 2.0, y - 2.0, scale * 0.5, Color::new(1.0, 1.0, 1.0, 0.18));
            }
        }
        // a small bird perches on the scarecrow's arm on calm days once it stands
        if world.has(Building::Scarecrow) && !world.raining_now() && dark < 0.4 && (get_time() / 20.0).fract() < 0.6 {
            let (sx, sy) = Building::Scarecrow.site();
            let hop = if (get_time() * 0.7).fract() < 0.05 { scale } else { 0.0 };
            let (bx, by) = ((sx as f32 + 0.12) * ts - cam_x, (sy as f32 + 0.3) * ts + hud_h - cam_y - hop);
            draw_rectangle(bx, by, scale * 2.0, scale * 1.5, Color::new(0.55, 0.4, 0.3, 1.0));
            draw_rectangle(bx - scale, by - scale * 0.5, scale * 1.2, scale, Color::new(0.55, 0.4, 0.3, 1.0));
            draw_rectangle(bx - scale * 1.4, by - scale * 0.2, scale * 0.5, scale * 0.4, Color::new(0.95, 0.7, 0.2, 1.0));
        }
        // red-capped mushrooms sprout beside the trees on damp autumn grass
        if world.season() == Season::Autumn && world.weather != Weather::Sunny {
            let (c0, c1) = (((cam_x / ts) as usize).saturating_sub(1), ((cam_x + screen_width()) / ts) as usize + 1);
            let (r0, r1) = (((cam_y / ts) as usize).saturating_sub(1), ((cam_y + wh) / ts) as usize + 1);
            for ty in r0..r1.min(MAP_H) {
                for tx in c0..c1.min(MAP_W) {
                    if world.tile(tx, ty) != Tile::Tree || !hash(tx, ty).is_multiple_of(3) { continue; }
                    let (x, y) = ((tx as f32 + 0.75) * ts - cam_x, (ty as f32 + 0.95) * ts + hud_h - cam_y);
                    draw_rectangle(x, y - scale, scale, scale, Color::new(0.9, 0.85, 0.75, 1.0));
                    draw_rectangle(x - scale * 0.5, y - scale * 2.0, scale * 2.0, scale, Color::new(0.85, 0.2, 0.15, 1.0));
                }
            }
        }
        // summer: dandelion fluff drifts on the breeze by day
        if world.season() == Season::Summer && dark < 0.3 && !world.raining_now() {
            let t = get_time() as f32;
            for i in 0..8 {
                let h = hash(i, 313) as f32;
                let x = ((t * 18.0 + h * 7.0) % (screen_width() + 40.0)) - 20.0;
                let y = wy + (h * 0.11 + (t * 0.8 + h).sin() * 8.0 + t * 3.0).rem_euclid(wh);
                draw_circle(x, y, scale * 0.6, Color::new(1.0, 1.0, 0.95, 0.7));
                draw_line(x, y, x - scale * 1.5, y + scale, scale * 0.3, Color::new(1.0, 1.0, 1.0, 0.3));
            }
        }
        // winter: the farmer's breath puffs rise and fade in the cold
        if world.season() == Season::Winter && !matches!(world.agent.task, Some(Task { act: Act::Sleep, .. })) {
            let t = get_time() as f32;
            for k in 0..3 {
                let age = (t * 0.7 + k as f32 / 3.0).fract();
                let (bx, by) = (world.agent.x * ts - cam_x + ts * 0.25 + age * 6.0 * scale, world.agent.y * ts - ts * 0.55 + hud_h - cam_y - age * 8.0 * scale);
                draw_circle(bx, by, scale * (0.8 + age * 1.6), Color::new(1.0, 1.0, 1.0, 0.35 * (1.0 - age)));
            }
        }
        // dusk: a few bats flit across the sky on warm evenings
        if dark > 0.2 && dark < 0.7 && matches!(world.season(), Season::Summer | Season::Autumn) && world.weather == Weather::Sunny {
            let t = get_time() as f32;
            for i in 0..4 {
                let h = hash(i, 419) as f32;
                let x = ((t * 55.0 + h * 11.0) % (screen_width() + 80.0)) - 40.0;
                let y = wy + wh * 0.25 + (t * 3.0 + h).sin() * 14.0 + (h % 40.0);
                let flap = if (t * 14.0 + h).sin() > 0.0 { scale } else { -scale };
                let c = Color::new(0.08, 0.06, 0.1, 0.9);
                draw_rectangle(x - scale * 0.5, y, scale, scale, c);
                draw_line(x, y, x - scale * 2.5, y - flap, scale * 0.7, c);
                draw_line(x, y, x + scale * 2.5, y - flap, scale * 0.7, c);
            }
        }
        // autumn: a V of geese crosses the sky now and then by day
        if world.season() == Season::Autumn && dark < 0.3 && world.weather == Weather::Sunny {
            let t = get_time() as f32;
            let cyc = (t / 45.0).fract();
            if cyc < 0.5 {
                let hx = cyc * 2.0 * (screen_width() + 200.0) - 100.0;
                for i in 0..7i32 {
                    let k = (i + 1) / 2;
                    let side = if i % 2 == 0 { 1.0 } else { -1.0 };
                    let (x, y) = (hx - k as f32 * 9.0 * scale, wy + wh * 0.18 + k as f32 * 4.0 * scale * side);
                    let flap = if (t * 6.0 + i as f32).sin() > 0.0 { scale } else { -scale * 0.5 };
                    let c = Color::new(0.25, 0.22, 0.2, 0.85);
                    draw_line(x, y, x - scale * 2.0, y - flap, scale * 0.6, c);
                    draw_line(x, y, x - scale * 2.0, y + flap, scale * 0.6, c);
                }
            }
        }
        // an owl sits on the house roof on clear nights and blinks now and then
        if dark > 0.6 && world.weather == Weather::Sunny {
            let (ox, oy) = ((HOUSE.0 as f32 + 0.15) * ts - cam_x, HOUSE.1 as f32 * ts + hud_h - cam_y + scale * 1.5);
            let body = Color::new(0.45, 0.33, 0.22, 1.0);
            draw_rectangle(ox, oy, scale * 3.0, scale * 4.0, body);
            draw_rectangle(ox + scale * 0.4, oy + scale * 0.7, scale * 2.2, scale * 1.0, Color::new(0.8, 0.7, 0.5, 1.0));
            let blink = (get_time() * 0.5).fract() < 0.06;
            let eye = Color::new(1.0, 0.9, 0.3, 1.0);
            if !blink {
                draw_rectangle(ox + scale * 0.5, oy + scale * 0.9, scale * 0.8, scale * 0.8, eye);
                draw_rectangle(ox + scale * 1.8, oy + scale * 0.9, scale * 0.8, scale * 0.8, eye);
            }
        }
        // fireflies drift over the grass on warm nights
        if dark > 0.25 && matches!(world.season(), Season::Spring | Season::Summer) && world.weather != Weather::Rain {
            let t = get_time() as f32;
            for i in 0..14 {
                let h = hash(i, 91) as f32;
                let x = (h * 0.013 + (t * 0.15 + h).sin() * 40.0).rem_euclid(screen_width());
                let y = wy + (h * 0.007 + (t * 0.11 + h * 0.3).cos() * 30.0).rem_euclid(wh);
                let blink = ((t * 2.0 + h).sin() * 0.5 + 0.5).powi(2);
                draw_circle(x, y, 1.5 * scale / 2.0, Color::new(0.9, 1.0, 0.4, 0.8 * blink));
            }
        }

        // warm glow around the lantern and the house at night
        if dark > 0.05 {
            // lit windows (the sprite's window panes sit at columns 3-4 and 10-11, rows 10-11)
            let (hx, hy) = (HOUSE.0 as f32 * ts - cam_x, HOUSE.1 as f32 * ts + hud_h - cam_y);
            for col in [3.0, 10.0] {
                draw_rectangle(hx + col * scale, hy + 10.0 * scale, 2.0 * scale, 2.0 * scale, Color::new(1.0, 0.85, 0.4, (dark * 2.0).min(0.9)));
            }
            let glow = |(gx, gy): (usize, usize), r: f32| {
                let (cx, cy) = ((gx as f32 + 0.5) * ts - cam_x, (gy as f32 + 0.5) * ts + hud_h - cam_y);
                for i in 0..5 { draw_circle(cx, cy, r * ts * (1.0 - i as f32 * 0.18), Color::new(1.0, 0.8, 0.4, dark * 0.12)); }
            };
            // the lantern flame flickers: a slightly breathing radius
            let tf = get_time() as f32;
            let flicker = 1.0 + (tf * 11.0).sin() * 0.025 + (tf * 23.0).sin() * 0.02;
            if world.has(Building::Lantern) { glow(Building::Lantern.site(), 3.5 * flicker); }
            glow(HOUSE, 2.0);
        }

        // intent bubble
        let intent = a.task.map(|t| t.act.label()).unwrap_or("Düşünüyor");
        let label = if sleeping_inside { "Zzz..." } else { intent };
        let (bx, by) = if sleeping_inside {
            ((HOUSE.0 as f32 + 0.5) * ts - cam_x, HOUSE.1 as f32 * ts + hud_h + 8. - cam_y)
        } else { (fx + ts * 0.5, fy) };
        let tw = measure_text(label, None, 18, 1.0).width;
        draw_rectangle(bx - tw / 2. - 4., by - 18., tw + 8., 18., Color::new(1., 1., 1., 0.85));
        draw_text(label, bx - tw / 2., by - 4., 18., BLACK);

        let active = [!paused && speed == 1., !paused && speed == 4., !paused && speed == 16., !paused && speed == 64., paused, show_diary, fullscreen];
        draw_hud(&world, speed, paused, active, ui);
        // a banner fades in and out over the world at the start of every day
        if banner.0 != world.day() { banner = (world.day(), get_time()); }
        let shown = (get_time() - banner.1) as f32;
        if shown < 3.0 && speed <= 4.0 {
            let alpha = (shown.min(3.0 - shown) * 2.0).clamp(0.0, 1.0);
            let text = format!("Yıl {}  Gün {} - {}", world.year(), world.day(), world.season().label());
            let size = if screen_width() >= 768.0 { 48.0 } else { 24.0 }; // only pre-warmed font sizes
            let dims = measure_text(&text, None, size as u16, 1.0);
            let (bx, by) = ((screen_width() - dims.width) / 2.0, hud_h + (screen_height() - hud_h) * 0.3);
            draw_text(&text, bx + 2.0, by + 2.0, size, Color::new(0.0, 0.0, 0.0, alpha * 0.6));
            draw_text(&text, bx, by, size, Color::new(1.0, 0.95, 0.75, alpha));
            // a new year also says how the last one went
            if let Some(sum) = &world.year_summary {
                let small = if screen_width() >= 768.0 { 24.0 } else { 16.0 };
                let d = measure_text(sum, None, small as u16, 1.0);
                let (sx, sy) = ((screen_width() - d.width) / 2.0, by + size * 0.9);
                draw_text(sum, sx + 1.0, sy + 1.0, small, Color::new(0.0, 0.0, 0.0, alpha * 0.6));
                draw_text(sum, sx, sy, small, Color::new(1.0, 0.95, 0.75, alpha));
            }
        }

        if show_diary {
            let (x, y, w, h) = (40., hud_h + 20., screen_width() - 80., screen_height() - hud_h - 40.);
            draw_rectangle(x, y, w, h, Color::from_rgba(245, 232, 200, 240));
            draw_rectangle_lines(x, y, w, h, 3., Color::from_rgba(120, 80, 50, 255));
            draw_text("Çiftçinin Günlüğü", x + 16., y + 30., 26., Color::from_rgba(90, 50, 30, 255));
            let lines = ((h - 60.) / 22.) as usize;
            let start = world.diary.len().saturating_sub(lines);
            if world.diary.is_empty() { draw_text("Henüz bir şey yazmadı. İlk günün sonunu bekle.", x + 16., y + 64., 18., DARKGRAY); }
            for (i, d) in world.diary[start..].iter().enumerate() {
                draw_text(d, x + 16., y + 64. + i as f32 * 22., 18., Color::from_rgba(60, 40, 30, 255));
            }
        }

        // Telemetry for offline review: daily stats row, event log, and a noon screenshot.
        if let Some(row) = world.report.take() {
            if platform::FILES { append(&stats_path, &row); }
            if feedback::available() && feedback::consent() == 1 { feedback::send(&row); }
        }
        if !world.new_events.is_empty() {
            let lines = std::mem::take(&mut world.new_events).join("
");
            if platform::FILES { append(&format!("{LOG_DIR}/events.log"), &lines); }
        }
        // screenshots need a disk; the web build has none
        if platform::FILES && !guest && world.phase() > 0.5 && world.day() != shot_day && !show_diary {
            shot_day = world.day();
            get_screen_data().export_png(&format!("{LOG_DIR}/shots/day_{:04}.png", shot_day));
            if shot_day > KEEP_SHOTS {
                let _ = std::fs::remove_file(format!("{LOG_DIR}/shots/day_{:04}.png", shot_day - KEEP_SHOTS));
            }
        }

        // first visit on the web: ask once whether anonymous daily summaries may be sent
        if feedback::available() && feedback::consent() == 0 {
            draw_rectangle(0., 0., screen_width(), screen_height(), Color::new(0., 0., 0., 0.75));
            let (cx, cy) = (screen_width() / 2., screen_height() / 2.);
            for (i, l) in ["Geliştirmeye yardım etmek ister misin?", "Her oyun günü sonunda anonim bir sayı satırı gönderilir", "(zaman dağılımı, tokluk, bayılma). Kişisel veri yok.", "", "[E] Evet, gönder      [H] Hayır"].iter().enumerate() {
                let w = measure_text(l, None, 28, 1.0).width;
                draw_text(l, cx - w / 2., cy - 60. + i as f32 * 34., 28., WHITE);
            }
            // a tap on the left half means yes, on the right half no
            let tap = is_mouse_button_pressed(MouseButton::Left).then(|| mouse_position().0 < cx);
            if is_key_pressed(KeyCode::E) || tap == Some(true) { feedback::set_consent(1); }
            if is_key_pressed(KeyCode::H) || tap == Some(false) { feedback::set_consent(2); }
        } else if welcome {
            draw_rectangle(0., 0., screen_width(), screen_height(), Color::new(0., 0., 0., 0.7));
            let size = if screen_width() >= 900. { 28. } else { 16. };
            let lines = ["Cozy Farm", "", "Bu çiftçi kendi kendine yaşar: eker, balık tutar, ev yapar.",
                "Sen sadece izle. Üst paneldeki puanlar neden o işi seçtiğini gösterir.", "",
                "1x-64x: hız    Durdur    Günlük: çiftçinin günlüğü", "Çiftlik her gün kendiliğinden kaydedilir.", "",
                "Başlamak için dokun ya da bir tuşa bas"];
            for (i, l) in lines.iter().enumerate() {
                let s = if i == 0 { size + 20. } else { size };
                let w = measure_text(l, None, s as u16, 1.0).width;
                draw_text(l, (screen_width() - w) / 2., screen_height() * 0.3 + i as f32 * size * 1.3, s, if i == 0 { GOLD } else { WHITE });
            }
        }
        next_frame().await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Atlas indices in main.rs must point at real sprites, and none may be left unused at the end.
    #[test]
    fn atlas_indices_match_the_sheet() {
        let sheet = sprites::sheet();
        assert_eq!(S_BARN, S_DECOR + DECOR.len());
        assert_eq!(sheet.len(), S_COW + 1, "the cow must be the last sprite");
        for i in [S_GRASS, S_POTATO, S_WATER + 1, S_HOUSE_UP + 2, S_PATH, S_DOG, S_APPLE_RIPE, S_WINDMILL_B] {
            assert!(i < sheet.len());
        }
    }

    /// Every tile kind has a minimap colour that is opaque.
    #[test]
    fn top_scores_match_a_stable_sort() {
        let v: Vec<(Act, f32)> = ALL_ACTS.iter().enumerate().map(|(i, &a)| (a, ((i * 7) % 5) as f32 * 0.1)).collect();
        let mut sorted: Vec<&(Act, f32)> = v.iter().collect();
        sorted.sort_by(|x, y| y.1.total_cmp(&x.1));
        let got: Vec<_> = top_scores(&v).iter().flatten().map(|e| e.0).collect();
        let want: Vec<_> = sorted.iter().take(4).map(|e| e.0).collect();
        assert_eq!(got, want);
        assert_eq!(top_scores(&v[..2]).iter().flatten().count(), 2);
    }

    #[test]
    fn minimap_colours_are_opaque() {
        for t in [Tile::Grass, Tile::Soil, Tile::Tree, Tile::Rock, Tile::Pond, Tile::Path, Tile::Fence, Tile::House, Tile::Apple { ripe: true }] {
            assert_eq!(minimap_color(t).a, 1.0);
        }
    }
}
