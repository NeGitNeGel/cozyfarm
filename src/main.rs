//! Cozy farm: a self-driven farmer lives on its own; the player only watches.
//! All art lives in src/sprites.rs as text, no asset files.
//! Controls: 1-4 set game speed (1x, 4x, 16x, 64x), P pauses; the bar at the bottom does the same by click or tap.
//! A tap on someone opens their character sheet. V (or the camera button) switches the camera between following the farmer and free:
//! in free mode the arrows / WASD (shift: faster), a mouse drag or a finger pan it, two fingers pinch to zoom.

mod art;
mod font;
mod hud;
mod pages;
mod platform;
mod render;
mod sim;
mod sprites;
mod sprites_bld;
mod sprites_gen;
mod sprites_life;
mod ui;
use font::{draw_text, measure_text};
use hud::*;
use pages::Person;
use render::*;
use macroquad::prelude::*;
use sim::*;
use sprites::*;
use sprites_gen::{DETAILS, GROUND_KINDS, GROUND_VARIANTS, ROCK_VARIANTS, TREE_KINDS, TREE_VARIANTS};

const SIM_STEP: f32 = 0.05; // fixed simulation step in seconds
/// Height of the name, role and picture at the top of a character sheet.
const SHEET_HEAD: f32 = 60.0;
/// Height of the title of the farm book and the diary.
const BOOK_HEAD: f32 = 52.0;
const LOG_DIR: &str = "logs";
const KEEP_SHOTS: u32 = 14; // keep the last two weeks of daily screenshots

/// Things drawn in the standing-up pass, sorted by where they touch the ground.
enum Obj { Tile(usize, usize), Decor(usize), Cow, Chicken(usize), Farmer, Dog, Snowman, Critter(usize), Village(usize), Villager(usize), Place(u8), Building(Building), Reveller(usize), Stall(usize) }

/// Vertices and indices one draw batch holds. Every batch owns buffers of this size, full or not, and a busy screen has
/// hundreds of batches: macroquad's default (10000, 5000) took half a gigabyte on a phone. A single shape must fit in one.
pub(crate) const BATCH: (usize, usize) = (1200, 1800);

