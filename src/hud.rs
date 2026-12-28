//! The panels over the map: the top chip (season, day, clock), resource chips, the minimap, the bottom bar with
//! its menu, and the full-screen cards. `Layout` places everything for one screen size; it needs no window, so the
//! tests check it on phones and desktops. What the character sheet, farm book and diary say is in `pages.rs`.

use crate::font::draw_text;
use crate::pages::{event_tag, stores, Person};
use crate::sim::*;
use crate::ui::*;
use macroquad::prelude::*;

/// HUD pixels to screen pixels: 1 on phones from 390 wide up (smaller ones shrink a little) and small windows,
/// growing with big screens so the text stays readable.
pub fn scale(sw: f32, sh: f32) -> f32 {
    let short = sw.min(sh);
    if short < 600.0 { (short / 390.0).min(1.0) } else { (sw / 1280.0).min(sh / 800.0).clamp(1.0, 2.5) }
}

pub const SPEEDS: [f32; 4] = [1.0, 4.0, 16.0, 64.0];

/// Everything in the bar and the menu that can be tapped.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Btn { Pause, Speed(usize), Wind, Camera, Farm, Diary, Menu, Tour, Fullscreen, Hide, Feedback, NewGame }

/// The page shown over the map.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Book { Farm, Diary }

/// What the watcher has open.
pub struct Panels {
    /// the bar, chips and panels are out (false: only the little tab at the bottom is left)
    pub shown: bool,
    pub menu: bool,
    pub book: Option<Book>,
    /// whose character sheet is open
    pub who: Option<Person>,
    /// on a narrow screen the camera button is in the menu: while the camera is free, one tap leads back
    pub back: bool,
    pub side_scroll: f32,
    pub book_scroll: f32,
}

impl Panels {
    /// Opens a page from its top, or closes it if it is the one open.
    pub fn toggle(&mut self, b: Book) {
        self.book = if self.book == Some(b) { None } else { Some(b) };
        self.book_scroll = 0.0;
        self.menu = false;
    }
}

/// Where everything sits on a screen of `w` x `h` HUD pixels.
pub struct Layout {
    pub w: f32,
    pub h: f32,
    /// a phone or a small window: fewer things out, the rest behind the menu
    pub compact: bool,
    /// too narrow for a side panel: sheets come up from the bottom
    pub narrow: bool,
    pub chip: Rect,
    pub stores: Rect,
    pub minimap: Option<Rect>,
    pub bar: Rect,
    pub buttons: Vec<(Rect, Btn)>,
    pub menu: Rect,
    pub items: Vec<(Rect, Btn)>,
    /// the character sheet at its largest
    pub side: Rect,
    /// the farm book and the diary
    pub book: Rect,
    /// "Back to the farmer", above the bar (`Panels::back`)
    pub back: Rect,
    /// brings the panels back when they are hidden
    pub tab: Rect,
}

/// Space from the screen's edge and between things.
const M: f32 = 8.0;
const GAP: f32 = 4.0;
/// Height of a resource chip.
const STORE_H: f32 = 28.0;

