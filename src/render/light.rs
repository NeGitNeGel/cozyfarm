//! Wind, the day's colour veil, lamps and lit windows, snow cover and darkness.

use crate::*;

/// The wind now, 0..1 (it always blows from the west): a breeze with slow gusts, stronger in rain and storms.
/// Trees, the scarecrow, smoke, sails, rain and falling leaves all follow it. Real time, so it stays smooth.
pub(crate) fn wind_now(world: &World, t: f64) -> f32 {
    let t = t as f32;
    let base = if world.storm_now() { 0.95 } else if world.raining_now() { 0.55 } else if world.weather == Weather::Snow { 0.4 } else { 0.3 };
    let gust = 0.55 + 0.45 * ((t * 0.31).sin() * (t * 0.117 + 1.7).sin()).abs().sqrt();
    (base * gust).min(1.0)
}

/// Darkness overlay alpha for the current time of day.
/// Daylight hours (heat veils are drawn only then).
pub(crate) fn p_day_ok(phase: f64) -> bool { (0.25..0.8).contains(&phase) }

/// Colour and strength of the veil laid over the world through the day (phase 0 midnight .. 0.5 noon):
/// deep blue at night, violet then amber at dawn and dusk, warm in the early and late hours, clear at midday.
pub(crate) fn day_curve(phase: f64) -> [f32; 4] {
    pub(crate) const K: [(f32, [f32; 4]); 11] = [
        (0.00, [0.03, 0.05, 0.16, 0.62]), (0.17, [0.05, 0.07, 0.20, 0.58]), (0.215, [0.30, 0.20, 0.42, 0.40]),
        (0.25, [0.95, 0.52, 0.30, 0.22]), (0.32, [1.00, 0.82, 0.55, 0.07]), (0.42, [1.0, 1.0, 1.0, 0.0]),
        (0.64, [1.0, 1.0, 1.0, 0.0]), (0.74, [1.00, 0.62, 0.28, 0.16]), (0.79, [0.62, 0.26, 0.36, 0.34]),
        (0.85, [0.07, 0.07, 0.22, 0.56]), (1.00, [0.03, 0.05, 0.16, 0.62]),
    ];
    let p = phase.rem_euclid(1.0) as f32;
    let i = K.iter().rposition(|k| k.0 <= p).unwrap_or(0).min(K.len() - 2);
    let (a, b) = (K[i], K[i + 1]);
    let t = ((p - a.0) / (b.0 - a.0)).clamp(0.0, 1.0);
    let t = t * t * (3.0 - 2.0 * t);
    std::array::from_fn(|j| a.1[j] + (b.1[j] - a.1[j]) * t)
}

/// A light on the map: centre and radius in tiles, strength 0..1.
#[derive(Clone, Copy)]
pub(crate) struct Light { pub(crate) x: f32, pub(crate) y: f32, pub(crate) r: f32, pub(crate) k: f32 }

/// How much a set of lights brightens the world point (x, y) in tiles, 0..1.
pub(crate) fn light_at(lights: &[Light], x: f32, y: f32) -> f32 {
    let mut l = 0.0;
    for s in lights {
        let d2 = (x - s.x).powi(2) + (y - s.y).powi(2);
        if d2 < s.r * s.r { let f = 1.0 - d2.sqrt() / s.r; l += s.k * f * f; }
    }
    l.min(1.0)
}