fn window_conf() -> macroquad::conf::Conf {
    let window = Conf {
        window_title: "Cozy Farm".into(),
        window_width: 1152,
        window_height: 842,
        fullscreen: true,
        window_resizable: false,
        ..Default::default()
    };
    macroquad::conf::Conf { draw_call_vertex_capacity: BATCH.0, draw_call_index_capacity: BATCH.1, ..window.into() }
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

/// Android starts the game through this symbol (called from miniquad's Java activity, see tools/android).
#[cfg(target_os = "android")]
#[no_mangle]
pub extern "C" fn quad_main() { main(); }

#[macroquad::main(window_conf)]
async fn main() {
    platform::start();
    let art = art::Art::new(&sheet());
    // New Game (HUD button, confirmed) ends `play` with Some: the save is wiped and a fresh farm starts
    let mut fullscreen = cfg!(not(target_arch = "wasm32")); // the web page starts windowed
    let mut fresh = false;
    while let Some(fs) = play(&art, fresh, fullscreen).await {
        (fresh, fullscreen) = (true, fs);
    }
}

/// One farm, from load (or a fresh start) until the player quits (None) or confirms New Game (Some(fullscreen)).
async fn play(art: &art::Art, fresh: bool, mut fullscreen: bool) -> Option<bool> {
    // Continue from the autosave if there is one, unless the URL / environment asks for a given world.
    // After New Game the URL no longer counts: a new random farm of the player's own, saved at once.
    let opts = if fresh { platform::Options { new: true, quiet: true, ..platform::Options::from(|_| None) } } else { platform::Options::read() };
    if fresh { platform::clear_save(); }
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
    if fresh { platform::store_save(&world.save()); }
    let mut saved_day = world.day();
    let mut confirm_new = false; // the New Game card is up: only its Yes / No (or Y / N) answer it
    let mut welcome = first_visit && !opts.quiet;
    // the panels over the map (Up/Down slide them away and back); on a big screen the farmer's sheet starts open
    let big = { let k = hud::scale(screen_width(), screen_height()); !Layout::new(screen_width() / k, screen_height() / k, true, false).compact };
    let mut panels = Panels { shown: true, menu: false, book: None, who: big.then_some(Person::Named(story::Who::Wren)), back: false, side_scroll: 0.0, book_scroll: 0.0 };
    let mut hud_slide = 1.0f32; // 1 shown .. 0 hidden past the edges, eased towards panels.shown
    let mut diary: Option<(usize, f32, std::rc::Rc<ui::Page>)> = None; // the diary laid out for so many entries at a width
    // a press that may become a tap on someone (where it began), a drag that scrolls a page (its last y), and who
    // stood where in the last frame (HUD pixels)
    let mut press: Option<Vec2> = None;
    let mut page_drag: Option<(f32, bool)> = None;
    let mut people: Vec<(Person, Rect)> = Vec::new();
    let mut focus: Option<Vec2> = None; // where on screen the camera's spot shows: the middle of what no panel covers
    let mut speed = opts.speed.filter(|s| *s > 0).map_or(1.0, |s| s as f32);
    let mut paused = opts.speed == Some(0);
    // Animation clock: real seconds times speed (the sim clock runs TIME_SCALE slower, see sim::TIME_SCALE).
    let mut vt = 0.0f64;
    // Wind-driven motion is integrated over the animation clock, never computed as clock x rate (a changing rate
    // would make the phase jump): tree sway and flag phases, the sideways drift of rain, leaves and smoke, the
    // windmill's sail angle and spin (with inertia) and the weathervane's swing.
    let (mut sway_ph, mut flag_ph, mut drift, mut sail_ang, mut sail_w, mut vane) = (0f32, 0f32, 0f32, 0f32, 0f32, 0f32);
    let mut acc = 0.0f32;
    if platform::FILES { let _ = std::fs::create_dir_all(format!("{LOG_DIR}/shots")); }
    let stats_path = format!("{LOG_DIR}/days.csv");
    if platform::FILES && !std::path::Path::new(&stats_path).exists() {
        let _ = std::fs::write(&stats_path, format!("{}
", World::REPORT_HEADER));
    }
    let mut shot_day = 0u32;
    let mut dog = (HOUSE.0 as f32, HOUSE.1 as f32 + 1.5); // render-only companion, not part of the sim
    let mut cam = (world.agent.x, world.agent.y); // where the camera looks, in tiles; glides after the farmer
    let mut zoom = 0i32; // whole-number steps away from the automatic pixel scale
    let mut dog_flip = false;
    // where the farmer has walked: the dog follows that way (round ponds, over the bridge), never straight across water
    let mut dog_trail: std::collections::VecDeque<(f32, f32)> = std::collections::VecDeque::new();
    let mut prints: Vec<(f32, f32, f64)> = Vec::new(); // (x, y, time) footprints in the snow, render-only
    let mut critters: Vec<Critter> = Vec::new();
    let village = sim::terrain::village_spots(world.seed);
    // how far the farmer has gone in through the door (0 outside .. 1 in bed) and the cow into the barn (render-only)
    let mut farmer_in = if matches!(world.agent.task, Some(Task { act: Act::Sleep, .. })) && !world.agent.moving { 1.0f32 } else { 0.0 };
    let mut cow_in = if world.season() == Season::Winter || darkness(world.phase()) >= 0.4 { 1.0f32 } else { 0.0 };
    let mut villagers_out: Vec<Villager> = (0..sprites_life::VILLAGER_LOOKS).map(|i| Villager::new(world.seed, i)).collect();
    let mut last_pos = (world.agent.x, world.agent.y);
    // Smooth walking: the sim moves the farmer in steps (5 a second at 1x), so the picture slides between the
    // position before the last step and after it by how far the clock is towards the next one. Render-only.
    let mut prev_pos = (world.agent.x, world.agent.y);
    let mut walk_clock = 0.0f32; // steps walked (half tiles), drives the leg frames
    let mut pier = 0.0f32; // how far the farmer has stepped out on the pier (0 grass .. 1.5 tiles)
    let mut fishing = Fishing::default();
    let mut facing_up = false; // the farmer walks away from the camera (drawn from behind)
    // story: the edge marker's rect from the last frame (for taps) and whether Wren was in view
    let mut story_marker: Option<Rect> = None;
    let mut wren_in_view = true;
    let mut scene_was_on = false;
    // the wind: armed by its button, the next tap on the map sends a gust there; the swirl shows where it went
    let mut gust_armed = false;
    let mut gust_tap: Option<Vec2> = None;
    let mut gust_fx: Option<(f32, f32, f64, &'static str)> = None;
    let mut tour = false; // C: the camera tours the land (at night it stays on the sleeping farm, where the life is)
    let tour_pts = tour_points(world.seed, world.layout >= 3);
    let mut camctl = CamCtl::default(); // V or the camera button: follow the farmer, or pan freely over the map
    if let Some(&p) = opts.look.and_then(|i| tour_pts.get(i as usize)) { cam = p; camctl.set_free(true); }
    let mut banner = (0u32, -1e9_f64); // (day shown, wall-clock start) of the day banner, render-only
    let mut lighting = Lighting::new();
    let mut guard = LightGuard::new(opts.light);
    let mut grey = greyness(&world); // how clouded the light is, eased towards the weather
    let mut last_rain = -1e9_f64; // sim time of the last rain, for the rainbow (render-only)

    loop {
        if is_key_pressed(KeyCode::F) || is_key_pressed(KeyCode::F11) {
            fullscreen = !fullscreen;
            set_fullscreen(fullscreen);
        }
        // in free mode the arrows and WASD pan the camera; otherwise Up/Down slide the panel, S saves, D the diary
        let pan_mode = camctl.free;
        if !pan_mode && is_key_pressed(KeyCode::Up) { panels.shown = false; panels.menu = false; panels.book = None; }
        if !pan_mode && is_key_pressed(KeyCode::Down) { panels.shown = true; }
        // Esc closes what is open; with nothing open it quits
        if is_key_pressed(KeyCode::Escape) && !confirm_new {
            if panels.book.is_none() && !panels.menu { break; }
            panels.book = None;
            panels.menu = false;
        }
        // everything over the map is laid out in HUD pixels, `ui` screen pixels each
        let ui = hud::scale(screen_width(), screen_height());
        let layout = Layout::new(screen_width() / ui, screen_height() / ui, world.story.on, panels.shown && panels.who.is_some() && panels.book.is_none());
        let goal = if panels.shown { 1.0 } else { 0.0 };
        hud_slide += (goal - hud_slide) * (1.0 - (-get_frame_time() * 12.0).exp());
        if (hud_slide - goal).abs() < 0.002 { hud_slide = goal; }
        if !world.story.on { gust_armed = false; }
        let asking = feedback::available() && feedback::consent() == 0;
        // a scene waiting to start begins once Wren is in view; out of view its marker at the edge waits for a tap
        if world.story.waiting.is_some() && wren_in_view { world.story_begin(); }
        let story_now = world.story.active.and_then(|_| world.story.showing());
        // a scene's line: a letter on paper, or words in the dialogue box
        let (letter, dialogue) = match story_now {
            Some((story::Who::Card, text)) => (Some(Letter::new(&layout, text)), None),
            Some((who, text)) => (None, Some(Dialogue::new(&layout, who, text))),
            None => (None, None),
        };
        // the character sheet: as high as its text, at most `layout.side`; it makes way for a scene's words
        let sheet = panels.who.filter(|_| panels.shown && panels.book.is_none() && !(layout.narrow && panels.menu) && letter.is_none() && !dialogue.as_ref().is_some_and(|d| layout.compact || d.rect.overlaps(&layout.side))).map(|who| {
            let s = layout.side;
            let page = pages::person_page(&world, who, s.w - 32.0);
            let h = (page.height + SHEET_HEAD + 14.0).min(s.h);
            (who, page, Rect::new(s.x, if layout.narrow { s.bottom() - h } else { s.y }, s.w, h))
        });
        let sheet_rect = sheet.as_ref().map(|s| s.2);
        panels.back = layout.narrow && camctl.free && !panels.menu && sheet.is_none() && panels.book.is_none() && story_now.is_none();
        // the farm book or the diary, as high as its text; the diary grows long, so it is laid out again only when an
        // entry or the width changes
        let book = panels.book.map(|b| {
            let w = layout.book.w - 38.0;
            let page = if b == Book::Farm { std::rc::Rc::new(pages::farm_page(&world, w)) } else {
                if !diary.as_ref().is_some_and(|d| (d.0, d.1) == (world.diary.len(), w)) { diary = Some((world.diary.len(), w, std::rc::Rc::new(pages::diary_page(&world, w)))); }
                diary.as_ref().map(|d| d.2.clone()).unwrap_or_default()
            };
            let h = (page.height + BOOK_HEAD + 12.0).min(layout.book.h);
            (b, page, Rect { y: (layout.book.y + (layout.book.h - h) * 0.4).round(), h, ..layout.book })
        });
        let tap = Vec2::from(mouse_position()) / ui;
        let tapped = is_mouse_button_pressed(MouseButton::Left);
        let button = if tapped { layout.button_at(tap, &panels) } else { None };
        if asking {
            if let Some(i) = if tapped { consent_card(&layout).hit(tap) } else { None } { feedback::set_consent(1 + i as i32); }
        } else if confirm_new {
            // the New Game card takes every tap: only its two buttons answer, so a stray tap never wipes a farm
            let hit = if tapped { confirm_card(&layout).hit(tap) } else { None };
            if is_key_pressed(KeyCode::Y) || hit == Some(0) { return Some(fullscreen); }
            if is_key_pressed(KeyCode::N) || is_key_pressed(KeyCode::Escape) || hit == Some(1) { confirm_new = false; }
        } else if welcome {
            if tapped || get_last_key_pressed().is_some() { welcome = false; }
        } else if let Some(b) = button {
            // the menu closes behind whatever was chosen in it
            if b != Btn::Menu { panels.menu = false; }
            match b {
                Btn::Speed(i) => { speed = SPEEDS[i]; paused = false; }
                Btn::Pause => paused = !paused,
                Btn::Wind => { gust_armed = !gust_armed && world.gusts_left() > 0; panels.book = None; }
                Btn::Camera => { camctl.toggle(); if camctl.free { tour = false; } }
                Btn::Farm | Btn::Diary => panels.toggle(if b == Btn::Farm { Book::Farm } else { Book::Diary }),
                Btn::Menu => { panels.menu = !panels.menu; panels.book = None; }
                Btn::Tour => { tour = !tour; if tour { camctl.set_free(false); panels.book = None; } }
                Btn::Fullscreen => { fullscreen = !fullscreen; set_fullscreen(fullscreen); }
                Btn::Hide => { panels.shown = false; panels.book = None; }
                Btn::Feedback => platform::open_url(platform::FEEDBACK_FORM),
                Btn::NewGame => confirm_new = true,
            }
        } else if tapped && panels.menu {
            // a tap beside the menu closes it
            if !layout.menu.contains(tap) { panels.menu = false; }
        } else if let (true, Some((_, _, r))) = (tapped, &book) {
            if close_rect(*r).contains(tap) || !r.contains(tap) { panels.book = None; } else { page_drag = Some((tap.y, true)); }
        } else if tapped && letter.as_ref().is_some_and(|l| l.close.contains(tap)) || dialogue.as_ref().is_some_and(|d| tapped && d.next.contains(tap)) {
            world.story_next();
        } else if tapped && dialogue.as_ref().is_some_and(|d| d.skip.contains(tap)) {
            world.story_skip();
        } else if story_now.is_some() && (is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::Enter)) {
            world.story_next();
        } else if tapped && !panels.shown && layout.tab.contains(tap) {
            panels.shown = true;
        } else if tapped && sheet_rect.is_some_and(|r| r.contains(tap)) {
            if sheet_rect.is_some_and(|r| close_rect(r).contains(tap)) { panels.who = None; } else { page_drag = Some((tap.y, false)); }
        } else if tapped && panels.shown && (layout.chip.contains(tap) || layout.stores_at(tap)) {
            panels.toggle(Book::Farm);
        } else if tapped && story_marker.is_some_and(|r| r.contains(tap)) {
            // to the scene: the camera follows Wren again and the scene starts
            camctl.set_free(false);
            tour = false;
            story_marker = None;
            world.story_begin();
        } else if tapped && gust_armed && !layout.covers(tap, &panels, sheet_rect) {
            gust_tap = Some(tap * ui);
            gust_armed = false;
        } else if tapped && letter.is_none() && !layout.covers(tap, &panels, sheet_rect) && !dialogue.as_ref().is_some_and(|d| d.rect.contains(tap)) {
            press = Some(tap);
        }
        // let go where the press began: a tap on whoever stands there (a drag moves the map instead)
        if press.is_some_and(|p| p.distance(tap) > 8.0) { press = None; }
        if !is_mouse_button_down(MouseButton::Left) {
            if let Some(p) = press.take() {
                let near = |r: &Rect| r.center().distance(p);
                match people.iter().filter(|q| q.1.contains(p)).min_by(|a, b| near(&a.1).total_cmp(&near(&b.1))) {
                    Some(&(who, _)) => { panels.who = Some(who); panels.side_scroll = 0.0; panels.shown = true; }
                    // on a phone a tap on the open map puts the sheet away
                    None => if layout.compact { panels.who = None; },
                }
            }
            page_drag = None;
        }
        // pages scroll by dragging them, or with the wheel
        let wheel = mouse_wheel().1;
        let on_page = panels.book.is_some() || sheet_rect.is_some_and(|r| r.contains(tap));
        if let Some((y, book)) = page_drag.as_mut() {
            let d = *y - tap.y;
            *y = tap.y;
            if *book { panels.book_scroll += d } else { panels.side_scroll += d }
        } else if on_page && wheel != 0.0 {
            let d = -wheel.signum() * 40.0;
            if panels.book.is_some() { panels.book_scroll += d } else { panels.side_scroll += d }
        }
        // Zoom: + / - or the mouse wheel step the whole-number pixel scale (the HUD is not zoomed).
        if is_key_pressed(KeyCode::Equal) || is_key_pressed(KeyCode::KpAdd) || (!on_page && wheel > 0.0) { zoom += 1; }
        if is_key_pressed(KeyCode::Minus) || is_key_pressed(KeyCode::KpSubtract) || (!on_page && wheel < 0.0) { zoom -= 1; }
        // Largest whole-number pixel scale that still shows about 14 tiles of height between the panels, then the
        // player's zoom.
        let auto = ((screen_height() - if layout.compact { 110.0 } else { 220.0 } * ui) / (14.0 * TILE as f32)).floor().max(2.0) as i32;
        zoom = zoom.clamp(1 - auto, 8 - auto);
        let scale = (auto + zoom) as f32;
        let ts = TILE as f32 * scale;
        for (k, s) in [(KeyCode::Key1, 1.), (KeyCode::Key2, 4.), (KeyCode::Key3, 16.), (KeyCode::Key4, 64.)] {
            if is_key_pressed(k) { speed = s; paused = false; }
        }
        if is_key_pressed(KeyCode::P) { paused = !paused; }
        if is_key_pressed(KeyCode::C) { tour = !tour; if tour { camctl.set_free(false); } }
        if is_key_pressed(KeyCode::V) { camctl.toggle(); if camctl.free { tour = false; } }
        if !pan_mode && is_key_pressed(KeyCode::D) { panels.toggle(Book::Diary); }

        // a story scene stops the clock: the world holds still while its lines are read (each moves on by itself
        // after a while, or at Next); animations run on at 1x and the chosen speed comes back after it
        let scene_on = world.story.active.is_some();
        // a scene that started by itself out of view brings the camera back to Wren
        if scene_on && !scene_was_on && !wren_in_view { camctl.set_free(false); tour = false; }
        scene_was_on = scene_on;
        let run = if scene_on { speed.min(1.0) } else { speed };
        if !paused {
            vt += (get_frame_time().min(0.1) * run) as f64;
            if scene_on {
                // (a line waits while a page or card covers it)
                if panels.book.is_none() && !welcome && !confirm_new { world.story_tick(get_frame_time().min(0.1) * sim::TIME_SCALE); }
            } else {
                acc += get_frame_time().min(0.1) * run * sim::TIME_SCALE;
                while acc >= SIM_STEP { prev_pos = (world.agent.x, world.agent.y); world.step(SIM_STEP); acc -= SIM_STEP; }
            }
        }
        // where the farmer is drawn: between the last two sim positions (a faint or a load jumps straight there)
        let (rx, ry, walking) = {
            let (cx, cy) = (world.agent.x, world.agent.y);
            let (dx, dy) = (cx - prev_pos.0, cy - prev_pos.1);
            let k = (acc / SIM_STEP).clamp(0.0, 1.0);
            let d = dx.hypot(dy);
            if d > 3.0 { prev_pos = (cx, cy); (cx, cy, false) } else { (prev_pos.0 + dx * k, prev_pos.1 + dy * k, d > 1e-4) }
        };
        // animation time this frame: real time x game speed, so people, animals and machines keep pace with the sim
        let adt = if paused { 0.0 } else { get_frame_time().min(0.1) * run };
        // the walk cycle follows the ground covered (one step per half tile), so the legs match the speed
        if walking && !paused { walk_clock += (rx - last_pos.0).hypot(ry - last_pos.1) / 0.45; }
        // Autosave once per in-game day, and on demand with S.
        if !guest && (world.day() != saved_day || (!pan_mode && is_key_pressed(KeyCode::S))) {
            saved_day = world.day();
            platform::store_save(&world.save());
        }

        clear_background(BLACK);

        // Follow camera: glides after the farmer, clamped to the map and snapped to whole screen pixels so art
        // stays crisp. A long jump (a loaded farm, a faint) cuts straight there.
        let (view_w, view_h) = (screen_width(), screen_height());
        // the followed spot shows in the middle of what the panels leave free, so a sheet never hides the farmer
        let mut open = layout.free();
        if let Some(r) = sheet_rect { if layout.narrow { open.h = r.y } else { open.w = r.x } }
        if let Some(d) = &dialogue { open.h = open.h.min(d.rect.y); }
        if !panels.shown { open.h = layout.h; }
        let to = open.center() * ui;
        let at = focus.map_or(to, |f| f + (to - f) * (1.0 - (-get_frame_time() * 8.0).exp()));
        focus = Some(at);
        let (vis_w, vis_h) = ((view_w / ts) as usize + 1, (view_h / ts) as usize + 1);
        {
            // a press may start a drag only on the map, not on a panel, the dialogue or a marker,
            // nor while the welcome or consent card waits for its tap
            let at: Vec2 = mouse_position().into();
            let p = pointer_now();
            let start = p.map_or(at, |p| p.pos);
            let start = start / ui;
            let can_grab = !asking && !welcome && !confirm_new && !gust_armed && letter.is_none() && !layout.covers(start, &panels, sheet_rect)
                && !dialogue.as_ref().is_some_and(|d| d.rect.contains(start)) && !story_marker.is_some_and(|r| r.contains(start));
            let was_free = camctl.free;
            let keys = if camctl.free { pan_keys() } else { (0.0, 0.0) };
            let fast = is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift);
            let pinch = camctl.input(&mut cam, &CamInput { pointer: p, can_grab, keys, fast, dt: get_frame_time(), ts, view: (view_w / ts, view_h / ts) });
            if pinch != 0 { zoom = (zoom + pinch).clamp(1 - auto, 8 - auto); }
            if camctl.free && !was_free { tour = false; }
            if !camctl.free {
                let (gx, gy) = if tour { tour_at(&tour_pts, get_time()) } else { (rx, ry) };
                camctl.follow(&mut cam, (gx, gy), if tour { 0.8 } else { 3.0 }, get_frame_time());
            }
        }
        let cam_x = (cam.0 * ts - at.x).clamp(0.0, (MAP_W as f32 * ts - view_w).max(0.0)).round();
        let cam_y = (cam.1 * ts - at.y).clamp(0.0, (MAP_H as f32 * ts - view_h).max(0.0)).round();
        let (tx0, ty0) = ((cam_x / ts) as usize, (cam_y / ts) as usize);
        if let Some(p) = gust_tap.take() {
            // screen to tiles: the inverse of x * ts - cam_x, y * ts - cam_y
            let (gx, gy) = ((p.x + cam_x) / ts, (p.y + cam_y) / ts);
            let note = match world.gust(gx, gy) {
                story::wind::Gust::NoneLeft => "No wind left today",
                story::wind::Gust::Unnoticed => "Too far for Wren to notice",
                story::wind::Gust::Ignored => "Wren let it go",
                story::wind::Gust::Drowned => "The storm drowns the wind",
                story::wind::Gust::Followed | story::wind::Gust::Warmed => "",
            };
            gust_fx = Some((gx, gy, get_time(), note));
        }
        // the world goes into a small picture first, one pixel per sprite pixel; `lighting.finish` puts it on screen
        guard.frame(get_frame_time());
        lighting.begin((cam_x, cam_y), scale);
        font::hold_signs();
        // what stands up, in drawing order, for the light pass
        let marks = std::cell::RefCell::new(Vec::<Mark>::with_capacity(256));
        let standing = std::cell::Cell::new(false);
        let season_ix = world.season() as usize;
        // snow lies as the sim says (it settles in cold snowfall and melts in a thaw): the winter art is laid over the
        // season's art as it settles, fading in or out; a winter without snow shows bare late-autumn ground
        let snow = world.snow;
        let bare = if world.season() == Season::Winter { 2 } else { season_ix };
        let winter_trees = world.season() == Season::Winter;
        let (base_ix, over) = if snow >= 0.999 { (3, 0.0) } else { (bare, snow) };
        let atlas = &art.atlas[base_ix];
        let rects = &art.rects;
        let draw = |idx: usize, x: f32, y: f32, flip_x: bool| {
            let r = rects[idx];
            let params = DrawTextureParams { source: Some(r), dest_size: Some(vec2(r.w * scale, r.h * scale)), flip_x, ..Default::default() };
            draw_texture_ex(atlas, x, y, WHITE, params.clone());
            if standing.get() { marks.borrow_mut().push(Mark::Stand(idx, x, y, flip_x)); }
            if over > 0.0 { draw_texture_ex(&art.atlas[3], x, y, Color::new(1.0, 1.0, 1.0, over), params); }
        };
        // the same, see-through by `alpha` (someone stepping through a door)
        let draw_a = |idx: usize, x: f32, y: f32, flip_x: bool, alpha: f32| {
            let r = rects[idx];
            let params = DrawTextureParams { source: Some(r), dest_size: Some(vec2(r.w * scale, r.h * scale)), flip_x, ..Default::default() };
            draw_texture_ex(atlas, x, y, Color::new(1.0, 1.0, 1.0, alpha), params.clone());
            if standing.get() && alpha > 0.5 { marks.borrow_mut().push(Mark::Stand(idx, x, y, flip_x)); }
            if over > 0.0 { draw_texture_ex(&art.atlas[3], x, y, Color::new(1.0, 1.0, 1.0, over * alpha), params); }
        };
        let draw_edge = |kind: usize, mask: u8, x: f32, y: f32| {
            draw_texture_ex(&art.edges, x, y, WHITE, DrawTextureParams {
                source: Some(art::Art::edge(kind, mask)), dest_size: Some(vec2(ts, ts)), ..Default::default()
            });
        };
        let seed = world.seed;
        // A path tile with water on both sides is a bridge: water flows under it.
        let is_bridge = |x: usize, y: usize| {
            let wet = |dx: i32, dy: i32| {
                let (nx, ny) = (x as i32 + dx, y as i32 + dy);
                nx >= 0 && ny >= 0 && (nx as usize) < MAP_W && (ny as usize) < MAP_H && world.tile(nx as usize, ny as usize) == Tile::Pond
            };
            world.tile(x, y) == Tile::Path && (wet(-1, 0) && wet(1, 0) || wet(0, -1) && wet(0, 1))
        };
        // Which of the 8 neighbours count as the same kind, for the edge tiles; off the map counts as same.
        let mask = |x: usize, y: usize, same: &dyn Fn(usize, usize) -> bool| -> u8 {
            let mut m = 0;
            for (bit, dx, dy) in [(art::N, 0, -1), (art::E, 1, 0), (art::S, 0, 1), (art::W, -1, 0), (art::NE, 1, -1), (art::SE, 1, 1), (art::SW, -1, 1), (art::NW, -1, -1)] {
                let (nx, ny) = (x as i32 + dx, y as i32 + dy);
                if nx < 0 || ny < 0 || nx as usize >= MAP_W || ny as usize >= MAP_H || same(nx as usize, ny as usize) { m |= bit; }
            }
            m
        };
        let water = |x: usize, y: usize| world.tile(x, y) == Tile::Pond || is_bridge(x, y);
        let field = |x: usize, y: usize| matches!(world.tile(x, y), Tile::Soil | Tile::Crop { .. });
        let paved = |x: usize, y: usize| world.tile(x, y) == Tile::Path;
        let winter = world.season() == Season::Winter;
        // the pond ices over in a sustained frost and thaws when it warms (sim::climate)
        let icy = world.ice > 0.5;
        let wave = (vt * 1.5) as usize % 2;

        // the wind sways trees, apple trees and the scarecrow: a pixel now and then in a breeze, two in a storm;
        // a gust rolls across the land from the west, so neighbouring trees lean one after another
        // the wind comes from the sim (it drifts between calm and breezy spells over game hours, see sim::climate)
        let wind = world.wind;
        let air = world.temperature(); // deg C: insects, frogs, bats and frosty breath follow it, not the calendar
        let wx = world.wind_dir().cos(); // east (+1) .. west (-1) part of where it blows
        sway_ph += adt * (1.6 + wind * 3.0);
        flag_ph += adt * (2.0 + wind * 8.0);
        drift += adt * wind * wx;
        // sails: still below the cut-in wind, furled in a gale, about 11 turns a minute at full working wind; they
        // speed up and slow down with the inertia of the heavy sail cross (and never spin faster than the eye can follow)
        sail_w += (world.sail_speed() * 1.15 - sail_w) * (1.0 - (-adt / 3.0).exp());
        sail_ang = (sail_ang + (sail_w * adt).min(0.3)) % std::f32::consts::TAU;
        vane += (wx - vane) * (1.0 - (-adt / 2.0).exp());
        // how far a crown leans now, in px (-1 springing back .. 2 in a strong gust); only the crown moves
        let gust = |x: usize, y: usize| -> i32 {
            let t = sway_ph - x as f32 * 0.35 * wx.signum() + (hash(x, y) % 7) as f32 * 0.2;
            ((t.sin() * 0.5 + 0.35) * wind * 2.6 * wx.signum()).round().clamp(-2.0, 2.0) as i32
        };
        // Rows below the screen still matter: tall trees standing there reach up into view.
        let (y_end, x_end) = ((ty0 + vis_h + 3).min(MAP_H), (tx0 + vis_w + 1).min(MAP_W));

        // 1. Ground: grass shades, then water, fields and paths with blended edges, flowers and small details.
        for y in ty0..y_end {
            for x in tx0..x_end {
                let (px, py) = (x as f32 * ts - cam_x, y as f32 * ts - cam_y);
                if py > screen_height() { continue; }
                let t = world.tile(x, y);
                let th = sim::terrain::tile_hash(x, y, seed);
                if !(t == Tile::Pond && mask(x, y, &water) == 255) {
                    let g = sim::terrain::ground(x, y, seed) as usize;
                    draw(S_GROUND + g * GROUND_VARIANTS + th as usize % GROUND_VARIANTS, px, py, false);
                }
                match t {
                    Tile::Pond => draw_edge(if icy { art::EDGE_ICE } else { art::EDGE_WATER + wave }, mask(x, y, &water), px, py),
                    Tile::Soil | Tile::Crop { .. } => draw_edge(art::EDGE_SOIL, mask(x, y, &field), px, py),
                    Tile::Path if is_bridge(x, y) => {
                        draw_edge(if icy { art::EDGE_ICE } else { art::EDGE_WATER + wave }, mask(x, y, &water), px, py);
                        // wooden bridge: planks across the stream with a rail on each side
                        let along_x = world.tile(x, y.saturating_sub(1)) == Tile::Pond;
                        let plank = Color::new(0.56, 0.38, 0.22, 1.0);
                        let gap = Color::new(0.34, 0.22, 0.12, 1.0);
                        if along_x {
                            draw_rectangle(px, py + 0.15 * ts, ts, 0.7 * ts, plank);
                            for k in 0..4 { draw_rectangle(px + k as f32 * 0.25 * ts, py + 0.15 * ts, scale, 0.7 * ts, gap); }
                            draw_rectangle(px, py + 0.1 * ts, ts, 1.5 * scale, gap);
                            draw_rectangle(px, py + 0.85 * ts, ts, 1.5 * scale, gap);
                        } else {
                            draw_rectangle(px + 0.15 * ts, py, 0.7 * ts, ts, plank);
                            for k in 0..4 { draw_rectangle(px + 0.15 * ts, py + k as f32 * 0.25 * ts, 0.7 * ts, scale, gap); }
                        }
                    }
                    Tile::Path => draw_edge(art::EDGE_PATH, mask(x, y, &paved), px, py),
                    Tile::Flower => draw(S_FLOWERS + (th >> 4) as usize % 2, px, py, false),
                    Tile::Garden => draw(S_GARDEN, px, py, false),
                    Tile::Grass if th.is_multiple_of(7) => {
                        let d = (th >> 8) as usize % DETAILS;
                        let ok = match d { 0 | 2 | 5 => !winter, 4 => sim::terrain::ground(x, y, seed) == sim::terrain::Ground::Forest, _ => true };
                        if ok { draw(S_DETAIL + d, px, py, false); }
                    }
                    _ => {}
                }
                if let Tile::Crop { growth, kind } = t {
                    let ripe = match kind { CropKind::Potato => S_POTATO, CropKind::Carrot => S_CARROT, CropKind::Wheat => S_LIFE + sprites_life::WHEAT, CropKind::Pumpkin => S_LIFE + sprites_life::PUMPKIN };
                    let stage = if growth < 0.35 { S_LIFE + sprites_life::CROP_SEEDS } else if growth < 0.8 { S_SPROUT }
                        else if growth < 1.3 { S_LIFE + sprites_life::CROP_SMALL } else if growth < RIPE { S_LEAFY }
                        else if growth > RIPE + WITHER * 0.6 { S_LIFE + sprites_life::WILT + sprites_life::wilt_index(kind) } else { ripe };
                    draw(stage, px, py, false);
                    // ripe crops glint now and then so they catch the eye
                    if growth >= RIPE {
                        let t = get_time() as f32 * 1.2 + (hash(x, y) % 100) as f32;
                        if t.fract() < 0.25 { draw_rectangle(px + (3 + hash(y, x) % 9) as f32 * scale, py + (3 + hash(x, y) % 6) as f32 * scale, scale, scale, Color::new(1.0, 1.0, 0.8, 1.0 - t.fract() * 4.0)); }
                    }
                }
            }
        }

        if snow > 0.3 {
            if walking && prints.last().is_none_or(|p| (p.0 - rx).hypot(p.1 - ry) > 0.5) { prints.push((rx, ry + 0.3, vt)); }
            prints.retain(|p| vt - p.2 < 20.0);
            for p in &prints {
                draw_rectangle(p.0 * ts - cam_x, p.1 * ts - cam_y, 2.0 * scale, 1.5 * scale, Color::new(0.45, 0.5, 0.6, 0.5 * (1.0 - ((vt - p.2) / 20.0) as f32)));
            }
        } else if !prints.is_empty() { prints.clear(); }

        // wooden pier: planks over the pond edge and the dock tile, so fishing happens over water
        for tx in [DOCK.0 - 2, DOCK.0 - 1, DOCK.0] {
            let (qx, qy) = (tx as f32 * ts - cam_x, DOCK.1 as f32 * ts - cam_y);
            draw_rectangle(qx, qy + ts * 0.2, ts, ts * 0.6, Color::new(0.55, 0.38, 0.2, 1.0));
            for k in 1..4 { draw_rectangle(qx + k as f32 * ts * 0.25, qy + ts * 0.2, scale * 0.6, ts * 0.6, Color::new(0.38, 0.25, 0.13, 1.0)); }
        }
        draw_rectangle((DOCK.0 - 2) as f32 * ts - cam_x, DOCK.1 as f32 * ts - cam_y + ts * 0.15, scale * 1.5, ts * 0.7, Color::new(0.3, 0.2, 0.1, 1.0));
        // Windmere's places (story farms): Tobias's rows, the broken bridge
        let windmere = world.layout >= 3;
        let mv = MapView { ts, scale, cam: (cam_x, cam_y) };
        if windmere { let sections = [32, 37, 40].iter().filter(|&&id| world.story.played(id)).count() as u32;
            draw_windmere_ground(&mv, seed, world.season(), world.story.flag(sim::story::FLAG_BRIDGE), sections); draw_gordon(&mv, &world); draw_across(&mv, &world, seed); draw_year_two(&mv, &world, vt as f32); draw_gust_pup(&mv, &world, vt as f32); draw_echo_woods(&mv, &world); draw_quilt(&mv, &world); }

        let a = &world.agent;
        // while fishing the farmer steps out on the pier, not on the grass
        let at_pier = matches!(a.task, Some(Task { act: Act::Fish, .. })) && !a.moving && !walking;
        pier += ((if at_pier { 1.5 } else { 0.0 }) - pier) * (1.0 - (-adt * 8.0).exp());
        if (pier - if at_pier { 1.5 } else { 0.0 }).abs() < 0.01 { pier = if at_pier { 1.5 } else { 0.0 }; }
        let ax = rx - pier;
        let sleeping_inside = matches!(a.task, Some(Task { act: Act::Sleep, .. })) && !a.moving;
        // evening handwork happens indoors too, by the stove
        let indoors = sleeping_inside || matches!(a.task, Some(Task { act: Act::Whittle, .. })) && !a.moving;
        // the farmer steps in through the door (fading) instead of vanishing on the doorstep, and out again at dawn
        let fdt = adt * 4.0;
        farmer_in = if indoors { (farmer_in + fdt).min(1.0) } else { (farmer_in - fdt).max(0.0) };
        let farmer_door = farmer_in > 0.0 && farmer_in < 1.0;
        let (fx, fy) = ((ax * ts - ts * 0.5 - cam_x).round(), (ry * ts - 20.0 * scale - cam_y).round());
        // the fishing animation: cast, wait, reel in, and a fish swung up on a catch
        let catches = a.fish + a.golden;
        let fish_left = match a.task { Some(Task { act: Act::Fish, work, .. }) if at_pier => Some(work - acc), _ => None };
        let fish_pace = speed * sim::TIME_SCALE; // sim seconds per real second
        fishing.update(fish_left, catches, fish_pace, get_time());
        let fv = fishing.view(get_time(), fish_pace);
        // the dog trots after the farmer and waits by the door while they sleep
        // in the story Biscuit keeps to Mira's bench, eyes on the road, until he decides Wren is his
        let following = !world.story.on || world.biscuit_follows();
        let (mut gx, mut gy) = if indoors && following { (HOUSE.0 as f32 + 0.3, HOUSE.1 as f32 + 1.4) } else if world.story.on { world.biscuit_xy() } else { (rx - if a.flip { -0.9 } else { 0.9 }, ry + 0.2) };
        if !world.walkable(gx, gy) { (gx, gy) = (rx, ry); }
        // trotting after Wren he keeps to her trail, so he goes round ponds and over the bridge (never across water)
        let trailing = following && !indoors && world.scene_now().is_none();
        if dog_trail.back().is_none_or(|p: &(f32, f32)| (p.0 - rx).hypot(p.1 - ry) > 0.5) { dog_trail.push_back((rx, ry)); }
        while dog_trail.len() > 40 || dog_trail.front().is_some_and(|p| (p.0 - dog.0).hypot(p.1 - dog.1) < 0.4) { dog_trail.pop_front(); }
        if trailing && (gx - dog.0).hypot(gy - dog.1) > 1.5 {
            if let Some(&p) = dog_trail.front() { (gx, gy) = p; }
        } else if (gx - dog.0).hypot(gy - dog.1) <= 1.5 { dog_trail.clear(); }
        let (ddx, ddy) = (gx - dog.0, gy - dog.1);
        let dd = (ddx * ddx + ddy * ddy).sqrt();
        let dog_running = dd > 0.35;
        if dd > 20.0 { dog = (gx, gy); } else if dog_running {
            let step = (4.2 * adt).min(dd);
            dog.0 += ddx / dd * step; dog.1 += ddy / dd * step;
            if ddx.abs() > 0.02 { dog_flip = ddx < 0.0; }
        }

        // 1b. Reflections: trees, rocks and buildings standing on a shore show upside down in the water below them,
        // rippling a little (fainter on ice).
        for y in ty0.saturating_sub(1)..y_end.saturating_sub(1) {
            for x in tx0..x_end {
                let t = world.tile(x, y);
                let below = |k: usize| y + k < MAP_H && world.tile(x, y + k) == Tile::Pond;
                if !below(1) { continue; }
                let th = sim::terrain::tile_hash(x, y, seed);
                let (idx, flip, left) = match t {
                    Tile::Tree => (if winter_trees { S_BARE } else { S_TREES } + sim::terrain::tree_kind(x, y, seed) as usize * TREE_VARIANTS + (th >> 3) as usize % TREE_VARIANTS, (th >> 5).is_multiple_of(2), x as f32),
                    Tile::Rock => (S_ROCKS + (th >> 3) as usize % ROCK_VARIANTS, (th >> 6).is_multiple_of(2), x as f32),
                    Tile::Apple { ripe } => (if ripe { S_APPLE_RIPE } else if winter_trees { S_BARE_SMALL } else { S_APPLE }, false, x as f32),
                    _ => match sim::ALL_BUILDINGS.iter().find(|b| b.tile() == t && b.site() == (x, y)).and_then(|b| bld_pic(*b)) {
                        Some(pic) => (S_BLD + pic, false, x as f32),
                        None => continue,
                    },
                };
                let r = rects[idx];
                let deep = (1..=3).take_while(|k| below(*k)).count() as f32;
                let hh = r.h.min(deep * TILE as f32);
                let (px, py) = (left * ts - cam_x, (y + 1) as f32 * ts - cam_y);
                let a = if icy { 0.12 } else { 0.3 };
                for band in 0..(hh as usize).div_ceil(2) {
                    // two pixel rows at a time, each shifted by the ripple
                    let ry = band as f32 * 2.0;
                    let wob = ((vt as f32 * 2.0 + ry * 0.7).sin() * if icy { 0.0 } else { 0.6 }).round() * scale;
                    let src = Rect::new(r.x, r.y + r.h - ry - 2.0, r.w, 2.0);
                    draw_texture_ex(atlas, px + wob, py + ry * scale, Color::new(0.75, 0.88, 1.0, a), DrawTextureParams {
                        source: Some(src), dest_size: Some(vec2(r.w * scale, 2.0 * scale)), flip_x: flip, flip_y: true, ..Default::default()
                    });
                }
            }
        }

        // which way the farmer faces: from behind while walking mostly up the screen
        {
            let (dx, dy) = (rx - last_pos.0, ry - last_pos.1);
            if walking && dx.hypot(dy) > 1e-4 { facing_up = dy < 0.0 && dy.abs() > dx.abs() * 1.2; }
            last_pos = (rx, ry);
        }
        let mut rod_tip: Option<Vec2> = None;
        let mut build_progress = 0.0f32;

        // 2. Everything that stands up, drawn back to front (by where it touches the ground), each on its shadow.
        let mut objs: Vec<(f32, Obj)> = Vec::with_capacity(256);
        // a building stands on its bottom-left tile and reaches up to 2 tiles right and 3 up, and low sun throws
        // shadows a few tiles sideways, so look that far past the view's edges or they would pop in
        for y in ty0..(y_end + 1).min(MAP_H) {
            for x in tx0.saturating_sub(4)..(x_end + 4).min(MAP_W) {
                if !matches!(world.tile(x, y), Tile::Grass | Tile::Flower | Tile::Soil | Tile::Crop { .. } | Tile::Pond | Tile::Path | Tile::Garden | Tile::Wall) {
                    objs.push((y as f32 + 0.6, Obj::Tile(x, y)));
                }
            }
        }
        // the story's farm already has Mira's bench (the first decor spot)
        for i in 0..(world.agent.decor as usize).max(world.story.on as usize) { objs.push((decor_site(i).1 as f32 + 0.6, Obj::Decor(i))); }
        // wild animals around the view, the village and its people
        let view = (cam_x / ts, cam_y / ts, (cam_x + view_w) / ts, (cam_y + view_h) / ts);
        let night_now = darkness(world.phase()) > 0.35;
        // in short slices, so a fast game speed moves them as far as it should without skipping over water or walls
        let slices = (adt / 0.1).ceil().max(1.0);
        for _ in 0..slices as usize { update_critters(&mut critters, &world, view, [(rx, ry), dog], adt / slices, night_now, icy); }
        for (i, c) in critters.iter().enumerate() { objs.push((c.y, Obj::Critter(i))); }
        let in_view = |x: f32, y: f32| x > view.0 - 4.0 && x < view.2 + 4.0 && y > view.1 - 1.0 && y < view.3 + 4.0;
        for (i, &(vx, vy, _)) in village.iter().enumerate() { if in_view(vx as f32, vy as f32) { objs.push((vy as f32 + 0.6, Obj::Village(i))); } }
        if windmere {
            // Tobias's cottage, the Whistler, and the greenhouse ruin until Wren rebuilds it
            let gh = Building::Greenhouse.site();
            for (k, (x, y)) in [(0u8, sim::terrain::TOBIAS), (1, sim::terrain::WHISTLER), (2, gh), (3, sim::terrain::NORTH_SHORE), (4, sim::terrain::OLD_WELL)] {
                if k == 2 && (!world.story.on || world.has(Building::Greenhouse)) { continue; }
                if in_view(x as f32, y as f32) { objs.push((y as f32 + 0.6, Obj::Place(k))); }
            }
        }
        // villagers head home at dusk (or when a storm comes) and go in through their own door; out again by day
        let home_time = darkness(world.phase()) > 0.25 || world.storm_now();
        for v in villagers_out.iter_mut() { v.advance(adt, home_time); }
        let mut villagers: Vec<_> = villagers_out.iter().filter_map(|v| v.at()).collect();
        // a story speaker from the village waits at their spot for the scene (Ezra by the post office)
        // (and Bea and Pip on the square, Tobias in his field or beside Wren): standing, facing Wren
        // each in their own look
        let folk_from = villagers.len();
        let mut folk_looks = Vec::new();
        for (who, look) in STORY_FOLK {
            if let Some((x, y)) = world.speaker_xy(who) { villagers.push((x, y, false, x > rx, 0, 1.0)); folk_looks.push(look); }
        }
        let doors_open: Vec<(f32, f32)> = villagers_out.iter().filter_map(|v| v.at_door()).collect();
        for (i, v) in villagers.iter().enumerate() { if in_view(v.0, v.1) { objs.push((v.1, Obj::Villager(i))); } }
        // a building going up: the farmer is on the way to its site or at work there
        if let Some(Task { act: Act::Build, target, work }) = world.agent.task {
            if let Some(b) = sim::ALL_BUILDINGS.iter().copied().find(|b| b.site() == target && !world.has(*b)) {
                let at_work = !world.agent.moving;
                build_progress = if at_work { (1.0 - work / 6.0).clamp(0.0, 1.0) } else { 0.0 };
                objs.push((target.1 as f32 + 0.6, Obj::Building(b)));
            }
        }
        // festival days: the village square fills with stalls and dancing villagers
        // (the stalls stay up all the festival day; the dancers drift home as night falls)
        let festival = (world.festival_today() || world.fishing_festival_today() || world.flower_festival_today()) && !world.raining_now();
        let dancers = ((0.35 - darkness(world.phase())) / 0.15).clamp(0.0, 1.0);
        let square = village.iter().find(|v| v.2 == 2).map(|v| (v.0 as f32 + 0.5, v.1 as f32 + 0.5)).unwrap_or((0.0, 0.0));
        if festival && in_view(square.0, square.1) {
            for i in 0..2 { objs.push((square.1 + 1.6, Obj::Stall(i))); }
            for i in (0..7).filter(|_| dancers > 0.0) { let a = i as f32 / 7.0 * std::f32::consts::TAU + vt as f32 * 0.3; objs.push((square.1 + 2.0 + a.sin() * 1.1, Obj::Reveller(i))); }
        }
        // the soft contact shadow under everything; the light pass adds the one the sun casts
        let shade = (1.0 - darkness(world.phase())) * 0.6;
        // the cow grazes beside the barn by day (render-only); in winter she stays inside
        // at dusk she ambles back to the barn doors and goes in (and comes out again in the morning)
        let cow_home = winter || snow > 0.3 || darkness(world.phase()) >= 0.4;
        let cdt = adt * 0.2;
        cow_in = if cow_home { (cow_in + cdt).min(1.0) } else { (cow_in - cdt).max(0.0) };
        let cow = if world.has(Building::Barn) && cow_in < 1.0 {
            let (bx, by) = Building::Barn.site();
            let t = vt as f32 * 0.15;
            let graze = (bx as f32 + t.sin() * 1.1 + 1.0, by as f32 + 0.9);
            let k = (cow_in / 0.8).min(1.0);
            let k = k * k * (3.0 - 2.0 * k);
            let (door_x, door_y) = (bx as f32 + 1.0, by as f32 + 0.35);
            let p = (graze.0 + (door_x - graze.0) * k, graze.1 + (door_y - graze.1) * k);
            let walking_in = cow_in > 0.0 && (door_x - graze.0).abs() > 0.05;
            let flip = if walking_in { (door_x - graze.0 < 0.0) == cow_home } else { t.cos() < 0.0 };
            objs.push((p.1 + 0.95, Obj::Cow));
            Some((p.0, p.1, flip, ((1.0 - cow_in) / 0.2).min(1.0)))
        } else { None };
        // chickens peck around the coop
        // (at dusk they roam less and less and huddle by the coop door through the night)
        let (ccx, ccy) = Building::Coop.site();
        let roam = 1.0 - darkness(world.phase());
        let chickens: Vec<(f32, f32, bool)> = (0..world.chickens as usize).map(|i| {
            let t = vt as f32 * 0.4 + i as f32 * 2.1;
            let ox = t.sin() * 0.9 * roam + (hash(i, 3) % 7) as f32 * 0.1 - 0.3;
            let oy = (t * 0.7).cos() * 0.6 * roam + 0.9;
            (ccx as f32 + 0.5 + ox, ccy as f32 + oy, t.cos() < 0.0)
        }).collect();
        for (i, c) in chickens.iter().enumerate() { objs.push((c.1 + 0.9, Obj::Chicken(i))); }
        if farmer_in < 1.0 { objs.push((ry + 0.25, Obj::Farmer)); }
        objs.push((dog.1 + 0.3, Obj::Dog));
        if snow > 0.5 { objs.push((HOUSE.1 as f32 + 1.95, Obj::Snowman)); }
        objs.sort_by(|p, q| p.0.total_cmp(&q.0));

        // an open cottage door (the 48x48 house pictures share one door): the lamp-lit room shows through
        let open_door = |left: f32, top: f32| {
            let glow = darkness(world.phase()) / 0.6;
            let room = Color::new(0.28 + 0.62 * glow, 0.17 + 0.47 * glow, 0.09 + 0.2 * glow, 1.0);
            draw_rectangle(left + 20.0 * scale, top + 32.0 * scale, 8.0 * scale, 12.0 * scale, room);
            marks.borrow_mut().push(Mark::Glow(Rect::new(left + 20.0 * scale, top + 32.0 * scale, 8.0 * scale, 12.0 * scale), glow));
            draw_rectangle(left + 20.0 * scale, top + 32.0 * scale, 2.0 * scale, 12.0 * scale, Color::new(0.45, 0.3, 0.17, 1.0));
        };
        // the panes that glow after dark, painted on a building's picture (`left`, `top` on screen) right after it
        let lit = lit_windows(&world, sleeping_inside);
        let glow = (darkness(world.phase()) * 2.2).min(0.95);
        let panes = |left: f32, top: f32, r: Rect| {
            for &(_, _, (x, y), (w, h), _) in &lit {
                let p = Rect::new((x * ts - cam_x).round(), (y * ts - cam_y).round(), w * ts, h * ts);
                if !Rect::new(left, top, r.w * scale, r.h * scale).contains(p.center()) { continue; }
                draw_rectangle(p.x, p.y, p.w, p.h, Color::new(1.0, 0.80, 0.42, glow));
                // brighter towards the lamp inside, with the bars of the window across
                draw_rectangle(p.x + scale, p.y + p.h - 2.0 * scale, p.w - 2.0 * scale, 2.0 * scale, Color::new(1.0, 0.93, 0.66, glow));
                draw_rectangle(p.x + ((p.w / scale / 2.0).floor()) * scale, p.y, scale, p.h, Color::new(0.55, 0.33, 0.16, glow));
                marks.borrow_mut().push(Mark::Glow(p, glow));
            }
        };
        // a turning sail, from the hub (hx, hy), standing on the line `base`
        let sail_shadow = |c: [Vec2; 4], base: f32| marks.borrow_mut().push(Mark::Cast(c, base));
        standing.set(true);
        for (_, o) in &objs {
            match *o {
                Obj::Tile(x, y) => {
                    let (px, py) = (x as f32 * ts - cam_x, y as f32 * ts - cam_y);
                    let t = world.tile(x, y);
                    let th = sim::terrain::tile_hash(x, y, seed);
                    // a soft shadow where it meets the ground; buildings get one as wide as their footprint
                    let wide = sim::ALL_BUILDINGS.iter().find(|b| b.tile() == t && b.site() == (x, y)).map(|b| b.footprint().0 as f32);
                    let (wx, ww) = if t == Tile::House { (px - ts, 3.0) } else { (px, wide.unwrap_or(1.0)) };
                    let (rx, ry) = match t { Tile::Tree => (0.42, 0.13), Tile::Rock | Tile::Sapling | Tile::Lantern | Tile::Scarecrow => (0.3, 0.09), _ => (0.5 * ww, 0.16) };
                    draw_ellipse(wx + ts * 0.5 * ww, py + ts * 0.88, rx * ts, ry * ts, 0.0, Color::new(0.05, 0.08, 0.1, 0.28 * shade));
                    // a building picture stands on the bottom-left tile of its footprint
                    let bld = |i: usize, left: f32| { let r = rects[S_BLD + i]; let top = py + ts - r.h * scale; draw(S_BLD + i, left, top, false); panes(left, top, r); top };
                    match t {
                        Tile::House => {
                            let top = bld(world.agent.house_lvl.min(3) as usize, px - ts);
                            if farmer_door { open_door(px - ts, top); }
                            let (px, py) = (px - ts, top);
                            if world.agent.flag {
                                // flagpole on the roof, the cloth ripples in the wind
                                let t = flag_ph;
                                draw_rectangle(px + 13.0 * scale, py + 1.0 * scale, scale, 9.0 * scale, Color::new(0.35, 0.25, 0.2, 1.0));
                                for i in 0..5 {
                                    draw_rectangle(px + (14 + i) as f32 * scale, py + 1.0 * scale + (t + i as f32 * 0.8).sin() * 0.6 * scale, scale, 3.0 * scale, Color::new(0.9, 0.25 + 0.1 * i as f32 * 0.5, 0.2, 1.0));
                                }
                            }
                            if world.agent.vane {
                                // weathervane on the ridge: the cock turns slowly to show where the wind blows
                                let sway = vane;
                                let c = Color::new(0.2, 0.2, 0.25, 1.0);
                                draw_rectangle(px + 26.0 * scale, py - 1.0 * scale, scale, 5.0 * scale, c);
                                draw_rectangle(px + (24.0 + sway) * scale, py - 2.0 * scale, 5.0 * scale, scale, c);
                                draw_rectangle(px + (28.0 + sway) * scale, py - 3.0 * scale, scale, 2.0 * scale, Color::new(0.8, 0.3, 0.2, 1.0));
                            }
                        }
                        Tile::Tree => {
                            let kind = sim::terrain::tree_kind(x, y, seed) as usize;
                            let slot = kind * TREE_VARIANTS + (th >> 3) as usize % TREE_VARIANTS;
                            let flip = (th >> 5).is_multiple_of(2);
                            // a flipped picture leans the other way, so flip the lean too: the wind blows east
                            let lean = if flip { -gust(x, y) } else { gust(x, y) };
                            // bare branches stand still in winter
                            let idx = if winter_trees { S_BARE + slot } else { swayed(S_TREES + slot, slot, lean) };
                            draw(idx, px, py + ts - rects[idx].h * scale, flip);
                        }
                        Tile::Rock => draw(S_ROCKS + (th >> 3) as usize % ROCK_VARIANTS, px, py, (th >> 6).is_multiple_of(2)),
                        Tile::Chest => draw(S_CHEST, px, py, false),
                        Tile::Greenhouse => {
                            bld(sprites_bld::GREENHOUSE, px);
                            // its beds, seen through the front glass: half-size plants in a row along the bottom
                            for (i, b) in world.greenhouse.iter().enumerate() {
                                let Tile::Crop { growth, kind } = *b else { continue };
                                let idx = if growth < 0.8 { S_SPROUT } else if growth < RIPE { S_LEAFY } else { match kind { CropKind::Potato => S_POTATO, _ => S_CARROT } };
                                let r = rects[idx];
                                draw_texture_ex(atlas, px + i as f32 * ts * 0.5, py + ts - r.h * scale * 0.5 - 2.0 * scale, Color::new(0.9, 1.0, 0.92, 0.9),
                                    DrawTextureParams { source: Some(r), dest_size: Some(vec2(r.w * scale * 0.5, r.h * scale * 0.5)), ..Default::default() });
                            }
                        }
                        Tile::Coop => { bld(sprites_bld::COOP, px); }
                        Tile::Fence => draw(S_FENCE, px, py, false),
                        Tile::Lantern => {
                            let top = bld(sprites_bld::LANTERN, px);
                            if glow > 0.05 { marks.borrow_mut().push(Mark::Glow(Rect::new(px + 5.0 * scale, top + 4.0 * scale, 6.0 * scale, 6.0 * scale), glow)); }
                        }
                        Tile::Beehive => draw(S_BEEHIVE, px, py, false),
                        Tile::Barn => { bld(sprites_bld::BARN, px); }
                        Tile::Scarecrow => draw(S_SCARECROW, px, py, false),
                        Tile::Sapling => draw(S_SAPLING, px, py, false),
                        Tile::Apple { ripe: false } if winter_trees => draw(S_BARE_SMALL, px, py, false),
                        Tile::Apple { ripe } => draw(swayed(if ripe { S_APPLE_RIPE } else { S_APPLE }, SWAY_APPLE + usize::from(ripe), gust(x, y)), px, py, false),
                        Tile::Market => { bld(sprites_bld::MARKET, px); }
                        Tile::Well => { bld(sprites_bld::WELL, px); }
                        Tile::Windmill => {
                            // four lattice sails turn on the hub at the speed the wind gives them (see sail_ang)
                            let top = bld(sprites_bld::WINDMILL, px);
                            let (hx, hy) = (px + sprites_bld::MILL_HUB.0 * scale, top + sprites_bld::MILL_HUB.1 * scale);
                            let turn = sail_ang;
                            let wood = Color::new(0.36, 0.24, 0.15, 1.0);
                            let cloth = Color::new(0.93, 0.9, 0.82, 1.0);
                            for k in 0..4 {
                                let a = turn + k as f32 * std::f32::consts::FRAC_PI_2;
                                let (c, s) = (a.cos(), a.sin());
                                let at = |r: f32, side: f32| vec2(hx + (c * r - s * side) * scale, hy + (s * r + c * side) * scale);
                                draw_triangle(at(5.0, 0.5), at(21.0, 0.5), at(21.0, 5.0), cloth);
                                draw_triangle(at(5.0, 0.5), at(21.0, 5.0), at(5.0, 4.0), cloth);
                                sail_shadow([at(5.0, 0.5), at(21.0, 0.5), at(21.0, 5.0), at(5.0, 4.0)], py + ts);
                                for r in [9.0, 13.0, 17.0] { let (p, q) = (at(r, 0.5), at(r, 4.6)); draw_line(p.x, p.y, q.x, q.y, scale * 0.5, wood); }
                                let (p, q) = (at(0.0, 0.0), at(22.0, 0.0));
                                draw_line(p.x, p.y, q.x, q.y, scale * 1.2, wood);
                            }
                            draw_circle(hx, hy, scale * 1.5, Color::new(0.25, 0.16, 0.1, 1.0));
                        }
                        _ => {}
                    }
                }
                Obj::Decor(i) => {
                    // garden decor the farmer bought after the weathervane; the fountain sparkles
                    let (dx, dy) = decor_site(i);
                    let (px, py) = (dx as f32 * ts - cam_x, dy as f32 * ts - cam_y);
                    draw_ellipse(px + ts * 0.5, py + ts * 0.88, 0.4 * ts, 0.12 * ts, 0.0, Color::new(0.05, 0.08, 0.1, 0.25 * shade));
                    draw(S_DECOR + i, px, py, false);
                    if i == 2 && !winter && (vt * 3.0).fract() < 0.5 {
                        draw_rectangle(px + 7.0 * scale, py + scale, scale, scale, Color::new(0.85, 0.95, 1.0, 0.9));
                    }
                }
                Obj::Cow => if let Some((cx, cy, flip, alpha)) = cow {
                    draw_ellipse(cx * ts - cam_x + ts * 0.5, cy * ts - cam_y + ts * 0.9, 0.4 * ts, 0.1 * ts, 0.0, Color::new(0.05, 0.08, 0.1, 0.22 * shade * alpha));
                    draw_a(S_COW, cx * ts - cam_x, cy * ts - cam_y, flip, alpha);
                }
                Obj::Chicken(i) => {
                    let (cx, cy, flip) = chickens[i];
                    draw(S_CHICKEN, cx * ts - cam_x, cy * ts - cam_y, flip);
                }
                Obj::Farmer => {
                    // soft shadow under the farmer, fainter at night
                    let fa = 1.0 - farmer_in;
                    draw_ellipse(ax * ts - cam_x, a.y * ts - cam_y + 0.3 * ts, 0.3 * ts, 0.1 * ts, 0.0, Color::new(0.0, 0.0, 0.0, 0.25 * shade * fa));
                    // legs step in real time (a little quicker when the clock runs fast), not on sim steps
                    let frame = if walking { 1 + (walk_clock as usize % 2) } else { 0 };
                    // working (digging, chopping, casting) is a quick up-and-down bob
                    let busy = !a.moving && !walking && matches!(a.task, Some(Task { act: Act::Till | Act::Plant | Act::Harvest | Act::Chop | Act::Mine | Act::Fish | Act::Garden | Act::Build, .. }));
                    // work debris at the target tile: dirt, wood chips, stone dust or water drops
                    if let (true, Some(task)) = (busy && !at_pier, a.task) {
                        let col = match task.act { Act::Chop => Color::new(0.65, 0.45, 0.25, 1.0), Act::Mine => Color::new(0.7, 0.7, 0.72, 1.0), Act::Fish => Color::new(0.6, 0.8, 1.0, 1.0), _ => Color::new(0.5, 0.35, 0.2, 1.0) };
                        let (bx, by) = ((task.target.0 as f32 + 0.5) * ts - cam_x, (task.target.1 as f32 + 0.6) * ts - cam_y);
                        let t = vt as f32 * 3.0;
                        for i in 0..4 {
                            let f = (t + i as f32 * 0.25).fract();
                            let dir = if i % 2 == 0 { 1.0 } else { -1.0 } * (0.4 + (i / 2) as f32 * 0.5);
                            draw_rectangle(bx + dir * f * 0.6 * ts, by - (f * (1.0 - f)) * 1.6 * ts, scale, scale, Color { a: 1.0 - f, ..col });
                        }
                    }
                    let bob = if busy && !at_pier { (vt as f32 * 12.0).sin().abs() * 1.5 * scale } else { 0.0 };
                    let pose = if busy && at_pier { fv.pose } else { None };
                    let body = match pose {
                        Some(p) => S_LIFE + sprites_life::FISHING + p,
                        None if facing_up && !busy => S_LIFE + sprites_life::BACK + frame,
                        None => S_FARMER + frame,
                    };
                    draw_a(body, fx, fy - bob - farmer_in * 0.3 * ts, a.flip, fa);
                    // the tool for the job in hand: swung while working, held while walking to it
                    if let Some(k) = a.task.and_then(|t| tool_for(t.act)) {
                        let t = vt as f32;
                        let swing = if !busy { 0.35 } else {
                            match k {
                                sprites_life::HOE | sprites_life::AXE | sprites_life::PICK | sprites_life::HAMMER => -0.9 + 1.5 * (1.0 - (t * 1.9).fract()).powi(2),
                                sprites_life::CAN => 0.7 + (t * 3.0).sin() * 0.1,
                                sprites_life::ROD => fv.swing,
                                _ => (t * 4.0).sin() * 0.2,
                            }
                        };
                        let (hx, hy) = pose.map_or((13.0, 17.0), |p| sprites_life::FISH_HAND[p]);
                        let hx = if a.flip { 16.0 - hx } else { hx };
                        let (hand, rot) = (vec2(fx + hx * scale, fy - bob + hy * scale), if a.flip { -swing } else { swing });
                        let r = rects[S_LIFE + sprites_life::TOOL + k];
                        let (gx, gy) = sprites_life::GRIP;
                        let gx = if a.flip { 16.0 - gx } else { gx };
                        draw_texture_ex(atlas, hand.x - gx * scale, hand.y - gy * scale, WHITE, DrawTextureParams {
                            source: Some(r), dest_size: Some(vec2(r.w * scale, r.h * scale)), flip_x: a.flip, rotation: rot, pivot: Some(hand), ..Default::default()
                        });
                        if k == sprites_life::ROD { rod_tip = Some(hand + Vec2::from_angle(rot).rotate(vec2(if a.flip { -10.5 } else { 10.5 }, -12.5) * scale)); }
                    }
                    // out in the rain the farmer holds up a little red umbrella
                    if world.raining_now() && !busy {
                        let (ux, uy) = (fx + (if a.flip { 5.0 } else { 11.0 }) * scale, fy - bob);
                        draw_line(ux, uy + 4.0 * scale, ux, uy + 10.0 * scale, scale * 0.8, Color::new(0.3, 0.2, 0.15, 1.0));
                        draw_triangle(vec2(ux - 6.0 * scale, uy + 4.0 * scale), vec2(ux + 6.0 * scale, uy + 4.0 * scale), vec2(ux, uy - 1.0 * scale), Color::new(0.85, 0.2, 0.2, 1.0));
                        draw_line(ux - 6.0 * scale, uy + 4.0 * scale, ux + 6.0 * scale, uy + 4.0 * scale, scale * 0.8, Color::new(0.95, 0.85, 0.85, 1.0));
                    }
                }
                Obj::Dog => {
                    let bob = if dog_running { (vt as f32 * 14.0).sin().abs() * 1.5 * scale } else { 0.0 };
                    draw_ellipse(dog.0 * ts - cam_x, dog.1 * ts - cam_y + 0.3 * ts, 0.25 * ts, 0.08 * ts, 0.0, Color::new(0.0, 0.0, 0.0, 0.2 * shade));
                    draw(S_DOG, dog.0 * ts - ts * 0.5 - cam_x, dog.1 * ts - 0.6 * ts - cam_y - bob, dog_flip);
                    // a little heart floats up when the dog has caught up with the farmer and they both stand still
                    if !dog_running && !a.moving && !sleeping_inside {
                        let age = (vt as f32 * 0.5).fract();
                        let (hx, hy) = (dog.0 * ts - cam_x + (age * 9.0).sin() * 2.0 * scale, dog.1 * ts - 0.7 * ts - cam_y - age * 0.6 * ts);
                        let c = Color::new(0.95, 0.3, 0.4, 1.0 - age);
                        draw_circle(hx - scale, hy, scale * 1.2, c);
                        draw_circle(hx + scale, hy, scale * 1.2, c);
                        draw_triangle(vec2(hx - 2.2 * scale, hy + 0.4 * scale), vec2(hx + 2.2 * scale, hy + 0.4 * scale), vec2(hx, hy + 2.8 * scale), c);
                    }
                }
                Obj::Critter(i) => {
                    let c = &critters[i];
                    let moving = (c.tx - c.x).hypot(c.ty - c.y) > 0.05;
                    let tick = (vt * if c.running { 10.0 } else { 5.0 }) as usize % 2;
                    let (idx, w, h) = match c.kind {
                        Kind::Rabbit => (sprites_life::RABBIT + if moving { tick } else { 0 }, 1.0, 1.0),
                        Kind::Deer => (sprites_life::DEER + usize::from(!moving && c.rest > 0.0 && (vt * 0.3 + c.x as f64).fract() < 0.7), 2.0, 2.0),
                        Kind::Duck => (sprites_life::DUCK + (vt * 1.5) as usize % 2, 1.0, 1.0),
                        Kind::Fox => (sprites_life::FOX + if moving { tick } else { 0 }, 1.0, 1.0),
                    };
                    let (px, py) = ((c.x - w / 2.0) * ts - cam_x, (c.y - h + 0.15) * ts - cam_y);
                    if c.kind != Kind::Duck { draw_ellipse(c.x * ts - cam_x, c.y * ts - cam_y, 0.28 * w * ts, 0.07 * ts, 0.0, Color::new(0.0, 0.0, 0.0, 0.2 * shade)); }
                    draw(S_LIFE + idx, px, py, c.flip);
                }
                Obj::Village(i) => {
                    let (vx, vy, kind) = village[i];
                    let (px, py) = (vx as f32 * ts - cam_x, (vy + 1) as f32 * ts - cam_y);
                    if kind == 4 { if windmere { draw_rumor_board(px, py, scale, 2 + world.story.open_jobs() as usize); } continue; }
                    let (idx, wide) = match kind { 0 | 1 => (S_LIFE + sprites_life::VHOUSE + kind as usize, 3.0), 2 => (S_BLD + sprites_bld::WELL, 1.0), _ => (S_LIFE + sprites_life::SIGN, 1.0) };
                    draw_ellipse(px + wide * ts * 0.5, py - ts * 0.12, wide * ts * 0.5, 0.16 * ts, 0.0, Color::new(0.05, 0.08, 0.1, 0.28 * shade));
                    let r = rects[idx];
                    draw(idx, px, py - r.h * scale, false);
                    if kind < 2 && doors_open.iter().any(|d| (d.0 - (vx as f32 + 1.5)).abs() < 0.1 && (d.1 - (vy as f32 + 1.2)).abs() < 0.1) {
                        open_door(px, py - r.h * scale);
                    }
                    if kind == 3 {
                        let size = 6.0 * scale;
                        let name = if windmere { "Millbrook" } else { "Village" };
                        let tw = measure_text(name, None, size as u16, 1.0).width;
                        draw_text(name, px + 8.0 * scale - tw / 2.0, py - r.h * scale + 10.0 * scale, size, Color::new(0.25, 0.15, 0.08, 1.0));
                    }
                    if let Some(name) = sim::terrain::shop(i).filter(|_| windmere) { draw_shop_sign(name, px, py - r.h * scale, scale); }
                }
                Obj::Place(k) => {
                    // tinted like an old picture: the Whistler weathered grey, the greenhouse ruin faded
                    let tinted = |idx: usize, x: f32, y: f32, c: Color| {
                        let r = rects[idx];
                        draw_texture_ex(atlas, x, y, c, DrawTextureParams { source: Some(r), dest_size: Some(vec2(r.w * scale, r.h * scale)), ..Default::default() });
                    };
                    match k {
                        0 => {
                            let (x, y) = sim::terrain::TOBIAS;
                            let (px, py) = (x as f32 * ts - cam_x, (y + 1) as f32 * ts - cam_y);
                            let idx = S_LIFE + sprites_life::VHOUSE + 1;
                            draw_ellipse(px + 1.5 * ts, py - ts * 0.12, 1.5 * ts, 0.16 * ts, 0.0, Color::new(0.05, 0.08, 0.1, 0.28 * shade));
                            draw(idx, px, py - rects[idx].h * scale, false);
                        }
                        1 => {
                            let (x, y) = sim::terrain::WHISTLER;
                            let (px, py) = (x as f32 * ts - cam_x, (y + 1) as f32 * ts - cam_y);
                            let idx = S_BLD + sprites_bld::WINDMILL;
                            let top = py - rects[idx].h * scale;
                            tinted(idx, px, top, Color::new(0.72, 0.7, 0.68, 1.0));
                            // sails stopped long ago: bare lattice, one arm snapped short; the door boarded up
                            let (hx, hy) = (px + sprites_bld::MILL_HUB.0 * scale, top + sprites_bld::MILL_HUB.1 * scale);
                            let wood = Color::new(0.33, 0.26, 0.2, 1.0);
                            let rag = Color::new(0.72, 0.68, 0.6, 1.0);
                            // mended (Wake the Whistler): four full arms with gingham sails; turning once the first flour is ground
                            let mended = world.story.on && world.story.played(51);
                            let (gingham, gingham2) = (Color::new(0.93, 0.9, 0.82, 1.0), Color::new(0.8, 0.45, 0.42, 1.0));
                            if mended {
                                let turn = if world.story.played(25) { sail_ang } else { 0.35 };
                                for kk in 0..4 {
                                    let a = turn + kk as f32 * std::f32::consts::FRAC_PI_2;
                                    let (c, s) = (a.cos(), a.sin());
                                    let at = |r: f32, side: f32| vec2(hx + (c * r - s * side) * scale, hy + (s * r + c * side) * scale);
                                    let cloth = if kk % 2 == 0 { gingham } else { gingham2 };
                                    draw_triangle(at(5.0, 0.5), at(21.0, 0.5), at(21.0, 5.0), cloth);
                                    draw_triangle(at(5.0, 0.5), at(21.0, 5.0), at(5.0, 4.0), cloth);
                                    sail_shadow([at(5.0, 0.5), at(21.0, 0.5), at(21.0, 5.0), at(5.0, 4.0)], py);
                                    let (p, q) = (at(0.0, 0.0), at(22.0, 0.0));
                                    draw_line(p.x, p.y, q.x, q.y, scale * 1.2, wood);
                                }
                            }
                            for kk in 0..4 { if mended { break; }
                                let a = 0.35 + kk as f32 * std::f32::consts::FRAC_PI_2;
                                let len = if kk == 2 { 9.0 } else { 21.0 };
                                let (c, s) = (a.cos(), a.sin());
                                // a torn scrap of sailcloth still hangs on two arms
                                if kk % 2 == 1 {
                                    let at = |r: f32, side: f32| vec2(hx + (c * r - s * side) * scale, hy + (s * r + c * side) * scale);
                                    draw_triangle(at(6.0, 0.5), at(15.0, 0.5), at(10.0, 4.5), rag);
                                }
                                draw_line(hx, hy, hx + c * len * scale, hy + s * len * scale, scale * 1.6, wood);
                                for r in [9.0f32, 15.0, 21.0] { if r <= len { let (p, q) = ((hx + (c * r) * scale, hy + (s * r) * scale), (hx + (c * r - s * 4.0) * scale, hy + (s * r + c * 4.0) * scale)); draw_line(p.0, p.1, q.0, q.1, scale * 0.5, wood); } }
                            }
                            draw_circle(hx, hy, scale * 1.5, Color::new(0.22, 0.16, 0.12, 1.0));
                            let (dx, dy) = (px + ts - 3.0 * scale, py - 9.0 * scale);
                            // boarded up until Hollis unlocks it (story)
                            if !world.story.flag(story::FLAG_MILL_OPEN) {
                                draw_line(dx, dy, dx + 6.0 * scale, dy + 6.0 * scale, scale * 1.2, wood);
                                draw_line(dx + 6.0 * scale, dy, dx, dy + 6.0 * scale, scale * 1.2, wood);
                            }
                        }
                        3 => {
                            // the north shore: reeds, an overturned boat, a rusty washing line between two posts
                            let (x, y) = sim::terrain::NORTH_SHORE;
                            let (px, py) = (x as f32 * ts - cam_x, (y + 1) as f32 * ts - cam_y);
                            let (green, dry) = (Color::new(0.34, 0.5, 0.26, 1.0), Color::new(0.64, 0.56, 0.32, 1.0));
                            for (i, (dx, h)) in [(-0.8f32, 0.9f32), (-0.65, 1.25), (-0.5, 0.8), (3.3, 1.0), (3.45, 1.3), (3.6, 0.85)].into_iter().enumerate() {
                                let bx = px + (0.5 + dx) * ts;
                                let sway = ((vt as f32 * 0.9 + i as f32).sin()) * 0.04 * ts;
                                draw_line(bx, py - 0.1 * ts, bx + sway + (i as f32 - 2.5) * 0.02 * ts, py - h * ts, scale * 1.1, if i % 2 == 0 { green } else { dry });
                            }
                            // hull: a half-dome of planks, keel up
                            let cx = px + 1.2 * ts;
                            draw_ellipse(cx, py - 0.08 * ts, 1.1 * ts, 0.12 * ts, 0.0, Color::new(0.05, 0.08, 0.1, 0.28 * shade));
                            for k in 0..7 {
                                let f = k as f32 / 7.0;
                                let w = 2.0 * ts * (1.0 - f * f).sqrt();
                                let c = if k % 2 == 0 { Color::new(0.4, 0.3, 0.22, 1.0) } else { Color::new(0.34, 0.25, 0.19, 1.0) };
                                draw_rectangle(cx - w / 2.0, py - (f * 0.5 + 0.1) * ts - 0.07 * ts, w, 0.075 * ts, c);
                            }
                            draw_rectangle(cx - 1.0 * ts, py - 0.12 * ts, 2.0 * ts, 0.05 * ts, Color::new(0.22, 0.16, 0.12, 1.0));
                            // the washing line, sagging, with one grey rag
                            let (a, b) = ((px + 4.1 * ts, py - 1.05 * ts), (px + 6.4 * ts, py - 1.0 * ts));
                            for (p, h) in [(a, 1.05f32), (b, 1.0)] { draw_line(p.0, py - 0.05 * ts, p.0, py - h * ts, scale * 1.5, Color::new(0.3, 0.22, 0.17, 1.0)); }
                            let line = Color::new(0.5, 0.36, 0.3, 1.0);
                            let mut prev = a;
                            for k in 1..=8 {
                                let f = k as f32 / 8.0;
                                let q = (a.0 + (b.0 - a.0) * f, a.1 + (b.1 - a.1) * f + (f * (1.0 - f)) * 0.5 * ts);
                                draw_line(prev.0, prev.1, q.0, q.1, scale * 0.6, line);
                                prev = q;
                            }
                            draw_rectangle(px + 5.1 * ts, py - 0.97 * ts, 0.28 * ts, 0.32 * ts, Color::new(0.72, 0.7, 0.66, 1.0));
                        }
                        4 => {
                            // Mira's old well: a ring of mossy stones, a dark mouth, a broken wooden frame; brambles about
                            let (x, y) = sim::terrain::OLD_WELL;
                            let (px, py) = (x as f32 * ts - cam_x, (y + 1) as f32 * ts - cam_y);
                            let cx = px + 0.5 * ts;
                            draw_ellipse(cx, py - 0.05 * ts, 0.62 * ts, 0.14 * ts, 0.0, Color::new(0.05, 0.08, 0.1, 0.28 * shade));
                            draw_rectangle(cx - 0.5 * ts, py - 0.45 * ts, 1.0 * ts, 0.4 * ts, Color::new(0.5, 0.5, 0.48, 1.0));
                            for k in 0..4 {
                                let sx = cx - 0.5 * ts + k as f32 * 0.25 * ts;
                                draw_rectangle_lines(sx, py - 0.45 * ts, 0.25 * ts, 0.2 * ts, scale * 0.5, Color::new(0.34, 0.34, 0.33, 1.0));
                                draw_rectangle_lines(sx + 0.12 * ts, py - 0.25 * ts, 0.25 * ts, 0.2 * ts, scale * 0.5, Color::new(0.34, 0.34, 0.33, 1.0));
                            }
                            draw_ellipse(cx, py - 0.45 * ts, 0.5 * ts, 0.13 * ts, 0.0, Color::new(0.4, 0.42, 0.38, 1.0));
                            draw_ellipse(cx, py - 0.45 * ts, 0.38 * ts, 0.08 * ts, 0.0, Color::new(0.08, 0.07, 0.08, 1.0));
                            draw_rectangle(cx - 0.42 * ts, py - 0.55 * ts, 0.12 * ts, 0.12 * ts, Color::new(0.36, 0.52, 0.28, 1.0));
                            let wood = Color::new(0.36, 0.27, 0.2, 1.0);
                            draw_line(cx - 0.42 * ts, py - 0.45 * ts, cx - 0.42 * ts, py - 1.25 * ts, scale * 1.4, wood);
                            draw_line(cx + 0.42 * ts, py - 0.45 * ts, cx + 0.42 * ts, py - 0.95 * ts, scale * 1.4, wood);
                            draw_line(cx - 0.48 * ts, py - 1.2 * ts, cx + 0.2 * ts, py - 1.05 * ts, scale * 1.2, wood);
                            // brambles either side, a few dark berries in summer
                            let bramble = Color::new(0.24, 0.38, 0.2, 1.0);
                            for (i, dx) in [-1.1f32, -0.8, 1.6, 1.9].into_iter().enumerate() {
                                let bx = px + (0.5 + dx) * ts;
                                draw_circle(bx, py - 0.25 * ts, 0.28 * ts, bramble);
                                if world.season() == Season::Summer { draw_circle(bx + 0.08 * ts * i as f32 % 0.2, py - 0.32 * ts, scale * 1.2, Color::new(0.25, 0.1, 0.25, 1.0)); }
                            }
                        }
                        _ => {
                            let (x, y) = Building::Greenhouse.site();
                            let (px, py) = (x as f32 * ts - cam_x, (y + 1) as f32 * ts - cam_y);
                            let idx = S_BLD + sprites_bld::GREENHOUSE;
                            let top = py - rects[idx].h * scale;
                            tinted(idx, px, top, Color::new(0.62, 0.66, 0.6, 0.85));
                            // broken panes and a sagging ridge
                            for (bx, by, w, h) in [(6.0, 14.0, 7.0, 5.0), (22.0, 10.0, 6.0, 7.0), (33.0, 16.0, 5.0, 4.0)] {
                                draw_rectangle(px + bx * scale, top + by * scale, w * scale, h * scale, Color::new(0.16, 0.2, 0.17, 0.75));
                            }
                            draw_line(px + 4.0 * scale, top + 8.0 * scale, px + 44.0 * scale, top + 12.0 * scale, scale, Color::new(0.3, 0.27, 0.22, 1.0));
                        }
                    }
                }
                Obj::Villager(i) => {
                    let (x, y, back, left, frame, alpha) = villagers[i];
                    let look = if i >= folk_from { folk_looks[i - folk_from] } else { i % sprites_life::VILLAGER_LOOKS };
                    draw_ellipse(x * ts - cam_x, y * ts - cam_y, 0.28 * ts, 0.08 * ts, 0.0, Color::new(0.0, 0.0, 0.0, 0.22 * shade * alpha));
                    draw_a(S_LIFE + sprites_life::VILLAGER + look * 6 + usize::from(back) * 3 + frame, (x - 0.5) * ts - cam_x, y * ts - 20.0 * scale - cam_y, left, alpha);
                }
                Obj::Building(b) => {
                    // the site: a dug patch with stakes; once work starts the building rises from the ground inside scaffolding
                    let (sx, sy) = b.site();
                    let (w, _) = b.footprint();
                    let (px, by) = (sx as f32 * ts - cam_x, (sy + 1) as f32 * ts - cam_y);
                    let fw = w as f32 * ts;
                    draw_rectangle(px + scale, by - 0.9 * ts, fw - 2.0 * scale, 0.8 * ts, Color::new(0.45, 0.32, 0.2, 0.55));
                    let idx = match bld_pic(b) { Some(p) => S_BLD + p, None => match b { Building::Chest => S_CHEST, Building::Fence => S_FENCE, Building::Beehive => S_BEEHIVE, _ => S_SCARECROW } };
                    let r = rects[idx];
                    if build_progress > 0.0 {
                        let hh = (r.h * build_progress).ceil();
                        draw_texture_ex(atlas, px, by - hh * scale, WHITE, DrawTextureParams {
                            source: Some(Rect::new(r.x, r.y + r.h - hh, r.w, hh)), dest_size: Some(vec2(r.w * scale, hh * scale)), ..Default::default()
                        });
                    }
                    let pole = Color::new(0.5, 0.34, 0.18, 1.0);
                    let top = by - (r.h * build_progress.max(0.25) + 4.0) * scale;
                    for k in 0..=w { draw_rectangle(px + k as f32 * (fw - 2.0 * scale) / w as f32, top, 2.0 * scale, by - top, pole); }
                    if build_progress > 0.0 { draw_rectangle(px - scale, top + 2.0 * scale, fw + 2.0 * scale, 1.5 * scale, pole); }
                    else { draw_line(px, by - 0.5 * ts, px + fw, by - 0.5 * ts, scale * 0.5, Color::new(0.95, 0.95, 0.9, 0.9)); }
                }
                Obj::Stall(i) => {
                    let (x, y) = (square.0 + if i == 0 { -4.5 } else { 2.5 }, square.1 + 1.6);
                    let r = rects[S_BLD + sprites_bld::MARKET];
                    draw(S_BLD + sprites_bld::MARKET, x * ts - cam_x, y * ts - cam_y - r.h * scale + 0.4 * ts, false);
                }
                Obj::Reveller(i) => {
                    // villagers dance in a ring round the well, hopping to the music
                    let a = i as f32 / 7.0 * std::f32::consts::TAU + vt as f32 * 0.3;
                    let (x, y) = (square.0 + a.cos() * 1.8, square.1 + 2.0 + a.sin() * 1.1);
                    let hop = ((vt as f32 * 6.0 + i as f32).sin().abs() * 2.0).round() * scale;
                    let look = i % sprites_life::VILLAGER_LOOKS;
                    draw_ellipse(x * ts - cam_x, y * ts - cam_y, 0.28 * ts, 0.08 * ts, 0.0, Color::new(0.0, 0.0, 0.0, 0.2 * shade * dancers));
                    draw_a(S_LIFE + sprites_life::VILLAGER + look * 6 + usize::from(a.sin() < 0.0) * 3 + 1 + (vt * 4.0) as usize % 2, (x - 0.5) * ts - cam_x, y * ts - 20.0 * scale - cam_y - hop, a.cos() > 0.0, dancers);
                }
                Obj::Snowman => {
                    // a snowman stands by the house all winter
                    let (sx, sy) = ((HOUSE.0 as f32 - 1.2) * ts - cam_x, (HOUSE.1 as f32 + 1.9) * ts - cam_y);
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
            }
        }

        standing.set(false);

        // while the farmer sleeps, little z's float up from the chimney side of the house
        if sleeping_inside {
            let t = vt as f32;
            for i in 0..3 {
                let age = (t * 0.5 + i as f32 / 3.0).fract();
                let (zx, zy) = ((HOUSE.0 as f32 + 0.9) * ts - cam_x + (age * 5.0).sin() * 3.0 * scale, HOUSE.1 as f32 * ts - cam_y - age * 1.6 * ts);
                let px = (10.0 + age * 12.0) * scale / 2.0 + 10.0;
                draw_text("z", zx, zy, px, Color::new(1.0, 1.0, 1.0, 1.0 - age));
            }
        }

        // fishing line, bobber, and a fish swung up on a catch (no splashes: the water stays calm)
        if let Some(tip) = rod_tip {
            let t = vt as f32;
            let to_px = |x: f32, y: f32| vec2(x * ts - cam_x, y * ts - cam_y);
            let spot = to_px(DOCK.0 as f32 - 2.5 + (t * 1.3).sin() * 0.05, DOCK.1 as f32 + 0.5 + (t * 2.0).sin() * 0.04);
            let pier_end = to_px(DOCK.0 as f32 - 2.15, DOCK.1 as f32 + 0.75);
            let line = Color::new(0.92, 0.92, 0.9, 0.85);
            let caught = fishing.catch_age(get_time());
            let (end, sag) = match (fv.bobber, caught) {
                (_, Some(age)) => (tip + vec2((age * 9.0).sin() * 1.5 * scale, 6.0 * scale), 0.0),
                (Bobber::Tip, _) => (tip + vec2((t * 3.0).sin() * scale, 4.0 * scale), 0.0),
                (Bobber::Flying(w), _) => (tip.lerp(spot, ease(w)) - vec2(0.0, (w * std::f32::consts::PI).sin() * 1.1 * ts), 0.0),
                (Bobber::Water { pull }, _) => {
                    // a nibble now and then tugs the bobber under; reeling drags it to the pier, the line taut
                    let nibble = if pull == 0.0 && (t * 0.45).fract() < 0.06 { 1.5 * scale } else { 0.0 };
                    let jerk = if pull > 0.0 { vec2((t * 31.0).sin(), (t * 17.0).cos().max(0.0) * 1.5) * scale } else { Vec2::ZERO };
                    (spot.lerp(pier_end, pull) + vec2(0.0, nibble) + jerk, 0.35 * ts * (1.0 - pull))
                }
            };
            // the line sags in a soft curve while it waits
            let mid = (tip + end) * 0.5 + vec2(0.0, sag);
            let mut p = tip;
            for i in 1..=8 {
                let k = i as f32 / 8.0;
                let q = tip * (1.0 - k) * (1.0 - k) + mid * 2.0 * k * (1.0 - k) + end * k * k;
                draw_line(p.x, p.y, q.x, q.y, scale, line);
                p = q;
            }
            if let Some(age) = caught {
                // the fish hangs from the hook by its mouth, flapping, then drops into the basket
                let r = rects[S_LIFE + sprites_life::ICON + sprites_life::ICON_FISH];
                let fade = ((CATCH_SHOW as f32 - age) / 0.2).clamp(0.0, 1.0);
                let flap = (age * 22.0).sin() * 0.3;
                // the picture's mouth (2, 7.5) sits on the hook; a quarter turn hangs the body below it
                draw_texture_ex(atlas, end.x - 2.0 * scale, end.y - 7.5 * scale, Color::new(1.0, 1.0, 1.0, fade), DrawTextureParams {
                    source: Some(r), dest_size: Some(vec2(r.w * scale, r.h * scale)), rotation: std::f32::consts::FRAC_PI_2 + flap,
                    pivot: Some(end), ..Default::default()
                });
            } else {
                // red and white float
                draw_rectangle(end.x - scale, end.y - scale, 2.0 * scale, scale, Color::new(0.85, 0.2, 0.2, 1.0));
                draw_rectangle(end.x - scale, end.y, 2.0 * scale, scale, Color::new(0.95, 0.95, 0.92, 1.0));
            }
        }

        // Chimney smoke: thicker while the farmer is home or it is cold; drifts with real time.
        {
            let cold = world.season() == Season::Winter || world.is_night();
            let puffs = if sleeping_inside || cold { 6 } else { 3 };
            let (hx, hy) = ((HOUSE.0 - 1) as f32 * ts + 35.5 * scale - cam_x, (HOUSE.1 + 1) as f32 * ts - 48.0 * scale - cam_y);
            for i in 0..puffs {
                let t = ((vt as f32 * 0.35) + i as f32 / puffs as f32).fract(); // 0 = chimney, 1 = gone
                let x = hx + (t * 9.0 + i as f32).sin() * 2.0 * scale + t * (2.0 + wind * 16.0) * wx * scale;
                let y = hy - t * 14.0 * scale;
                let r = (1.0 + t * 2.5) * scale;
                draw_circle(x, y, r, Color::new(0.85, 0.85, 0.88, 0.55 * (1.0 - t)));
            }
        }

        // season tint and weather over the world
        let (wy, wh) = (0.0, screen_height());
        let tint = match world.season() {
            Season::Spring => Color::new(1.0, 0.85, 0.9, 0.06),
            Season::Summer => Color::new(1.0, 0.95, 0.6, 0.06),
            Season::Autumn => Color::new(0.9, 0.5, 0.15, 0.06),
            Season::Winter => Color::new(0.92, 0.95, 1.0, 0.10),
        };
        draw_rectangle(0., wy, screen_width(), wh, tint);
        if world.raining_now() || world.weather == Weather::Snow {
            let snow = world.weather == Weather::Snow;
            let n = if world.storm_now() { 260 } else { 120 };
            for i in 0..n {
                let h = hash(i, 17) as f32;
                let fall = (vt as f32 * if snow { 40. } else { 380. } + h) % wh;
                // the wind drives the drops and flakes along, and slants the rain
                let x = (h * 0.37 + drift * if snow { 30. } else { 120. } + (fall * wind * wx * 0.4)).rem_euclid(screen_width());
                if snow { draw_rectangle(x, wy + fall, scale, scale, WHITE); }
                else { draw_line(x, wy + fall, x + wind * wx * 7.0, wy + fall + 9.0f32.max(3.0 * scale), scale, Color::new(0.75, 0.85, 1.0, 0.6)); }
            }
        }

        // frost creeps in from the screen edges when the air is below freezing, thickest at night
        if world.temperature() < 0.5 {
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
                let (sx, sy) = (px * ts - cam_x, py * ts - cam_y);
                draw_ellipse(sx, sy, 3.2 * scale, 2.6 * scale, 0.0, Color::new(0.95, 0.5, 0.1, 1.0));
                draw_ellipse(sx, sy, 1.4 * scale, 2.6 * scale, 0.0, Color::new(0.8, 0.38, 0.05, 1.0));
                draw_rectangle(sx - 0.5 * scale, sy - 3.6 * scale, scale, 1.4 * scale, Color::new(0.25, 0.5, 0.15, 1.0));
            }
        }

        // a little red mailbox on a post by the path to the house; its flag goes up on trader days
        {
            let (sx, sy) = ((HOUSE.0 as f32 + 2.9) * ts - cam_x, (HOUSE.1 as f32 + 1.2) * ts - cam_y);
            draw_rectangle(sx - 0.5 * scale, sy - 5. * scale, scale, 5. * scale, Color::new(0.4, 0.27, 0.15, 1.0));
            draw_rectangle(sx - 2.5 * scale, sy - 8. * scale, 5. * scale, 3. * scale, Color::new(0.75, 0.15, 0.15, 1.0));
            if world.trader_today() { draw_rectangle(sx + 2.5 * scale, sy - 10. * scale, scale, 4. * scale, Color::new(0.95, 0.85, 0.2, 1.0)); }
        }

        // summer sunflowers stand tall beside the house and turn their faces with the sun
        if world.season() == Season::Summer {
            for i in 0..3 {
                let (px, py) = (HOUSE.0 as f32 + 1.7 + i as f32 * 0.5, HOUSE.1 as f32 + 1.1 + (i % 2) as f32 * 0.1);
                let (sx, sy) = (px * ts - cam_x, py * ts - cam_y);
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
                let (sx, sy) = (px * ts - cam_x, py * ts - cam_y);
                let sway = (vt as f32 * 1.5 + i as f32).sin() * 0.4 * scale;
                draw_rectangle(sx - 0.5 * scale, sy - 3. * scale, scale, 3. * scale, Color::new(0.25, 0.55, 0.2, 1.0));
                let col = [Color::new(0.95, 0.25, 0.3, 1.0), Color::new(0.98, 0.85, 0.2, 1.0), Color::new(0.9, 0.4, 0.85, 1.0), Color::new(0.97, 0.6, 0.2, 1.0)][i];
                draw_ellipse(sx + sway, sy - 4. * scale, 1.5 * scale, 2. * scale, 0.0, col);
            }
        }

        // fishing contest day: bunting is strung from the dock to the pond bank, flags rippling
        if world.fishing_festival_today() {
            let (x0, x1) = ((POND.0 as f32) * ts - cam_x, (DOCK.0 as f32 + 1.0) * ts - cam_x);
            let y0 = (DOCK.1 as f32 - 0.3) * ts - cam_y;
            let cols = [Color::new(0.9, 0.2, 0.2, 1.0), Color::new(0.95, 0.85, 0.2, 1.0), Color::new(0.2, 0.6, 0.9, 1.0), Color::new(0.3, 0.75, 0.3, 1.0)];
            for i in 0..12 {
                let u = i as f32 / 11.0;
                let (fx, fy) = (x0 + (x1 - x0) * u, y0 + (u * std::f32::consts::PI).sin() * 0.5 * ts);
                let flap = (vt as f32 * 3.0 + i as f32).sin() * 0.6 * scale;
                draw_triangle(vec2(fx - 2. * scale, fy), vec2(fx + 2. * scale, fy), vec2(fx + flap, fy + 4. * scale), cols[i % 4]);
            }
        }

        // puddles gleam on the ground while it rains
        if world.raining_now() {
            for i in 0..14 {
                let (tx, ty) = (hash(i, 61) as usize % MAP_W, hash(i, 67) as usize % MAP_H);
                if world.tile(tx, ty) != Tile::Grass { continue; }
                let (px, py) = ((tx as f32 + 0.5) * ts - cam_x, (ty as f32 + 0.7) * ts - cam_y);
                draw_ellipse(px, py, 0.3 * ts, 0.11 * ts, 0.0, Color::new(0.55, 0.7, 0.9, 0.4));
                draw_ellipse(px - 0.08 * ts, py - 0.02 * ts, 0.1 * ts, 0.03 * ts, 0.0, Color::new(0.9, 0.95, 1.0, 0.45));
            }
        }

        // rain splashes: tiny rings pop up on random ground tiles and fade
        if world.raining_now() {
            let t = vt as f32;
            let n = if world.storm_now() { 40 } else { 18 };
            for i in 0..n {
                let slot = (t * 3.0) as usize + i * 7;
                let age = (t * 3.0).fract();
                let h = hash(slot, i + 91);
                let (x, y) = (h as f32 % screen_width(), wy + (h >> 12) as f32 % wh);
                draw_circle_lines(x, y, (1.0 + age * 3.0) * scale / 2.0, scale, Color::new(0.8, 0.9, 1.0, 0.5 * (1.0 - age)));
            }
        }
        // icicles hang from the house eaves in winter, longer on snowy days (the roofs' snow is in the winter art)
        if world.season() == Season::Winter {
            let (hx, hy) = ((HOUSE.0 - 1) as f32 * ts - cam_x, (HOUSE.1 + 1) as f32 * ts - 48.0 * scale - cam_y);
            let len = if world.weather == Weather::Snow { 3.0 } else { 2.0 };
            for k in 0..10 {
                let ix = hx + (3.0 + k as f32 * 4.5).round() * scale;
                draw_rectangle(ix, hy + 26.0 * scale, scale, (len - (k % 2) as f32) * scale, Color::new(0.75, 0.9, 1.0, 0.85));
            }
        }
        // heat wave: a hazy yellow veil with shimmering bands
        if world.heat_wave() && p_day_ok(world.phase()) {
            draw_rectangle(0., wy, screen_width(), wh, Color::new(1.0, 0.85, 0.3, 0.10));
            for i in 0..6 {
                let y = wy + wh * (0.55 + 0.07 * i as f32) + (vt as f32 * 1.5 + i as f32).sin() * 3.0;
                draw_rectangle(0., y, screen_width(), scale, Color::new(1.0, 0.95, 0.6, 0.12));
            }
        }
        // harvest festival: confetti drifts down all day
        if world.festival_today() {
            let t = vt as f32;
            for i in 0..60u32 {
                let h = hash(i as usize, 11);
                let x = (h % 1000) as f32 / 1000.0 * screen_width() + (t * 0.7 + i as f32).sin() * 12.0;
                let y = wy + ((t * (20.0 + (h % 30) as f32) + (h >> 8) as f32 % wh) % wh);
                let c = [Color::new(1.0, 0.4, 0.4, 0.9), Color::new(1.0, 0.85, 0.3, 0.9), Color::new(0.4, 0.8, 1.0, 0.9), Color::new(0.5, 1.0, 0.5, 0.9)][(h >> 4) as usize % 4];
                draw_rectangle(x, y, 3.0f32.max(scale), 5.0f32.max(scale), c);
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
                let t = vt as f32;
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

        // low mist hangs over the ground at dawn on cool or damp mornings
        {
            let mist = (1.0 - (p - 0.28).abs() / 0.1).max(0.0);
            if mist > 0.0 && (world.weather != Weather::Sunny || matches!(world.season(), Season::Autumn | Season::Winter)) {
                let t = vt as f32;
                for i in 0..6 {
                    let y = wy + wh * (0.45 + i as f32 * 0.09);
                    let off = (t * 6.0 + i as f32 * 140.0) % (screen_width() + 300.0) - 150.0;
                    draw_ellipse(off, y, 260.0, 18.0 * scale, 0.0, Color::new(0.92, 0.94, 1.0, 0.10 * mist));
                }
            }
        }

        // light: the sky's colours and shadows over the world only, warmed around lamps and lit windows
        let dark = darkness(world.phase()) + if world.storm_now() { 0.2 } else { 0.0 };
        grey += (greyness(&world) - grey) * (1.0 - (-get_frame_time() * 0.8).exp());
        // Lantern Night and the Long Night are told at night, whatever hour the sim starts it
        let told_at_night = world.story.on && matches!(world.scene_now(), Some(30 | 40 | 96 | 102));
        let mut sky = sky(if told_at_night { 0.9 } else { world.phase() });
        // the winter sun stays low
        if winter { sky.cast.0 *= 1.25; }
        let sky = sky.clouded(grey).on_snow(snow);
        let tf = get_time() as f32;
        let flicker = 1.0 + (tf * 11.0).sin() * 0.025 + (tf * 23.0).sin() * 0.02;
        // lamps are lit as it gets dark
        let lamplight = if told_at_night { 1.0 } else { (darkness(world.phase()) * 2.5).min(1.0) };
        let mut lights: Vec<Light> = lit.iter().map(|&(x, y, _, _, k)| Light { x, y, r: 1.4 + 2.0 * k, k: 0.45 * k * lamplight }).collect();
        if world.has(Building::Lantern) {
            let (lx, ly) = Building::Lantern.site();
            lights.push(Light { x: lx as f32 + 0.5, y: ly as f32 - 0.2, r: 6.0 * flicker, k: 0.95 * lamplight });
        }
        // with a lantern built the farmer carries a warm glow through the night
        if world.has(Building::Lantern) && !indoors { lights.push(Light { x: rx, y: ry - 0.3, r: 3.4, k: 0.5 * lamplight }); }
        // festival bunting: strings of little flags between the village roofs, lit by lanterns after dark
        if world.festival_today() || world.fishing_festival_today() || world.flower_festival_today() {
            let roofs: Vec<(f32, f32)> = village.iter().filter(|v| v.2 < 2).map(|v| (v.0 as f32 + 1.5, v.1 as f32 - 1.6)).collect();
            let flags = [Color::new(0.9, 0.25, 0.2, 1.0), Color::new(0.95, 0.8, 0.2, 1.0), Color::new(0.3, 0.55, 0.9, 1.0), Color::new(0.35, 0.75, 0.35, 1.0)];
            for w2 in roofs.windows(2) {
                let (a, b) = (w2[0], w2[1]);
                let n = 10;
                for k in 0..n {
                    let at = |f: f32| vec2((a.0 + (b.0 - a.0) * f) * ts - cam_x, (a.1 + (b.1 - a.1) * f + (f * std::f32::consts::PI).sin() * 0.6) * ts - cam_y);
                    let (p, q) = (at(k as f32 / n as f32), at((k + 1) as f32 / n as f32));
                    draw_line(p.x, p.y, q.x, q.y, scale * 0.5, Color::new(0.3, 0.2, 0.15, 1.0));
                    let m = (p + q) / 2.0;
                    let sway = (vt as f32 * 3.0 + k as f32).sin() * wind * 2.0 * scale;
                    draw_triangle(vec2(m.x - 2.0 * scale, m.y), vec2(m.x + 2.0 * scale, m.y), vec2(m.x + sway, m.y + 4.0 * scale), flags[k % 4]);
                    if k % 2 == 0 && darkness(world.phase()) > 0.2 { lights.push(Light { x: (m.x + cam_x) / ts, y: (m.y + cam_y) / ts + 1.0, r: 1.6, k: 0.5 }); }
                }
            }
        }
        // the Thorne side waits under fog; Windmere's place names
        if windmere { // the fog thins as the valley breathes again, and lifts for good after the Wind Song
            let fog = if world.story.on && world.story.played(sim::story::WIND_SONG) { 0.0 } else { 1.0 - 0.09 * world.breath() as f32 };
            if fog > 0.0 { draw_thorne_fog(&mv, seed, vt as f32, fog); } draw_place_names(&mv, seed); }
        // on clear days the shadows of clouds drift over the land
        let clouds = if world.weather == Weather::Sunny && darkness(world.phase()) < 0.2 { 0.4 } else { 0.0 } * (1.0 - grey);
        lighting.finish(art, &Scene { sky, grey, clouds, clock: vt as f32, lights: &lights, marks: &marks.borrow(), cam: (cam_x, cam_y), scale, cheap: guard.cheap });
        font::flush_signs(|c| sky.over(c));
        if windmere { draw_lanterns(&mv, &world, seed, vt as f32); draw_bonfire(&mv, &world, vt as f32); }

        // storms: now and then lightning lights up the whole view
        if world.storm_now() {
            let (slot, f) = ((get_time() / 4.0) as usize, (get_time() as f32 / 4.0).fract());
            if hash(slot, 7).is_multiple_of(3) && f < 0.1 { draw_rectangle(0., wy, screen_width(), wh, Color::new(0.95, 0.95, 1.0, 0.45 * (1.0 - f * 10.0))); }
        }

        // stars twinkle and a moon rides the night sky on clear nights
        if dark > 0.3 && !world.raining_now() && world.weather != Weather::Snow {
            let t = vt as f32;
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
            let t = vt as f32;
            for i in 0..24 {
                let h = hash(i, 123) as f32;
                let y = wy + (t * (18.0 + h % 13.0) + h) % wh;
                let x = (h * 0.31 + drift * 40.0 + (t * 1.7 + h).sin() * 14.0).rem_euclid(screen_width());
                let c = if i % 3 == 0 { Color::new(0.8, 0.3, 0.1, 0.9) } else { Color::new(0.9, 0.6, 0.15, 0.9) };
                draw_rectangle(x, y, 1.5 * scale, 1.0 * scale, c);
            }
        }

        // spring petals drift on the breeze, summer butterflies flutter over the field by day
        if dark < 0.2 && !world.raining_now() {
            let t = vt as f32;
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
                    let y = (FIELD_ANCHOR.1 * ts - cam_y) + ((t * 0.6 + h * 0.7).cos() * 2.5) * ts + (t * 7.0 + h).sin() * 2.0 * scale;
                    let wing = if (t * 9.0 + h) % 2.0 < 1.0 { 1.6 } else { 0.8 } * scale;
                    draw_rectangle(x - wing, y, wing, scale, Color::new(1.0, 0.85, 0.3, 0.95));
                    draw_rectangle(x, y, wing, scale, Color::new(1.0, 0.85, 0.3, 0.95));
                },
                _ => {}
            }
        }

        // ripples spread over the pond; rain makes many, a calm day a few
        {
            let t = vt as f32;
            let n = if world.raining_now() { 7 } else { 3 };
            let (px0, py0, pw, ph) = POND;
            for i in 0..n {
                let h = hash(i, 419) as f32;
                let age = (t * 0.5 + h * 0.13).fract();
                let cx = (px0 as f32 + (h % 100.0) / 100.0 * pw as f32) * ts - cam_x;
                let cy = (py0 as f32 + (h * 0.7 % 100.0) / 100.0 * ph as f32) * ts - cam_y;
                if world.season() == Season::Winter { break; } // frozen
                draw_circle_lines(cx, cy, age * 0.45 * ts, scale * 0.6, Color::new(0.85, 0.95, 1.0, 0.7 * (1.0 - age)));
            }
        }

        // lily pads float on the pond from spring to autumn; now and then a fish leaps
        if world.season() != Season::Winter {
            let t = vt as f32;
            let (px0, py0, pw, ph) = POND;
            let at = |fx: f32, fy: f32| ((px0 as f32 + fx * pw as f32) * ts - cam_x, (py0 as f32 + fy * ph as f32) * ts - cam_y);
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
        if !icy && dark < 0.4 {
            let t = vt as f32;
            let (px0, py0, pw, ph) = POND;
            for i in 0..3 {
                let h = hash(i, 389) as f32;
                let u = (t * (0.03 + i as f32 * 0.01) + h * 0.01).fract(); // 0..1 across the pond
                let cx = (px0 as f32 + (0.1 + 0.8 * u) * pw as f32) * ts - cam_x;
                let cy = (py0 as f32 + (0.25 + (h % 50.0) / 100.0 + (t * 0.5 + h).sin() * 0.04) * ph as f32) * ts - cam_y;
                draw_ellipse(cx, cy, 0.14 * ts, 0.05 * ts, 0.0, Color::new(0.02, 0.1, 0.2, 0.28));
                draw_triangle(vec2(cx - 0.12 * ts, cy), vec2(cx - 0.2 * ts, cy - 0.04 * ts), vec2(cx - 0.2 * ts, cy + 0.04 * ts), Color::new(0.02, 0.1, 0.2, 0.28));
            }
        }

        // on clear nights the moon glitters in short silver dashes on the open water
        if dark > 0.3 && world.weather == Weather::Sunny && world.season() != Season::Winter {
            let t = vt as f32;
            let fade = ((dark - 0.3) * 3.0).min(1.0);
            let (px0, py0, pw, ph) = POND;
            for i in 0..9 {
                let h = hash(i, 617) as f32;
                let tw = ((t * 1.3 + h).sin() * 0.5 + 0.5).powi(3);
                let cx = (px0 as f32 + (h % 90.0) / 100.0 * pw as f32 + 0.05 * pw as f32) * ts - cam_x;
                let cy = (py0 as f32 + (h * 0.43 % 80.0) / 100.0 * ph as f32 + 0.1 * ph as f32) * ts - cam_y;
                draw_rectangle(cx, cy, scale * 3.0, scale * 0.7, Color::new(0.9, 0.95, 1.0, 0.7 * tw * fade));
            }
        }

        // a few birds cross the sky on clear days
        if dark < 0.2 && world.weather == Weather::Sunny {
            let t = vt as f32;
            for i in 0..3 {
                let h = hash(i, 523) as f32;
                let x = (t * (30.0 + h % 17.0) + h * 3.0) % (screen_width() + 80.0) - 40.0;
                let y = 30.0 + (h % 60.0) + (t * 0.8 + h).sin() * 6.0;
                let flap = (t * 8.0 + h).sin() * 2.5 * scale;
                let c = Color::new(0.1, 0.1, 0.12, 0.8);
                draw_line(x - 4.0 * scale, y + flap, x, y, scale * 0.7, c);
                draw_line(x, y, x + 4.0 * scale, y + flap, scale * 0.7, c);
            }
        }

        // bees circle the hive by day
        if world.has(Building::Beehive) && dark < 0.2 && world.season() != Season::Winter {
            let (bx0, by0) = Building::Beehive.site();
            let (cx, cy) = ((bx0 as f32 + 0.5) * ts - cam_x, (by0 as f32 + 0.4) * ts - cam_y);
            let t = vt as f32;
            for i in 0..4 {
                let ph = t * (2.0 + i as f32 * 0.7) + i as f32 * 1.9;
                draw_rectangle(cx + ph.cos() * ts * 0.7, cy + (ph * 1.3).sin() * ts * 0.4, scale, scale, Color::new(0.1, 0.07, 0.05, 1.0));
            }
        }

        // in winter the farmer's breath puffs up in little clouds, now and then
        if air < 5.0 && !sleeping_inside {
            let t = vt as f32;
            for k in 0..3 {
                let age = (t * 0.8 + k as f32 / 3.0).fract();
                let (px, py) = (fx + ts * 0.55 + age * ts * 0.4, fy + ts * 0.25 - age * ts * 0.35);
                draw_circle(px, py, scale * (0.6 + age), Color::new(1.0, 1.0, 1.0, 0.45 * (1.0 - age)));
            }
        }
        // dew sparkles on the grass in the cool light of early morning
        if (0.2..0.4).contains(&world.phase()) && world.weather == Weather::Sunny && air > 1.0 && snow < 0.3 {
            let t = vt as f32;
            for i in 0..18 {
                let h = hash(i, 53) as f32;
                let blink = ((t * 1.5 + h).sin() * 0.5 + 0.5).powi(6);
                let (x, y) = (h.rem_euclid(screen_width()), wy + (h * 0.61).rem_euclid(wh));
                draw_rectangle(x, y, scale * 0.8, scale * 0.8, Color::new(1.0, 1.0, 0.9, 0.8 * blink));
            }
        }
        // until a scarecrow stands, two crows hop and peck around the field in the morning
        if world.day() >= CROW_DAY && !world.has(Building::Scarecrow) && (0.22..0.5).contains(&world.phase()) && !world.raining_now() {
            let t = vt as f32;
            let ink = Color::new(0.07, 0.07, 0.1, 1.0);
            for i in 0..2 {
                let h = hash(i, 271) as f32;
                let hop = (t * 1.6 + h).sin().max(0.0) * 0.12; // little hops between pecks
                let (gx, gy) = (FIELD_ANCHOR.0 + (h % 5.0) - 2.0 + (t * 0.15 + h).sin() * 0.8, FIELD_ANCHOR.1 + (h * 0.3 % 3.0) - 1.0);
                let (cx, cy) = (gx * ts - cam_x, gy * ts - cam_y - hop * ts);
                draw_ellipse(cx, cy, 0.14 * ts, 0.09 * ts, 0.0, ink);
                draw_circle(cx + 0.12 * ts, cy - 0.06 * ts, 0.06 * ts, ink);
                draw_rectangle(cx + 0.17 * ts, cy - 0.06 * ts, 0.07 * ts, scale * 0.8, Color::new(0.9, 0.7, 0.2, 1.0));
            }
        }
        // yellow pollen motes rise from the flower beds on warm, dry days
        if world.agent.beds > 0 && dark < 0.2 && air > 12.0 && !world.raining_now() {
            let t = vt as f32;
            for i in 0..world.agent.beds.min(8) {
                let (bx, by) = bed_site(i);
                let age = (t * 0.3 + hash(i as usize, 41) as f32 * 0.07).fract();
                let (px, py) = ((bx as f32 + 0.5 + (age * 7.0 + i as f32).sin() * 0.25) * ts - cam_x, (by as f32 + 0.4 - age * 0.9) * ts - cam_y);
                draw_rectangle(px, py, scale, scale, Color::new(1.0, 0.9, 0.3, 0.8 * (1.0 - age)));
            }
        }
        // on trader days a little covered cart stands beside the market stall
        if world.trader_today() && world.has(Building::Market) && !world.is_night() {
            let (mx, my) = Building::Market.site();
            let (cx0, cy0) = ((mx as f32 + 2.2) * ts - cam_x, (my as f32 + 0.4) * ts - cam_y);
            draw_rectangle(cx0, cy0, ts * 0.9, ts * 0.35, Color::new(0.45, 0.28, 0.12, 1.0));
            draw_rectangle(cx0 + ts * 0.05, cy0 - ts * 0.3, ts * 0.8, ts * 0.3, Color::new(0.9, 0.85, 0.7, 1.0));
            draw_circle(cx0 + ts * 0.2, cy0 + ts * 0.38, ts * 0.12, Color::new(0.2, 0.12, 0.05, 1.0));
            draw_circle(cx0 + ts * 0.7, cy0 + ts * 0.38, ts * 0.12, Color::new(0.2, 0.12, 0.05, 1.0));
        }
        // bats flutter across the sky at dusk and dawn on mild evenings
        let ph = world.phase();
        if ((0.76..0.88).contains(&ph) || (0.12..0.22).contains(&ph)) && world.season() != Season::Winter && !world.raining_now() {
            let t = vt as f32;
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
            let (ox, oy) = ((mx as f32 + 1.4) * ts - cam_x, (my + 1) as f32 * ts - 29.0 * scale - cam_y);
            let t = vt as f32;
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
            let t = vt as f32;
            let (lx, ly) = Building::Lantern.site();
            let (cx, cy) = ((lx as f32 + 0.5) * ts - cam_x, (ly + 1) as f32 * ts - 21.0 * scale - cam_y);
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
        if world.weather == Weather::Rain && air > 10.0 {
            let t = vt as f32;
            let (px0, py0, _, ph) = POND;
            for i in 0..3 {
                let h = hash(i, 517) as f32;
                let hop = ((t * 0.5 + h).fract() * 3.0).min(1.0);
                let up = (hop * std::f32::consts::PI).sin() * 0.25 * ts * if hop < 1.0 { 1.0 } else { 0.0 };
                let x = (px0 as f32 + 0.4 + (h % 5.0)) * ts - cam_x;
                let y = (py0 + ph) as f32 * ts - cam_y - scale - up;
                let g = Color::new(0.25, 0.65, 0.25, 1.0);
                draw_rectangle(x, y, scale * 3.0, scale * 2.0, g);
                draw_rectangle(x, y - scale, scale, scale, g);
                draw_rectangle(x + scale * 2.0, y - scale, scale, scale, g);
            }
        }
        // sun glints sparkle on the snow on clear winter days
        if snow > 0.5 && world.weather == Weather::Sunny && dark < 0.3 {
            let t = vt as f32;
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
                    let y = (oy as f32 + 0.8 + (hk / 7 % 2) as f32 / 10.0) * ts - cam_y;
                    draw_circle(x, y, scale * 1.1, Color::new(0.8, 0.15, 0.1, 1.0));
                    draw_rectangle(x - scale * 0.2, y - scale * 1.6, scale * 0.4, scale * 0.6, Color::new(0.3, 0.2, 0.1, 1.0));
                }
            }
        }
        // wind streaks sweep across the screen during storms
        if world.storm_now() {
            let t = vt as f32;
            for i in 0..10 {
                let h = hash(i, 271) as f32;
                let x = (drift * 700.0 + h * 13.0).rem_euclid(screen_width() + 160.0) - 80.0;
                let y = wy + (h * 0.173 + (t * 0.5 + h).sin() * 6.0).rem_euclid(wh);
                draw_line(x, y, x + 36.0 * scale / 2.0, y - 2.0, scale * 0.5, Color::new(1.0, 1.0, 1.0, 0.18));
            }
        }
        // a small bird perches on the scarecrow's arm on calm days once it stands
        if world.has(Building::Scarecrow) && !world.raining_now() && dark < 0.4 && (vt / 20.0).fract() < 0.6 {
            let (sx, sy) = Building::Scarecrow.site();
            let hop = if (vt * 0.7).fract() < 0.05 { scale } else { 0.0 };
            let (bx, by) = ((sx as f32 + 0.12) * ts - cam_x, (sy as f32 + 0.3) * ts - cam_y - hop);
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
                    let (x, y) = ((tx as f32 + 0.75) * ts - cam_x, (ty as f32 + 0.95) * ts - cam_y);
                    draw_rectangle(x, y - scale, scale, scale, Color::new(0.9, 0.85, 0.75, 1.0));
                    draw_rectangle(x - scale * 0.5, y - scale * 2.0, scale * 2.0, scale, Color::new(0.85, 0.2, 0.15, 1.0));
                }
            }
        }
        // summer: dandelion fluff drifts on the breeze by day
        if world.season() == Season::Summer && dark < 0.3 && !world.raining_now() {
            let t = vt as f32;
            for i in 0..8 {
                let h = hash(i, 313) as f32;
                let x = ((t * 18.0 + h * 7.0) % (screen_width() + 40.0)) - 20.0;
                let y = wy + (h * 0.11 + (t * 0.8 + h).sin() * 8.0 + t * 3.0).rem_euclid(wh);
                draw_circle(x, y, scale * 0.6, Color::new(1.0, 1.0, 0.95, 0.7));
                draw_line(x, y, x - scale * 1.5, y + scale, scale * 0.3, Color::new(1.0, 1.0, 1.0, 0.3));
            }
        }
        // winter: the farmer's breath puffs rise and fade in the cold
        if air < 5.0 && !matches!(world.agent.task, Some(Task { act: Act::Sleep, .. })) {
            let t = vt as f32;
            for k in 0..3 {
                let age = (t * 0.7 + k as f32 / 3.0).fract();
                let (bx, by) = (rx * ts - cam_x + ts * 0.25 + age * 6.0 * scale, ry * ts - ts * 0.55 - cam_y - age * 8.0 * scale);
                draw_circle(bx, by, scale * (0.8 + age * 1.6), Color::new(1.0, 1.0, 1.0, 0.35 * (1.0 - age)));
            }
        }
        // dusk: a few bats flit across the sky on warm evenings
        if dark > 0.2 && dark < 0.7 && air > 10.0 && world.weather == Weather::Sunny {
            let t = vt as f32;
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
            let t = vt as f32;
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
            let (ox, oy) = ((HOUSE.0 as f32 + 0.15) * ts - cam_x, HOUSE.1 as f32 * ts - cam_y + scale * 1.5);
            let body = Color::new(0.45, 0.33, 0.22, 1.0);
            draw_rectangle(ox, oy, scale * 3.0, scale * 4.0, body);
            draw_rectangle(ox + scale * 0.4, oy + scale * 0.7, scale * 2.2, scale * 1.0, Color::new(0.8, 0.7, 0.5, 1.0));
            let blink = (vt * 0.5).fract() < 0.06;
            let eye = Color::new(1.0, 0.9, 0.3, 1.0);
            if !blink {
                draw_rectangle(ox + scale * 0.5, oy + scale * 0.9, scale * 0.8, scale * 0.8, eye);
                draw_rectangle(ox + scale * 1.8, oy + scale * 0.9, scale * 0.8, scale * 0.8, eye);
            }
        }
        // fireflies drift over the grass on warm nights
        if dark > 0.25 && air > 14.0 && world.weather != Weather::Rain {
            let t = vt as f32;
            for i in 0..14 {
                let h = hash(i, 91) as f32;
                let x = (h * 0.013 + (t * 0.15 + h).sin() * 40.0).rem_euclid(screen_width());
                let y = wy + (h * 0.007 + (t * 0.11 + h * 0.3).cos() * 30.0).rem_euclid(wh);
                let blink = ((t * 2.0 + h).sin() * 0.5 + 0.5).powi(2);
                draw_circle(x, y, 1.5 * scale / 2.0, Color::new(0.9, 1.0, 0.4, 0.8 * blink));
            }
        }

        // on tour the view gets cinema bars
        if tour {
            let bar = screen_height() * 0.06;
            draw_rectangle(0., 0., screen_width(), bar, BLACK);
            draw_rectangle(0., screen_height() - bar, screen_width(), bar, BLACK);
        }

        // from here on everything is drawn in HUD pixels, over the map
        set_camera(&Camera2D::from_display_rect(Rect::new(0., layout.h, layout.w, -layout.h)));
        let on_hud = |x: f32, y: f32| ((x * ts - cam_x) / ui, (y * ts - cam_y) / ui);
        // over Wren's head (or the door, while they sleep)
        let (bx, by) = if sleeping_inside { let (x, y) = on_hud(HOUSE.0 as f32 + 0.5, HOUSE.1 as f32); (x, y + 8.0) } else { ((fx + ts * 0.5) / ui, fy / ui) };
        wren_in_view = bx > 0.0 && bx < layout.w && by > 0.0 && by < layout.bar.y;

        // who can be tapped, and where; named people carry a tag at their feet
        people.clear();
        {
            let s = scale / ui; // HUD pixels per sprite pixel
            // at least a thumb wide, however small the sprite
            let mut add = |who: Person, x: f32, feet: f32, h: f32| {
                let (w, h) = ((16.0 * s).max(ui::TOUCH), (h * s).max(ui::TOUCH));
                people.push((who, Rect::new(x - w / 2.0, feet - h, w, h + 18.0))); // the tag counts too
            };
            if !sleeping_inside { add(Person::Named(story::Who::Wren), bx, by + 20.0 * s, 20.0); }
            let (dx, dy) = on_hud(dog.0, dog.1 + 0.4);
            add(Person::Named(story::Who::Biscuit), dx, dy, 14.0);
            for (i, v) in villagers.iter().enumerate() {
                let (x, y) = on_hud(v.0, v.1);
                add(if i >= folk_from { Person::Named(STORY_FOLK.iter().find(|f| f.1 == folk_looks[i - folk_from]).map_or(story::Who::Wren, |f| f.0)) } else { Person::Villager(i % sprites_life::VILLAGER_LOOKS) }, x, y, 20.0);
            }
            for &(who, r) in &people {
                let named = matches!(who, Person::Named(w) if world.story.on || w == story::Who::Wren);
                if named && layout.free().contains(r.center()) { draw_name_tag(pages::name_role(&world, who).0, r.center().x, r.bottom() - 15.0); }
            }
        }
        // a cream bubble: what Wren is up to or muses about; in a scene its words are in the dialogue box, and
        // three dots over the speaker show who is talking
        match world.story.active.and_then(|_| world.story.showing()) {
            None => draw_bubble(&layout, world.story.showing().map_or(pages::intent(&world, sleeping_inside), |s| s.1), bx, by),
            Some((story::Who::Wren, _)) => draw_bubble(&layout, "...", bx, by),
            Some((who, _)) => if let Some((x, y)) = world.speaker_xy(who) {
                let (x, y) = on_hud(x, y);
                draw_bubble(&layout, "...", x, y - if who == story::Who::Biscuit { 10.0 } else { 20.0 } * scale / ui);
            },
        }
        if let Some((gx, gy, t0, note)) = gust_fx {
            let age = (get_time() - t0) as f32;
            let (x, y) = on_hud(gx, gy);
            if age >= 2.0 { gust_fx = None; } else { draw_gust_swirl(x, y, age, note); }
        }
        story_marker = None;
        if world.story.waiting.is_some() && !wren_in_view {
            let name = world.story_speaker().and_then(|w| w.name()).unwrap_or("Wren");
            let top = layout.chip.bottom() + 30.0;
            let area = Rect::new(0.0, top, sheet_rect.filter(|_| !layout.narrow).map_or(layout.w, |r| r.x), sheet_rect.filter(|_| layout.narrow).map_or(layout.bar.y, |r| r.y) - top - if panels.back { ui::TOUCH + 8.0 } else { 0.0 });
            story_marker = Some(draw_edge_marker(name, bx, by, area, vt as f32));
        }

        // a banner fades in and out over the world at the start of every day
        if banner.0 != world.day() { banner = (world.day(), get_time()); }
        let shown = (get_time() - banner.1) as f32;
        if shown < 3.0 && speed <= 4.0 {
            let alpha = (shown.min(3.0 - shown) * 2.0).clamp(0.0, 1.0);
            let line = |text: &str, y: f32, size: f32| {
                let x = (layout.w - ui::text_w(text, size)) / 2.0;
                draw_text(text, x + 2.0, y + 2.0, size, Color::new(0.0, 0.0, 0.0, alpha * 0.6));
                draw_text(text, x, y, size, Color::new(1.0, 0.95, 0.75, alpha));
            };
            let size = if layout.compact { 26.0 } else { 48.0 };
            let y = (layout.h * 0.3).max(layout.chip.bottom() + 50.0);
            line(&format!("Year {}  Day {} - {}", world.year(), world.day(), world.season().label()), y, size);
            // a new year also says how the last one went
            if let Some(sum) = &world.year_summary {
                let small = if layout.compact { 16.0 } else { 24.0 };
                for (i, t) in ui::wrap(sum, small, layout.w - 32.0).iter().enumerate() { line(t, y + size * 0.9 + i as f32 * small * 1.2, small); }
            }
        }

        let picture = |i: usize, src: Rect, x: f32, y: f32, w: f32, h: f32| {
            draw_texture_ex(&art.atlas[1], x, y, WHITE, DrawTextureParams { source: Some(src), dest_size: Some(vec2(w, h)), flip_x: i == S_DOG, ..Default::default() });
        };
        let icon = |i: usize, x: f32, y: f32, size: f32| { let k = S_LIFE + sprites_life::ICON + i; picture(k, art.rects[k], x, y, size, size); };
        // someone's head and shoulders (all of Biscuit) in a square
        let face = |who: Person, r: Rect| {
            let Some(k) = pages::face(who) else { return };
            let a = art.rects[k];
            picture(k, Rect { h: a.h.min(16.0), ..a }, r.x, r.y, r.w, r.h);
        };
        let lights = Lights { speed, paused, gusts: world.gusts_left(), armed: gust_armed, free_cam: camctl.free, tour, fullscreen };
        if let Some((who, page, r)) = &sheet {
            ui::panel(*r, Color { a: 0.93, ..ui::PANEL }, ui::EDGE);
            let (name, role) = pages::name_role(&world, *who);
            let f = Rect::new(r.x + 12.0, r.y + 10.0, 40.0, 40.0);
            ui::panel(f, ui::RAISED, ui::EDGE);
            face(*who, ui::inset(f, 4.0));
            draw_text(name, r.x + 62.0, r.y + 28.0, ui::HEAD, ui::CREAM);
            draw_text(role, r.x + 62.0, r.y + 46.0, 15.0, ui::MUTED);
            ui::close_button(close_rect(*r));
            let view = Rect::new(r.x + 12.0, r.y + SHEET_HEAD, r.w - 32.0, r.h - SHEET_HEAD - 10.0);
            panels.side_scroll = panels.side_scroll.clamp(0.0, page.max_scroll(view.h));
            page.draw(view, panels.side_scroll, &icon);
        }
        if let Some((d, (who, _))) = dialogue.as_ref().zip(world.story.showing()) { d.draw(who.name(), &|r| face(Person::Named(who), r)); }
        draw_hud(&layout, &world, &lights, &panels, hud_slide, !letter.as_ref().is_some_and(|l| l.rect.overlaps(&layout.chip)), &icon);
        if let Some(l) = letter.as_ref().filter(|_| !asking && !welcome && !confirm_new) { l.draw(&layout); }
        if let Some((b, page, r)) = &book {
            draw_rectangle(0.0, 0.0, layout.w, layout.bar.y - 4.0, Color::new(0.0, 0.0, 0.0, 0.35));
            ui::panel(*r, Color { a: 0.97, ..ui::PANEL }, ui::EDGE);
            let title = match (b, world.story.on) { (Book::Farm, _) => "The farm", (_, true) => "Wren's diary", _ => "The farmer's diary" };
            draw_text(title, r.x + 16.0, r.y + 32.0, ui::HEAD, ui::GOLD_TEXT);
            ui::close_button(close_rect(*r));
            let view = Rect::new(r.x + 16.0, r.y + BOOK_HEAD, r.w - 38.0, r.h - BOOK_HEAD - 12.0);
            panels.book_scroll = panels.book_scroll.clamp(0.0, page.max_scroll(view.h));
            page.draw(view, panels.book_scroll, &icon);
        }
        // the cards that wait for an answer
        if asking { consent_card(&layout).draw(&layout, 1); } else if confirm_new { confirm_card(&layout).draw(&layout, 1); } else if welcome { welcome_card(&layout).draw(&layout, 0); }
        if opts.fps {
            let text = format!("{:.0} fps  {} light  {:.0}x{:.0} at {scale}x", guard.fps, if guard.cheap { "cheap" } else { "full" }, view_w, view_h);
            let (x, y) = (layout.chip.x, layout.chip.bottom() + 6.0);
            draw_rectangle(x, y, ui::text_w(&text, 15.0) + 12.0, 20.0, Color::new(0.0, 0.0, 0.0, 0.7));
            draw_text(&text, x + 6.0, y + 15.0, 15.0, ui::CREAM);
        }
        set_default_camera();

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
        if platform::FILES && !guest && world.phase() > 0.5 && world.day() != shot_day && panels.book.is_none() {
            shot_day = world.day();
            get_screen_data().export_png(&format!("{LOG_DIR}/shots/day_{:04}.png", shot_day));
            if shot_day > KEEP_SHOTS {
                let _ = std::fs::remove_file(format!("{LOG_DIR}/shots/day_{:04}.png", shot_day - KEEP_SHOTS));
            }
        }

        next_frame().await
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Atlas indices in main.rs must point at real sprites, and none may be left unused at the end.
    #[test]
    fn atlas_indices_match_the_sheet() {
        let sheet = sprites::sheet();
        assert_eq!(S_BARN, S_DECOR + DECOR.len());
        assert_eq!(S_BARE, S_SWAY + (SWAY_APPLE + 2) * sprites_gen::SWAYS.len());
        assert_eq!(sheet.len(), S_BARE + sprites_gen::TREE_KINDS * sprites_gen::TREE_VARIANTS, "the bare trees must be the last sprites");
        for i in [S_GRASS, S_POTATO, S_WATER + 1, S_HOUSE_UP + 2, S_PATH, S_DOG, S_APPLE_RIPE, S_WINDMILL_B] {
            assert!(i < sheet.len());
        }
    }

    /// Villagers walk the road and its bridge to the market: never over the river, a pond or a wall.
    #[test]
    fn villagers_keep_to_dry_land() {
        for seed in [7u32, 1, 42, 13] {
            let w = World::new(seed);
            for i in 0..sprites_life::VILLAGER_LOOKS {
                let v = Villager::new(seed, i);
                for k in 0..v.route.len() - 1 {
                    let (a, b) = (v.route[k], v.route[k + 1]);
                    for t in 0..=20 {
                        let f = t as f32 / 20.0;
                        let (x, y) = (a.0 + (b.0 - a.0) * f, a.1 + (b.1 - a.1) * f);
                        let tile = w.tile(x as usize, y as usize);
                        // the first step is out of their own cottage door
                        if k == 0 && t < 10 { continue; }
                        assert!(!matches!(tile, Tile::Pond | Tile::Wall), "seed {seed} villager {i} walks over {tile:?} at {x:.1},{y:.1}");
                    }
                }
            }
        }
    }

    /// At dusk villagers never blink out on the road: each walks home and fades out through their own cottage door.
    #[test]
    fn villagers_walk_home_at_dusk_and_go_in_at_their_door() {
        for seed in [7u32, 1, 42] {
            let homes: Vec<_> = sim::terrain::village_spots(seed).into_iter().filter(|v| v.2 < 2).collect();
            for i in 0..sprites_life::VILLAGER_LOOKS {
                let mut v = Villager::new(seed, i);
                let door = (homes[i % homes.len()].0 as f32 + 1.5, homes[i % homes.len()].1 as f32 + 1.2);
                assert!((v.route[0].0 - door.0).abs() < 0.01 && (v.route[0].1 - door.1).abs() < 0.01);
                // try dusk falling at every point of the villager's day
                let cycle = v.cycle();
                let mut t = 0.0;
                while t < cycle {
                    v.s = t;
                    let mut last = v.at();
                    for _ in 0..20_000 {
                        v.advance(0.05, true);
                        let now = v.at();
                        if let (Some(a), None) = (last, now) {
                            // gone only at the door, already faded
                            assert!((a.0 - door.0).hypot(a.1 - door.1) < 0.2 && a.5 < 0.2, "seed {seed} villager {i} vanished at {:?}", (a.0, a.1));
                        }
                        if let (Some(a), Some(b)) = (last, now) { assert!((a.0 - b.0).hypot(a.1 - b.1) < 0.2, "jumped"); }
                        last = now;
                    }
                    assert!(v.at().is_none(), "seed {seed} villager {i} still out at night: s {} walk {} total {} start {t}", v.s, v.walk(), v.total);
                    t += 3.7;
                }
            }
        }
    }

    /// Free camera: a tap is not a drag, a drag switches to free mode and the map sticks to the pointer, keys pan
    /// only in free mode, the view never leaves the map, a pinch steps the zoom, and follow glides back.
    #[test]
    fn free_camera_drags_pans_pinches_and_glides_back() {
        let (ts, view, dt) = (32.0, (40.0, 22.0), 1.0 / 60.0);
        let at = |x: f32, y: f32, fingers: usize, spread: Option<f32>| Some(Pointer { pos: vec2(x, y), fingers, spread });
        let inp = |pointer: Option<Pointer>, can_grab: bool, keys: (f32, f32), fast: bool| CamInput { pointer, can_grab, keys, fast, dt, ts, view };
        let mut c = CamCtl::default();
        let mut cam = (80.0, 48.0);
        // keys do nothing while following
        c.input(&mut cam, &inp(None, true, (1.0, 0.0), false));
        assert_eq!(cam, (80.0, 48.0));
        // a tap that wobbles a few pixels stays a tap
        c.input(&mut cam, &inp(at(500.0, 400.0, 1, None), true, (0.0, 0.0), false));
        c.input(&mut cam, &inp(at(503.0, 402.0, 1, None), true, (0.0, 0.0), false));
        c.input(&mut cam, &inp(None, true, (0.0, 0.0), false));
        assert!(!c.free && cam == (80.0, 48.0));
        // a press on the panel never drags
        c.input(&mut cam, &inp(at(500.0, 10.0, 1, None), false, (0.0, 0.0), false));
        c.input(&mut cam, &inp(at(700.0, 10.0, 1, None), false, (0.0, 0.0), false));
        c.input(&mut cam, &inp(None, false, (0.0, 0.0), false));
        assert!(!c.free);
        // a drag 64 px right moves the view 2 tiles left and turns free mode on
        c.input(&mut cam, &inp(at(500.0, 400.0, 1, None), true, (0.0, 0.0), false));
        c.input(&mut cam, &inp(at(510.0, 400.0, 1, None), true, (0.0, 0.0), false));
        c.input(&mut cam, &inp(at(564.0, 400.0, 1, None), true, (0.0, 0.0), false));
        assert!(c.free);
        assert!((cam.0 - 78.0).abs() < 1e-3 && cam.1 == 48.0, "{cam:?}");
        // after letting go the fling glides on a little and stops
        c.input(&mut cam, &inp(None, true, (0.0, 0.0), false));
        let x = cam.0;
        for _ in 0..300 { c.input(&mut cam, &inp(None, true, (0.0, 0.0), false)); }
        assert!(cam.0 < x && cam.0 > x - 20.0, "{x} {cam:?}");
        // keys pan in free mode, and the whole map is reachable but no further
        for _ in 0..600 { c.input(&mut cam, &inp(None, true, (1.0, 1.0), true)); }
        assert_eq!(cam, (MAP_W as f32 - view.0 / 2.0, MAP_H as f32 - view.1 / 2.0));
        for _ in 0..900 { c.input(&mut cam, &inp(None, true, (-1.0, -1.0), false)); }
        assert_eq!(cam, (view.0 / 2.0, view.1 / 2.0));
        // two fingers spreading step the zoom in, closing step it out; the middle not moving keeps the view
        let before = cam;
        let mut z = 0;
        z += c.input(&mut cam, &inp(at(400.0, 400.0, 2, Some(100.0)), true, (0.0, 0.0), false));
        z += c.input(&mut cam, &inp(at(400.0, 400.0, 2, Some(130.0)), true, (0.0, 0.0), false));
        assert_eq!(z, 1);
        z += c.input(&mut cam, &inp(at(400.0, 400.0, 2, Some(80.0)), true, (0.0, 0.0), false));
        assert_eq!(z, 0, "one step back out");
        // lifting one finger re-anchors: no jump
        c.input(&mut cam, &inp(at(450.0, 400.0, 1, None), true, (0.0, 0.0), false));
        assert_eq!(cam, before);
        c.input(&mut cam, &inp(None, true, (0.0, 0.0), false));
        // back to follow: glides back to a far farmer instead of cutting, and gets there
        c.toggle();
        assert!(!c.free);
        let goal = (100.0, 50.0);
        c.follow(&mut cam, goal, 3.0, dt);
        assert!((goal.0 - cam.0).hypot(goal.1 - cam.1) > 25.0, "cut instead of glide");
        for _ in 0..240 { c.follow(&mut cam, goal, 3.0, dt); }
        assert!((goal.0 - cam.0).hypot(goal.1 - cam.1) < 0.5);
        // while following, a far jump of the farmer (a load, a faint) still cuts
        c.follow(&mut cam, (10.0, 10.0), 3.0, dt);
        assert_eq!(cam, (10.0, 10.0));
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
        for t in [Tile::Grass, Tile::Soil, Tile::Tree, Tile::Rock, Tile::Pond, Tile::Path, Tile::Fence, Tile::House, Tile::Wall, Tile::Apple { ripe: true }] {
            assert_eq!(minimap_color(t).a, 1.0);
        }
    }

    /// A fishing job reads as cast, wait, reel in at any speed; a catch holds the next cast back while it shows.
    #[test]
    fn fishing_animation_casts_waits_and_reels_in() {
        use sprites_life::{CAST_BACK, CAST_OUT, REEL};
        for speed in [1.0f32, 4.0, 16.0, 64.0] {
            let pace = speed * sim::TIME_SCALE;
            let work = 8.0f32; // sim seconds of one fishing job
            let mut f = Fishing::default();
            let mut poses = Vec::new();
            let (mut now, dt) = (10.0f64, 1.0 / 60.0);
            let mut left = work;
            while left > 0.0 {
                f.update(Some(left), 0, pace, now);
                let v = f.view(now, pace);
                let tag = match v.pose { Some(CAST_BACK) => 'b', Some(CAST_OUT) => 'o', Some(p) if p >= REEL => 'r', _ => 'w' };
                if poses.last() != Some(&tag) { poses.push(tag); }
                now += dt; left -= dt as f32 * pace;
            }
            assert_eq!(poses.iter().collect::<String>(), "bowr", "speed {speed}");
        }
        // a fish caught at the end of a job is shown before the next cast starts
        let mut f = Fishing::default();
        f.update(Some(1.0), 0, 0.25, 5.0);
        f.update(None, 1, 0.25, 5.1);
        assert!(f.catch_age(5.3).is_some());
        f.update(Some(8.0), 1, 0.25, 5.2);
        assert_eq!(f.view(5.3, 0.25).bobber, Bobber::Tip);
        assert_eq!(f.view(5.3, 0.25).pose, None);
        assert_eq!(f.view(5.1 + CATCH_SHOW + 0.05, 0.25).pose, Some(CAST_BACK));
    }
}