impl Layout {
    /// `wind`: a story farm with its Wind button; `side`: a character sheet is open.
    pub fn new(w: f32, h: f32, wind: bool, side: bool) -> Layout {
        let compact = w < 1000.0 || h < 560.0;
        let narrow = w < 620.0;
        let chip = Rect::new(M, M, 184.0, 70.0);

        // the bar, in the middle at the bottom
        let mut row = vec![(Btn::Pause, 46.0)];
        row.extend((0..4).map(|i| (Btn::Speed(i), if narrow { 44.0 } else { 48.0 })));
        if wind { row.push((Btn::Wind, if narrow { 74.0 } else { 88.0 })); }
        if !narrow { row.extend([(Btn::Camera, 80.0), (Btn::Farm, 62.0), (Btn::Diary, 62.0)]); }
        row.push((Btn::Menu, if narrow { 56.0 } else { 64.0 }));
        let pad = if narrow { 5.0 } else { 6.0 };
        let gap = if narrow { 3.0 } else { GAP };
        let bw = row.iter().map(|b| b.1 + gap).sum::<f32>() - gap + 2.0 * pad;
        let bar = Rect::new(((w - bw) / 2.0).round(), h - TOUCH - 2.0 * pad - 6.0, bw, TOUCH + 2.0 * pad);
        let mut x = bar.x + pad;
        let buttons = row.into_iter().map(|(b, bw)| { let r = Rect::new(x, bar.y + pad, bw, TOUCH); x += bw + gap; (r, b) }).collect();

        // the menu, above the bar's right end: what the bar has no room for
        let mut list = if narrow { vec![Btn::Farm, Btn::Diary, Btn::Camera] } else { Vec::new() };
        list.extend([Btn::Tour, Btn::Fullscreen, Btn::Feedback, Btn::Hide, Btn::NewGame]);
        let iw = 128.0;
        let rows = list.len().div_ceil(2) as f32;
        let keys = if compact { 0.0 } else { KEYS.len() as f32 * 20.0 + 12.0 };
        let (mw, mh) = (2.0 * iw + 3.0 * M, rows * (TOUCH + GAP) + 2.0 * M - GAP + keys);
        let menu = Rect::new((bar.right() - mw).max(M), bar.y - mh - M, mw, mh);
        let items = list.into_iter().enumerate()
            .map(|(i, b)| (Rect::new(menu.x + M + (i % 2) as f32 * (iw + M), menu.y + M + (i / 2) as f32 * (TOUCH + GAP), iw, TOUCH), b)).collect();

        let minimap = (!compact).then(|| Rect::new(w - M - 168.0, M, 168.0, 8.0 + 160.0 * MAP_H as f32 / MAP_W as f32));
        let side_top = minimap.map_or(M, |r| r.bottom() + M);
        let side_rect = if narrow { let sh = (h * 0.46).round(); Rect::new(M, bar.y - M - sh, w - 2.0 * M, sh) }
            else { Rect::new(w - M - 316.0, side_top, 316.0, bar.y - M - side_top) };
        // resources run from the chip to whatever is on the right
        let x = chip.right() + M;
        let right = match minimap { Some(r) => r.x - M, None if side && !narrow => side_rect.x - M, None => w - M };
        let stores = Rect::new(x, M, right - x, if narrow || !compact { 2.0 * STORE_H + GAP } else { STORE_H });
        let kw = (w - 2.0 * M).min(1000.0);
        let book = Rect::new(((w - kw) / 2.0).round(), M, kw, bar.y - 2.0 * M);
        let back = Rect::new(((w - 136.0) / 2.0).round(), bar.y - M - TOUCH, 136.0, TOUCH);
        let tab = Rect::new(((w - 72.0) / 2.0).round(), h - TOUCH - 4.0, 72.0, TOUCH);
        Layout { w, h, compact, narrow, chip, stores, minimap, bar, buttons, menu, items, side: side_rect, book, back, tab }
    }

    /// The part of the screen between the top and the bar.
    pub fn free(&self) -> Rect { Rect::new(0.0, 0.0, self.w, self.bar.y) }

    /// The button at a point (HUD pixels), if it can be seen.
    pub fn button_at(&self, p: Vec2, panels: &Panels) -> Option<Btn> {
        if !panels.shown { return None; }
        if panels.back && self.back.contains(p) { return Some(Btn::Camera); }
        self.buttons.iter().chain(self.items.iter().filter(|_| panels.menu)).find(|b| b.0.contains(p)).map(|b| b.1)
    }

    /// Is this point on a panel (so a press there must not drag or tap the map)? `sheet` is the open character sheet.
    pub fn covers(&self, p: Vec2, panels: &Panels, sheet: Option<Rect>) -> bool {
        if panels.book.is_some() { return true; }
        if !panels.shown { return self.tab.contains(p); }
        self.bar.contains(p) || self.chip.contains(p) || self.stores_at(p) || self.minimap.is_some_and(|r| r.contains(p))
            || (panels.menu && self.menu.contains(p)) || (panels.back && self.back.contains(p)) || sheet.is_some_and(|r| r.contains(p))
    }

