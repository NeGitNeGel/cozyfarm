//! The top panel: clock, needs, stock, goals, decision scores, the log, buttons and minimap.

use crate::font::{draw_text, measure_text};
use crate::sim::*;
use macroquad::prelude::*;

/// HUD size in its own (logical) pixels; on narrow screens the whole HUD is scaled down to fit.
pub const HUD_H: f32 = 220.0;
pub const HUD_W: f32 = 1150.0;

pub fn bar(x: f32, y: f32, label: &str, v: f32, col: Color) {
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

/// Top panel: clock, needs bars, inventory, goal, memory, decision scores and the event log.
/// One minimap pixel colour per tile kind.
pub fn minimap_color(t: Tile) -> Color {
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

/// Width of the minimap in the HUD, in pixels; its height follows the map's shape.
pub const MINIMAP_W: f32 = 128.0;

thread_local! {
    /// The minimap picture and when it was last redrawn (the whole map is too many tiles to draw each frame).
    static MINIMAP: std::cell::RefCell<Option<(Texture2D, f64)>> = const { std::cell::RefCell::new(None) };
}

/// Whole-map overview in the HUD's top-right corner, redrawn every two seconds; the farmer is a blinking dot
/// and a frame shows the part of the world on screen.
pub fn draw_minimap(world: &World, lw: f32) {
    let (w, h) = (MINIMAP_W, MINIMAP_W * MAP_H as f32 / MAP_W as f32);
    if lw < HUD_W + w { return; } // the HUD text runs about 1100 px wide
    let (ox, oy) = (lw - w - 10.0, 8.0);
    let tex = MINIMAP.with(|m| {
        let mut m = m.borrow_mut();
        if m.as_ref().is_none_or(|(_, t)| get_time() - t > 2.0) {
            let mut img = Image::gen_image_color(MAP_W as u16, MAP_H as u16, BLACK);
            for y in 0..MAP_H { for x in 0..MAP_W { img.set_pixel(x as u32, y as u32, minimap_color(world.tile(x, y))); } }
            match m.as_mut() {
                Some((tex, t)) => { tex.update(&img); *t = get_time(); }
                None => { let tex = Texture2D::from_image(&img); tex.set_filter(FilterMode::Nearest); *m = Some((tex, get_time())); }
            }
        }
        m.as_ref().map(|(t, _)| t.clone())
    });
    draw_rectangle(ox - 2.0, oy - 2.0, w + 4.0, h + 4.0, Color::from_rgba(15, 10, 15, 255));
    if let Some(tex) = tex { draw_texture_ex(&tex, ox, oy, WHITE, DrawTextureParams { dest_size: Some(vec2(w, h)), ..Default::default() }); }
    let k = w / MAP_W as f32;
    let blink = if (get_time() * 2.0) as i64 % 2 == 0 { WHITE } else { YELLOW };
    draw_rectangle(ox + world.agent.x * k - 1.5, oy + world.agent.y * k - 1.5, 3.0, 3.0, blink);
}

/// The four best-scoring actions, best first (ties keep decision order); no allocation, runs every frame.
pub fn top_scores(scores: &[(Act, f32)]) -> [Option<&(Act, f32)>; 4] {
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
pub const BUTTONS: [&str; 9] = ["1x", "4x", "16x", "64x", "Pause", "Diary", "Fullscreen", "Feedback", "New Game"];

/// Where button `i` sits, in HUD pixels.
pub fn button_rect(i: usize) -> Rect {
    let w = |j: usize| [40., 92., 76.][(j >= 4) as usize + (j >= 7) as usize];
    let x = 10. + (0..i).map(|j| w(j) + 4.).sum::<f32>();
    Rect::new(x, HUD_H - 26., w(i), 22.)
}

/// The New Game card's two answers, in this order: Yes (wipes the farm) on the left, No on the right.
pub const CONFIRM_LABELS: [&str; 2] = ["Yes, start over (Y)", "No, keep it (N)"];

/// Where the New Game card's Yes and No buttons sit on a `w` x `h` screen: big enough for a thumb, apart, and
/// below the card's text, so a tap anywhere else does nothing.
pub fn confirm_buttons(w: f32, h: f32) -> [Rect; 2] {
    let bw = (w * 0.45).min(300.);
    let bh = if w >= 900. { 56. } else { 44. };
    let gap = (w * 0.05).min(60.);
    let y = h * 0.35 + if w >= 900. { 28. } else { 16. } * 5.5;
    let x0 = (w - 2. * bw - gap) / 2.;
    [Rect::new(x0, y, bw, bh), Rect::new(x0 + bw + gap, y, bw, bh)]
}

/// The HUD button under a point given in HUD pixels.
pub fn button_at(x: f32, y: f32) -> Option<usize> { (0..BUTTONS.len()).find(|&i| button_rect(i).contains(vec2(x, y))) }

/// Draw the HUD in its own pixels, scaled by `ui` (1.0 on wide screens, smaller on narrow ones).
/// `icon(i, x, y, size)` draws HUD icon `i` (`sprites_life::ICON_*`).
/// `up` slides the panel that many HUD pixels up off the screen (0 = fully shown).
pub fn draw_hud(world: &World, speed: f32, paused: bool, active: [bool; 9], ui: f32, up: f32, icon: &dyn Fn(usize, f32, f32, f32)) {
    let (lw, lh) = (screen_width() / ui, screen_height() / ui);
    set_camera(&Camera2D::from_display_rect(Rect::new(0., lh + up, lw, -lh)));
    draw_hud_panel(world, speed, paused, lw, icon);
    for (i, label) in BUTTONS.iter().enumerate() {
        let r = button_rect(i);
        draw_rectangle(r.x, r.y, r.w, r.h, if active[i] { Color::from_rgba(200, 160, 70, 255) } else { Color::from_rgba(70, 55, 60, 255) });
        draw_rectangle_lines(r.x, r.y, r.w, r.h, 1., Color::from_rgba(150, 120, 110, 255));
        let tw = measure_text(label, None, 18, 1.0).width;
        draw_text(label, r.x + (r.w - tw) / 2., r.y + 16., 18., if active[i] { BLACK } else { WHITE });
    }
    set_default_camera();
}

pub fn draw_hud_panel(world: &World, speed: f32, paused: bool, lw: f32, icon: &dyn Fn(usize, f32, f32, f32)) {
    let a = &world.agent;
    draw_rectangle(0., 0., lw, HUD_H, Color::from_rgba(40, 30, 35, 255));
    draw_minimap(world, lw);
    let hours = (world.phase() * 24.0) as u32;
    let mins = ((world.phase() * 24.0).fract() * 60.0) as u32;
    let spd = if paused { "PAUSED".to_string() } else { format!("{}x", speed) };
    // wind in words, roughly on the Beaufort scale
    let wind = match world.wind { w if w < 0.12 => "calm", w if w < 0.3 => "light wind", w if w < 0.5 => "breezy", w if w < 0.75 => "windy", _ => "gale" };
    draw_text(format!("Year {}  Day {}  {:02}:{:02}  {} ({})  {} {:.0}C {}   Speed: {}   Keys: 1-4 P S D F C V Arrows +/- Esc",
        world.year(), world.day(), hours, mins, world.season().label(), season_days_left(world.day()), world.weather.label(), world.temperature(), wind, spd), 10., 22., 22., WHITE);
    let tag = if world.heat_wave() { Some(("HEAT WAVE", ORANGE)) } else if world.festival_today() { Some(("HARVEST FESTIVAL", GOLD)) } else if world.fishing_festival_today() { Some(("FISHING CONTEST", SKYBLUE)) } else if world.flower_festival_today() { Some(("FLOWER FESTIVAL", PINK)) } else if world.trader_today() && world.has(Building::Market) { Some(("TRAVELING TRADER", SKYBLUE)) } else { None };
    // right column, left of the minimap when there is room for one
    let rx = if lw >= HUD_W + MINIMAP_W { lw - MINIMAP_W - 190. } else { lw - 160. };
    if let Some((t, c)) = tag { draw_text(t, rx, 44., 18., c); }
    let (fname, fdays) = next_festival(world.day());
    draw_text(format!("Festival: {} ({})", fname, fdays), rx, 62., 16., LIGHTGRAY);

    bar(10., 34., "Food", a.food, ORANGE);
    bar(10., 56., "Energy", a.energy, SKYBLUE);
    bar(10., 78., "Health", a.health, RED);
    // stores as icons with their counts (seeds: carrot/potato seeds; field: size/goal)
    {
        use crate::sprites_life as l;
        let items = [
            (l::ICON_SEED, format!("{}/{}", a.seeds, a.potato_seeds)), (l::ICON_CARROT, a.carrots.to_string()), (l::ICON_POTATO, a.potatoes.to_string()),
            (l::ICON_WHEAT, format!("{}/{}", a.wheat, a.flour)), (l::ICON_PUMPKIN, a.pumpkins.to_string()), (l::ICON_CRAFT, a.crafts.to_string()),
            (l::ICON_FISH, a.fish.to_string()), (l::ICON_HONEY, a.honey.to_string()), (l::ICON_MEAL, a.meals.to_string()),
            (l::ICON_COIN, a.coins.to_string()), (l::ICON_HOUSE, a.house_lvl.to_string()), (l::ICON_BASKET, a.harvested.to_string()),
            (l::ICON_ROT, world.withered.to_string()), (l::ICON_FIELD, format!("{}/{}", world.field_size(), world.field_goal())),
        ];
        let mut x = 10.;
        for (i, text) in items {
            icon(i, x, 106., 18.);
            draw_text(&text, x + 22., 120., 20., WHITE);
            x += 22. + measure_text(&text, None, 20, 1.0).width + 14.;
        }
    }
    let tools = match (a.hoe, a.axe) {
        (true, true) => "hoe, axe", (true, false) => "hoe", (false, true) => "axe", _ => "none",
    };
    let goal = match world.next_building() {
        Some(b) => format!("Goal: {} ({} wood, {} stone)", b.label(), b.cost().0, b.cost().1),
        None => match (a.upgrades() < MAX_UPGRADES).then(|| upgrade_cost(a.upgrades())) {
            Some(c) => format!("Goal: {} ({} coins, {} wood, {} stone)", if a.house_lvl < MAX_HOUSE { format!("house {}", a.house_lvl + 1) } else if !a.steel { "steel tools".to_string() } else if !a.flag { "flag".to_string() } else if !a.vane { "weather vane".to_string() } else { DECOR[a.decor as usize].to_string() }, c.0, c.1, c.2),
            None if a.upgrades() >= MAX_UPGRADES => format!("Goal: donate to the village square ({} coins, given {} times)", DONATION, a.donations),
            None if a.trees < MAX_TREES && world.day() >= 22 => format!("Goal: fruit tree {}/{} (2 wood)", a.trees, MAX_TREES),
            None => "Goal: all done".to_string(),
        },
    };
    let col = if world.goal_ready() { GREEN } else { WHITE };
    let wood = format!("{}{}", a.wood, if world.season() == Season::Winter && a.wood == 0 { " (stove out!)" } else { "" });
    icon(crate::sprites_life::ICON_WOOD, 10., 126., 18.);
    let mut x = 32. + measure_text(&wood, None, 20, 1.0).width + 14.;
    draw_text(&wood, 32., 140., 20., col);
    icon(crate::sprites_life::ICON_STONE, x, 126., 18.);
    draw_text(a.stone.to_string(), x + 22., 140., 20., col);
    x += 22. + measure_text(a.stone.to_string(), None, 20, 1.0).width + 14.;
    // Marisol's wind gauge, once she has come, and the Whistler's gears (story)
    let gauge = if world.story.on && world.story.flag(story::FLAG_GAUGE) {
        format!("   Gauge {:.0}%  Gears {}/5{}", world.wind * 100.0, world.story.gears, if world.story.wool > 0 { format!("  Wool {}", world.story.wool) } else { String::new() })
    } else { String::new() };
    draw_text(format!("Tools: {}   {}{}", tools, goal, gauge), x, 140., 20., col);
    draw_text(format!("Farming {}/{}  Wood {}/{}  Fishing {}/{}  Chickens: {}  Eggs: {}  Garden: {}/{}  Trees: {}  Apples: {}  Path: {}/{}  Crows: {}",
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
        draw_text(format!("{}/{} coins", a.coins, price), 746., 182., 16., GOLD);
    }
    if let Some(o) = world.order {
        let what = if o.kind == CropKind::Carrot { "carrots" } else { "potatoes" };
        let left = (o.due + 1).saturating_sub(world.day());
        draw_text(format!("Order: {} {} ({}/{}), {} days, {} coins", o.qty, what, a.crop(o.kind).min(o.qty), o.qty, left, o.reward), 860., 182., 16., if world.order_ready() { GREEN } else { SKYBLUE });
    }
    let m = a.memory;
    draw_text(format!("Traits: {}   Memory: hunger {:.1}  rot {}  fox {}  crow {}", trait_names(a.traits), m.hunger_scare, m.rot_lessons, m.fox_lessons, m.crow_lessons),
        10., 180., 18., GRAY);

    // decision scores: why it chose what it chose
    let top = top_scores(&a.scores);
    draw_text("Decision scores:", 260., 44., 18., GRAY);
    // three rows fit above the inventory line
    for (i, (act, s)) in top.iter().flatten().take(3).enumerate() {
        let c = if i == 0 { YELLOW } else { LIGHTGRAY };
        draw_text(format!("{:<15} {:.2}", act.label(), s), 260., 62. + i as f32 * 18., 18., c);
    }

    draw_text("Log:", 560., 44., 18., GRAY);
    for (i, l) in world.log.iter().take(3).enumerate() {
        // cut long lines before they run into the festival column
        let mut end = l.len();
        while end > 0 && (!l.is_char_boundary(end) || measure_text(&l[..end], None, 18, 1.0).width > rx - 575.) { end -= 1; }
        draw_text(&l[..end], 560., 62. + i as f32 * 18., 18., if i == 0 { WHITE } else { LIGHTGRAY });
    }
}