/// The light layer: the day-curve veil as a mesh over the view with a corner every half tile. Lights thin the
/// veil and warm it, and the colours blend smoothly between corners, so pools of lamplight have soft edges.
/// `cam` is the view's top-left in world pixels, `top` the screen y where the map starts.
pub(crate) fn draw_light_layer(veil: [f32; 4], lights: &[Light], cam: (f32, f32), ts: f32, top: f32, w: f32, h: f32) {
    use macroquad::models::{draw_mesh, Mesh, Vertex};
    if veil[3] < 0.01 { return; }
    let step = ts / 2.0;
    let (cols, rows) = ((w / step) as usize + 2, (h / step) as usize + 2);
    let (ox, oy) = (-(cam.0.rem_euclid(step)), -(cam.1.rem_euclid(step)));
    let corner = |i: usize, j: usize| -> Vertex {
        let (sx, sy) = (ox + i as f32 * step, oy + j as f32 * step);
        let l = light_at(lights, (cam.0 + sx) / ts, (cam.1 + sy) / ts);
        let warm = [1.0, 0.7, 0.35];
        let c = Color::new(veil[0] + (warm[0] - veil[0]) * l, veil[1] + (warm[1] - veil[1]) * l, veil[2] + (warm[2] - veil[2]) * l, veil[3] * (1.0 - 0.88 * l));
        Vertex::new(sx, top + sy, 0.0, 0.0, 0.0, c)
    };
    let mut upper: Vec<Vertex> = (0..=cols).map(|i| corner(i, 0)).collect();
    for j in 1..=rows {
        let lower: Vec<Vertex> = (0..=cols).map(|i| corner(i, j)).collect();
        let mut vertices = upper.clone();
        vertices.extend_from_slice(&lower);
        let n = (cols + 1) as u16;
        let mut indices = Vec::with_capacity(cols * 6);
        for i in 0..cols as u16 { indices.extend_from_slice(&[i, i + 1, n + i + 1, i, n + i + 1, n + i]); }
        draw_mesh(&Mesh { vertices, indices, texture: None });
        upper = lower;
    }
}

/// A lit window: (light centre x, y in tiles, pane top-left in tiles, pane size in tiles, strength).
pub(crate) type LitWindow = (f32, f32, (f32, f32), (f32, f32), f32);

/// Windows that glow after dark: (see `LitWindow`).
/// The house stays lit in the evening and goes dark once the farmer is asleep past midnight; the barn, coop and
/// mill show a dim lamp.
pub(crate) fn lit_windows(world: &World, sleeping: bool) -> Vec<LitWindow> {
    let p = world.phase();
    let mut v = Vec::new();
    if darkness(p) < 0.05 { return v; }
    let t = sprites::TILE as f32;
    let mut add = |pic: usize, left: f32, bottom: f32, k: f32| {
        let h = sprites_bld::all_heights()[pic] as f32;
        for &(x, y, w, hh) in sprites_bld::windows(pic) {
            let (wx, wy) = (left + x as f32 / t, bottom - (h - y as f32) / t);
            v.push((wx + w as f32 / t / 2.0, wy + hh as f32 / t, (wx, wy), (w as f32 / t, hh as f32 / t), k));
        }
    };
    let late = sleeping && (0.0..0.2).contains(&p);
    if !late { add((world.agent.house_lvl as usize).min(3), (HOUSE.0 - 1) as f32, (HOUSE.1 + 1) as f32, 1.0); }
    for (b, pic) in [(Building::Barn, sprites_bld::BARN), (Building::Coop, sprites_bld::COOP), (Building::Windmill, sprites_bld::WINDMILL)] {
        if world.has(b) { let (x, y) = b.site(); add(pic, x as f32, (y + 1) as f32, 0.5); }
    }
    v
}

/// How much snow lies on the ground, 0..1: it settles through the first day of winter and melts through the
/// first day of spring.
pub(crate) fn snow_cover(day: u32, phase: f64) -> f32 {
    let into = ((day.max(1) - 1) % sim::SEASON_DAYS) as f32 + phase as f32;
    match sim::season_of(day) {
        Season::Winter => (into / 0.9).min(1.0),
        Season::Spring => 1.0 - (into / 1.2).min(1.0),
        _ => 0.0,
    }
}

pub(crate) fn darkness(phase: f64) -> f32 {
    // brightest at noon (0.5), darkest at midnight (0.0)
    let light = (phase * std::f64::consts::TAU - std::f64::consts::PI).cos() as f32; // -1 midnight .. 1 noon
    ((0.3 - light) * 0.55).clamp(0.0, 0.6)
}