    /// On the resource chips' rows (a tap opens the farm book).
    pub fn stores_at(&self, p: Vec2) -> bool { self.stores.contains(p) }
}

/// The corner of a panel that closes it.
pub fn close_rect(panel: Rect) -> Rect { Rect::new(panel.right() - TOUCH - 2.0, panel.y + 2.0, TOUCH, TOUCH) }

/// The keyboard, spelled out in the menu on a big screen.
const KEYS: [&str; 5] = ["1-4 speed   P pause   +/- zoom", "D diary   S save   F full screen", "V camera   C tour   Up/Down panels", "Free camera: arrows or WASD", "Esc close, or quit"];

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

thread_local! {
    /// The minimap picture and when it was last redrawn (the whole map is too many tiles to draw each frame).
    static MINIMAP: std::cell::RefCell<Option<(Texture2D, f64)>> = const { std::cell::RefCell::new(None) };
}

/// Whole-map overview, redrawn every two seconds; the farmer is a blinking dot.
fn draw_minimap(world: &World, r: Rect) {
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
    panel(r, PANEL, EDGE);
    let m = inset(r, 4.0);
    if let Some(tex) = tex { draw_texture_ex(&tex, m.x, m.y, WHITE, DrawTextureParams { dest_size: Some(vec2(m.w, m.h)), ..Default::default() }); }
    let k = m.w / MAP_W as f32;
    let blink = if (get_time() * 2.0) as i64 % 2 == 0 { WHITE } else { YELLOW };
    draw_rectangle(m.x + world.agent.x * k - 1.5, m.y + world.agent.y * k - 1.5, 3.0, 3.0, blink);
}

/// Little season pictures for the top chip: blossom, sun, leaf, snowflake.
/// Blossom, a slice of melon, a leaf, a snowflake: never a sun, which would argue with the weather written under it.
const SEASON_ART: [[&str; 9]; 4] = [
    ["..pp.pp..", ".pppppp..", "ppppppppp", ".pppyypp.", "..pyyyp..", ".pppyypp.", "ppppppppp", "..pppppp.", "..pp.pp.."],
    [".........", "gmmmmmmmg", "gmmkmkmmg", "gmmmmmmmg", ".gmkmkmg.", ".gmmmmmg.", "..ggmgg..", "....g....", "........."],
    [".......o.", "....ooooo", "...ooroo.", "..oorooo.", ".ooroooo.", ".oroooo..", ".rooooo..", "r.ooo....", "r........"],
    ["....w....", ".w..w..w.", "..w.w.w..", "...www...", "wwwwwwwww", "...www...", "..w.w.w..", ".w..w..w.", "....w...."],
];

fn season_icon(s: Season, x: f32, y: f32) {
    for (j, row) in SEASON_ART[s as usize].iter().enumerate() {
        for (i, c) in row.chars().enumerate() {
            let c = match c {
                'p' => Color::new(0.96, 0.62, 0.72, 1.0), 'y' => Color::new(0.98, 0.82, 0.3, 1.0), 'o' => Color::new(0.93, 0.55, 0.22, 1.0),
                'r' => Color::new(0.66, 0.3, 0.16, 1.0), 'w' => Color::new(0.8, 0.92, 1.0, 1.0),
                'g' => Color::new(0.45, 0.72, 0.35, 1.0), 'm' => Color::new(0.92, 0.36, 0.34, 1.0), 'k' => Color::new(0.2, 0.12, 0.14, 1.0), _ => continue,
            };
            draw_rectangle(x + i as f32 * 2.0, y + j as f32 * 2.0, 2.0, 2.0, c);
        }
    }
}

/// The top chip: the game's name, season, day and clock, the weather, and a strip that fills through the day with
/// the sun or moon riding on it.
fn draw_chip(world: &World, r: Rect) {
    panel(r, PANEL, EDGE);
    label("Cozy Farm", r.x + 10.0, r.y + 17.0);
    season_icon(world.season(), r.x + 10.0, r.y + 23.0);
    draw_text(format!("Day {}", world.day()), r.x + 34.0, r.y + 39.0, 20.0, CREAM);
    let clock = clock(world);
    draw_text(&clock, r.right() - 12.0 - text_w(&clock, 20.0), r.y + 39.0, 20.0, GOLD_TEXT);
    draw_text(format!("{} {}C", world.weather.label(), world.temperature().round() as i32), r.x + 10.0, r.y + 56.0, 15.0, MUTED);
    let (x, w) = (r.x + 96.0, r.w - 108.0);
    draw_rectangle(x, r.y + 49.0, w, 4.0, Color::new(0.75, 0.62, 0.35, 0.6));
    for k in [0.0, 0.8] { draw_rectangle(x + w * k, r.y + 49.0, w * 0.2, 4.0, Color::new(0.25, 0.27, 0.5, 1.0)); }
    let sun = if world.is_night() { Color::new(0.85, 0.88, 1.0, 1.0) } else { GOLD };
    draw_circle(x + w * world.phase() as f32, r.y + 51.0, 4.0, sun);
}

pub fn clock(world: &World) -> String {
    let h = world.phase() * 24.0;
    format!("{:02}:{:02}", h as u32, (h.fract() * 60.0) as u32)
}

/// How many resource chips fit: their rects, in the order of `texts`, row by row.
pub fn store_chips(area: Rect, texts: &[String]) -> Vec<Rect> {
    let (mut x, mut y) = (area.x, area.y);
    let mut out = Vec::new();
    for t in texts {
        let w = (24.0 + 8.0 + 6.0 + text_w(t, BODY)).ceil();
        if x + w > area.right() + 0.5 { x = area.x; y += STORE_H + GAP; }
        if y + STORE_H > area.bottom() + 0.5 || x + w > area.right() + 0.5 { break; }
        out.push(Rect::new(x, y, w, STORE_H));
        x += w + GAP;
    }
    out
}

/// The buttons' state, for their labels and lights.
pub struct Lights { pub speed: f32, pub paused: bool, pub gusts: u32, pub armed: bool, pub free_cam: bool, pub tour: bool, pub fullscreen: bool }

/// `named`: in the menu, where a word has to say what it is about.
pub fn btn_label(b: Btn, l: &Lights, named: bool) -> String {
    match b {
        Btn::Pause => String::new(), // drawn as a sign
        Btn::Speed(i) => format!("{}x", SPEEDS[i]),
        Btn::Wind if l.armed => "Tap map".into(),
        Btn::Wind => format!("Wind {}", l.gusts),
        Btn::Camera if named => if l.free_cam { "Camera: free" } else { "Camera: follow" }.into(),
        Btn::Camera => if l.free_cam { "Free" } else { "Follow" }.into(),
        Btn::Farm => "Farm".into(), Btn::Diary => "Diary".into(), Btn::Menu => "Menu".into(), Btn::Tour => "Tour".into(),
        Btn::Fullscreen => "Full screen".into(), Btn::Hide => "Hide panels".into(), Btn::Feedback => "Feedback".into(), Btn::NewGame => "New game".into(),
    }
}

fn draw_btn(r: Rect, b: Btn, l: &Lights, p: &Panels, named: bool) {
    let lit = match b {
        Btn::Pause => l.paused, Btn::Speed(i) => !l.paused && l.speed == SPEEDS[i], Btn::Wind => l.armed, Btn::Camera => l.free_cam,
        Btn::Farm => p.book == Some(Book::Farm), Btn::Diary => p.book == Some(Book::Diary), Btn::Menu => p.menu,
        Btn::Tour => l.tour, Btn::Fullscreen => l.fullscreen, _ => false,
    };
    button(r, &btn_label(b, l, named), lit);
    if b == Btn::Pause {
        let (c, ink) = (r.center(), if lit { INK } else { CREAM });
        if l.paused { draw_triangle(vec2(c.x - 5.0, c.y - 8.0), vec2(c.x - 5.0, c.y + 8.0), vec2(c.x + 8.0, c.y), ink); }
        else { for x in [-7.0, 2.0] { draw_rectangle(c.x + x, c.y - 8.0, 5.0, 16.0, ink); } }
    }
    if b == Btn::Wind && l.gusts == 0 { panel(r, Color::new(0.09, 0.08, 0.12, 0.5), EDGE); }
}

/// Everything at rest over the map: chips and minimap at the top, the bar and its menu at the bottom. `slide` runs
/// from 1 (shown) to 0 (hidden past the edges); `top`: draw the top row too (a letter may need its place).
pub fn draw_hud(l: &Layout, world: &World, lights: &Lights, p: &Panels, slide: f32, top: bool, icon: &dyn Fn(usize, f32, f32, f32)) {
    if slide < 0.5 {
        panel(l.tab, PANEL, EDGE);
        let c = l.tab.center();
        draw_triangle(vec2(c.x - 9.0, c.y + 4.0), vec2(c.x + 9.0, c.y + 4.0), vec2(c.x, c.y - 5.0), CREAM);
    }
    if slide <= 0.0 { return; }
    let up = |r: Rect| Rect::new(r.x, r.y - (1.0 - slide) * 150.0, r.w, r.h);
    let down = |r: Rect| Rect::new(r.x, r.y + (1.0 - slide) * 150.0, r.w, r.h);
    if top { draw_top(l, world, up, icon); }
    if p.back { button(l.back, "Back to farmer", false); }
    panel(down(l.bar), PANEL, EDGE);
    for &(r, b) in &l.buttons { draw_btn(down(r), b, lights, p, false); }
    if p.menu {
        panel(l.menu, Color { a: 0.95, ..PANEL }, EDGE);
        for &(r, b) in &l.items { draw_btn(r, b, lights, p, true); }
        if !l.compact {
            let y = l.items.last().map_or(l.menu.y, |i| i.0.bottom());
            for (i, k) in KEYS.iter().enumerate() { draw_text(k, l.menu.x + 12.0, y + 24.0 + i as f32 * 20.0, 15.0, MUTED); }
        }
    }
}

/// The top row: chip, today's event, resources, minimap; `up` moves each where the slide has it.
fn draw_top(l: &Layout, world: &World, up: impl Fn(Rect) -> Rect, icon: &dyn Fn(usize, f32, f32, f32)) {
    draw_chip(world, up(l.chip));
    if let Some(r) = l.minimap { draw_minimap(world, up(r)); }
    let all = stores(world);
    let texts: Vec<String> = all.iter().map(|s| s.text.clone()).collect();
    for (s, r) in all.iter().zip(store_chips(up(l.stores), &texts)) {
        panel(r, PANEL, EDGE);
        icon(s.icon, r.x + 6.0, r.y + 5.0, 18.0);
        draw_text(&s.text, r.x + 29.0, r.y + 19.0, BODY, s.color);
    }
    if let Some((t, c)) = event_tag(world) {
        let r = up(Rect::new(l.chip.x, l.chip.bottom() + GAP, text_w(t, 15.0) + 20.0, 24.0));
        panel(r, PANEL, c);
        centred(t, r, 15.0, c);
    }
}

/// The New Game card's two answers, in this order: Yes (wipes the farm) on the left, No on the right.
pub const CONFIRM_LABELS: [&str; 2] = ["Yes, start over", "No, keep it"];

/// A question or a greeting in the middle of the screen: title, wrapped lines, buttons side by side.
pub struct Modal { pub rect: Rect, title: &'static str, lines: Vec<String>, pub buttons: Vec<Rect>, labels: &'static [&'static str] }

impl Modal {
    pub fn new(l: &Layout, title: &'static str, text: &str, labels: &'static [&'static str]) -> Modal {
        let w = (l.w - 24.0).min(480.0);
        let lines = wrap(text, BODY, w - 40.0);
        let h = 58.0 + lines.len() as f32 * 22.0 + 14.0 + TOUCH + 18.0;
        let rect = Rect::new(((l.w - w) / 2.0).round(), ((l.h - h) * 0.42).round().max(4.0), w, h);
        let n = labels.len() as f32;
        let bw = ((w - 40.0 - (n - 1.0) * 20.0) / n).min(200.0);
        let x0 = rect.x + (w - n * bw - (n - 1.0) * 20.0) / 2.0;
        let buttons = (0..labels.len()).map(|i| Rect::new(x0 + i as f32 * (bw + 20.0), rect.bottom() - 18.0 - TOUCH, bw, TOUCH)).collect();
        Modal { rect, title, lines, buttons, labels }
    }

    /// The button at a point (HUD pixels).
    pub fn hit(&self, p: Vec2) -> Option<usize> { self.buttons.iter().position(|b| b.contains(p)) }

    /// `lit`: the button drawn in gold.
    pub fn draw(&self, l: &Layout, lit: usize) {
        draw_rectangle(0.0, 0.0, l.w, l.h, Color::new(0.0, 0.0, 0.0, 0.55));
        panel(self.rect, Color { a: 0.98, ..PANEL }, EDGE);
        centred(self.title, Rect::new(self.rect.x, self.rect.y + 10.0, self.rect.w, 40.0), 26.0, GOLD_TEXT);
        for (i, t) in self.lines.iter().enumerate() {
            centred(t, Rect::new(self.rect.x, self.rect.y + 56.0 + i as f32 * 22.0, self.rect.w, 22.0), BODY, CREAM);
        }
        for (i, (r, t)) in self.buttons.iter().zip(self.labels).enumerate() { button(*r, t, i == lit); }
    }

    #[cfg(test)]
    pub fn fits(&self, l: &Layout) -> bool {
        self.rect.y >= 0.0 && self.rect.bottom() <= l.h && self.lines.iter().all(|t| text_w(t, BODY) <= self.rect.w - 24.0)
            && self.buttons.iter().zip(self.labels).all(|(r, t)| text_w(t, BODY) + 8.0 <= r.w)
    }
}

pub fn confirm_card(l: &Layout) -> Modal {
    Modal::new(l, "Start a new game?", "This erases your farm and its save. It cannot be undone.", &CONFIRM_LABELS)
}

pub fn welcome_card(l: &Layout) -> Modal {
    Modal::new(l, "Cozy Farm", if l.compact {
        "This farmer runs their own life: farming, fishing, building. You just watch.\n\nTap someone to see what they are up to. The farm saves itself every day."
    } else {
        "This farmer runs their own life: farming, fishing, building. You just watch.\n\nClick someone to see what they are up to and why. Drag the map to look around. The farm saves itself every day."
    }, &["Start"])
}

pub fn consent_card(l: &Layout) -> Modal {
    Modal::new(l, "Help improve the game?", "At the end of each game day, one anonymous row of numbers is sent (time use, food, fainting). No personal data.", &["Yes, send", "No"])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pages::{diary_page, farm_page, person_page};
    use crate::render::{Dialogue, Letter};
    use crate::sim::story::{all_scenes, Who, FOLK};

    /// Phones both ways up (small to large), a tablet, laptop, desktop and 4K windows, in screen pixels.
    const SCREENS: [(f32, f32); 13] = [(320., 568.), (360., 640.), (390., 844.), (390., 664.), (430., 932.), (568., 320.), (667., 375.), (844., 390.), (932., 430.),
        (768., 1024.), (1152., 842.), (1280., 720.), (3840., 2160.)];

    fn layouts() -> impl Iterator<Item = (String, Layout)> {
        SCREENS.into_iter().flat_map(|(w, h)| [(true, true), (true, false), (false, false)].into_iter().map(move |(wind, side)| {
            let k = scale(w, h);
            (format!("{w}x{h} wind {wind} side {side}"), Layout::new(w / k, h / k, wind, side))
        }))
    }

    fn inside(r: Rect, o: Rect) -> bool { r.x >= o.x - 0.5 && r.y >= o.y - 0.5 && r.right() <= o.right() + 0.5 && r.bottom() <= o.bottom() + 0.5 }

    /// A story farm some weeks in, with stores, a log and a diary.
    fn farm() -> World {
        let mut w = World::new(7);
        w.advance_to(30, 0.4);
        w
    }

    /// On every screen: nothing runs off the edge, no two panels overlap, every button is a thumb high, apart from
    /// its neighbours and wide enough for all its labels, and each action is in the bar or the menu exactly once.
    #[test]
    fn panels_fit_every_screen_and_never_overlap() {
        for (name, l) in layouts() {
            let screen = Rect::new(0., 0., l.w, l.h);
            let mut panels = vec![l.chip, l.stores, l.side, l.bar];
            panels.extend(l.minimap);
            if !l.narrow && l.stores.right() > l.side.x { panels.retain(|r| *r != l.side); } // the sheet is closed here
            for (i, a) in panels.iter().enumerate() {
                assert!(inside(*a, screen), "{name}: {a:?} off screen");
                for b in &panels[..i] { assert!(!a.overlaps(b), "{name}: {a:?} over {b:?}"); }
            }
            assert!(inside(l.menu, screen) && !l.menu.overlaps(&l.bar) && inside(l.book, screen) && !l.book.overlaps(&l.bar), "{name}");
            let mut seen = Vec::new();
            for (set, home) in [(&l.buttons, l.bar), (&l.items, l.menu)] {
                for (i, &(r, b)) in set.iter().enumerate() {
                    assert!(inside(r, home) && r.h >= TOUCH && r.w >= TOUCH, "{name}: {b:?} {r:?}");
                    assert!(set[..i].iter().all(|o| !o.0.overlaps(&r)), "{name}: {b:?} overlaps");
                    assert!(!seen.contains(&b), "{name}: {b:?} twice");
                    seen.push(b);
                    for (armed, free_cam) in [(false, false), (true, true)] {
                        let t = btn_label(b, &Lights { speed: 1., paused: false, gusts: 3, armed, free_cam, tour: false, fullscreen: false }, home == l.menu);
                        assert!(drawable(&t) && text_w(&t, BODY) + 6.0 <= r.w, "{name}: {t} does not fit");
                    }
                }
            }
            for b in [Btn::Pause, Btn::Speed(0), Btn::Speed(3), Btn::Camera, Btn::Farm, Btn::Diary, Btn::Menu, Btn::Tour, Btn::Fullscreen, Btn::Hide, Btn::Feedback, Btn::NewGame] {
                assert!(seen.contains(&b), "{name}: no way to {b:?}");
            }
            if !l.compact { for k in KEYS { assert!(drawable(k) && text_w(k, 15.0) + 16.0 <= l.menu.w, "{k}"); } }
        }
        assert!(crate::platform::FEEDBACK_FORM.starts_with("https://docs.google.com/forms/") && crate::platform::FEEDBACK_FORM.ends_with("/viewform"));
    }

    /// Every letter, note, spoken line and stage direction of the story shows whole, above the bar, in a readable
    /// size, with its buttons clear of the words; in landscape the dialogue leaves the speakers in view.
    #[test]
    fn every_story_line_is_whole_on_every_screen() {
        for (name, l) in layouts() {
            let free = l.free();
            for line in all_scenes().flat_map(|s| s.lines) {
                if line.who == Who::Card {
                    let c = Letter::new(&l, line.text);
                    assert!(inside(c.rect, free) && inside(c.close, c.rect), "{name}: {}", line.text);
                    assert!(c.size >= 14.0, "{name}: size {} for {}", c.size, line.text);
                } else {
                    let d = Dialogue::new(&l, line.who, line.text);
                    assert!(inside(d.rect, free) && d.fits() && inside(d.next, d.rect) && inside(d.skip, d.rect) && !d.next.overlaps(&d.skip), "{name}: {}", line.text);
                    assert!(d.rect.h <= free.h * 0.5, "{name}: the box is {} high for {}", d.rect.h, line.text);
                }
            }
        }
    }

    /// The farm book, the diary and everyone's sheet stay within their columns and use only letters the font has.
    #[test]
    fn pages_never_run_past_their_panel() {
        let mut w = farm();
        assert!(!w.diary.is_empty() && !w.log.is_empty());
        w.agent.coins = 1000; // four digits
        w.story.flags = u32::MAX;
        for (name, l) in layouts() {
            assert!(farm_page(&w, l.book.w - 38.0).overflow() <= 0.0, "{name}: farm book");
            assert!(diary_page(&w, l.book.w - 38.0).overflow() <= 0.0, "{name}: diary");
            for p in FOLK.into_iter().chain([Who::Wren, Who::Biscuit, Who::Tobias, Who::Agnes, Who::June]).map(Person::Named).chain((0..4).map(Person::Villager)) {
                assert!(person_page(&w, p, l.side.w - 32.0).overflow() <= 0.0, "{name}: {p:?}");
                let (n, role) = crate::pages::name_role(&w, p);
                assert!(!n.is_empty() && drawable(&role) && text_w(&role, 15.0) + 62.0 + TOUCH <= l.side.w, "{name}: {role}");
            }
        }
    }

    /// A phone held upright shows the coins, wood and stone at least; a big screen shows every store.
    #[test]
    fn the_main_stores_always_show() {
        let mut w = farm();
        (w.agent.coins, w.agent.wood, w.agent.stone) = (1000, 100, 100);
        let texts: Vec<String> = crate::pages::stores(&w).iter().map(|s| s.text.clone()).collect();
        for (name, l) in layouts() {
            let chips = store_chips(l.stores, &texts);
            assert!(chips.len() >= if name.contains("side true") { 2 } else { 3 } && chips.iter().all(|c| inside(*c, l.stores)), "{name}: {}", chips.len());
            if !l.compact { assert_eq!(chips.len(), texts.len(), "{name}"); }
        }
    }

    /// New Game asks first: Yes and No are thumb-sized, apart and on the screen, and a tap in the middle of the card
    /// or a double tap on the menu's New Game button is not a Yes, so a stray tap never wipes a farm.
    #[test]
    fn new_game_card_needs_a_deliberate_yes() {
        for (name, l) in layouts() {
            for m in [confirm_card(&l), welcome_card(&l), consent_card(&l)] { assert!(m.fits(&l), "{name}: {}", m.title); }
            let c = confirm_card(&l);
            let (yes, no) = (c.buttons[0], c.buttons[1]);
            assert!(yes.right() + 16. <= no.x && yes.h >= TOUCH && yes.w >= 100., "{name}");
            assert_ne!(c.hit(vec2(l.w / 2., l.h / 2.)), Some(0));
            let new = l.items.iter().find(|i| i.1 == Btn::NewGame).unwrap().0;
            assert!(!yes.overlaps(&new), "{name}: a double tap on New Game would say yes");
        }
    }

    /// Taps: buttons answer only when they show, the menu's only while it is open, and panels keep taps off the map.
    #[test]
    fn taps_reach_only_what_shows() {
        let l = Layout::new(390., 844., true, false);
        let mut p = Panels { shown: true, menu: false, book: None, who: None, back: false, side_scroll: 0., book_scroll: 0. };
        let new = l.items.iter().find(|i| i.1 == Btn::NewGame).unwrap().0.center();
        assert_eq!(l.button_at(new, &p), None);
        assert!(!l.covers(new, &p, None) && l.covers(new, &p, Some(l.side)));
        p.menu = true;
        assert_eq!(l.button_at(new, &p), Some(Btn::NewGame));
        assert!(l.covers(new, &p, None));
        let pause = l.buttons[0].0.center();
        assert_eq!(l.button_at(pause, &p), Some(Btn::Pause));
        (p.shown, p.menu) = (false, false);
        assert_eq!(l.button_at(pause, &p), None);
        assert!(!l.covers(pause, &p, None) && l.covers(l.tab.center(), &p, None));
        p.shown = true;
        p.back = true;
        assert_eq!(l.button_at(l.back.center(), &p), Some(Btn::Camera));
        assert!(!l.back.overlaps(&l.bar) && text_w("Back to farmer", BODY) + 6. <= l.back.w);
        p.back = false;
        assert!(!l.covers(l.back.center(), &p, None));
        p.toggle(Book::Farm);
        assert!(p.book == Some(Book::Farm) && l.covers(vec2(200., 300.), &p, None));
        p.toggle(Book::Farm);
        assert!(p.book.is_none());
    }
}
