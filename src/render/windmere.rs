//! Windmere's story places, render-only: Tobias's field, the broken Two-Penny Bridge, fog over the Thorne side,
//! place names on the map, Millbrook's shop signs and rumor board. Tobias's cottage, the Whistler and the
//! greenhouse ruin are depth-sorted objects drawn in main.rs (they need the sprite atlas).

use crate::*;
use sim::story::Place;
use sim::terrain::{river_x, STILLWATER, THORNE_Y, TOBIAS, TOBIAS_FIELD, TWO_PENNY_Y, WHISTLER};

/// Where the map is on screen: tile size, pixel scale and camera.
pub(crate) struct MapView { pub ts: f32, pub scale: f32, pub cam: (f32, f32) }

impl MapView {
    fn at(&self, x: f32, y: f32) -> (f32, f32) { (x * self.ts - self.cam.0, y * self.ts - self.cam.1) }
    fn visible(&self, x: f32, y: f32, pad: f32) -> bool {
        let (sx, sy) = self.at(x, y);
        sx > -pad * self.ts && sx < screen_width() + pad * self.ts && sy > -pad * self.ts && sy < screen_height() + pad * self.ts
    }
}

/// Ground-level pieces, drawn over the tiles: Tobias's fenced rows and what is left of the Two-Penny Bridge.
pub(crate) fn draw_windmere_ground(v: &MapView, seed: u32, season: Season, mended: bool, sections: u32) {
    let (ts, s) = (v.ts, v.scale);
    let f = TOBIAS_FIELD;
    if v.visible(f.0 as f32 + 3.0, f.1 as f32, 6.0) {
        let (fx, fy) = v.at(f.0 as f32, f.1 as f32);
        let (fw, fh) = (f.2 as f32 * ts, f.3 as f32 * ts);
        let soil = if season == Season::Winter { Color::new(0.62, 0.55, 0.5, 1.0) } else { Color::new(0.45, 0.31, 0.19, 1.0) };
        draw_rectangle(fx, fy, fw, fh, soil);
        for row in 0..f.3 * 2 {
            let ry = fy + (row as f32 + 0.5) * ts * 0.5;
            draw_rectangle(fx + s, ry, fw - 2.0 * s, s, Color::new(0.32, 0.21, 0.12, 1.0));
            // his rows are always a little ahead of Wren's
            if season != Season::Winter {
                let green = if season == Season::Autumn { Color::new(0.75, 0.55, 0.2, 1.0) } else { Color::new(0.35, 0.62, 0.25, 1.0) };
                let mut x = fx + 2.0 * s + (row % 2) as f32 * 2.0 * s;
                while x < fx + fw - 3.0 * s { draw_rectangle(x, ry - 2.0 * s, 2.0 * s, 2.0 * s, green); x += 4.0 * s; }
            }
        }
        // a low fence of posts and rails round it
        let wood = Color::new(0.42, 0.28, 0.16, 1.0);
        for (x0, y0, x1, y1) in [(fx, fy, fx + fw, fy), (fx, fy + fh, fx + fw, fy + fh), (fx, fy, fx, fy + fh), (fx + fw, fy, fx + fw, fy + fh)] {
            draw_line(x0, y0, x1, y1, 1.5 * s, wood);
        }
        let mut px = fx;
        while px <= fx + fw + 0.5 { draw_rectangle(px - s, fy - 3.0 * s, 2.0 * s, 4.0 * s, wood); draw_rectangle(px - s, fy + fh - 3.0 * s, 2.0 * s, 4.0 * s, wood); px += ts; }
    }
    // the Two-Penny Bridge: a stub of planks from each bank and a gap where the middle fell in
    let rx = river_x(TWO_PENNY_Y, seed);
    if v.visible(rx, TWO_PENNY_Y as f32, 4.0) {
        let plank = Color::new(0.5, 0.35, 0.21, 1.0);
        let gap = Color::new(0.3, 0.2, 0.11, 1.0);
        let y = TWO_PENNY_Y as f32 + 0.18;
        // a section at a time: the west stub reaches further as the winter goes on; mended, one span bank to bank
        let spans = if mended { [(rx - 2.6, rx + 2.6), (rx + 2.6, rx + 2.6)] } else { [(rx - 2.4, rx - 0.7 + 0.45 * sections as f32), (rx + 0.8, rx + 2.4)] };
        for (a, b) in spans.into_iter().filter(|s| s.1 > s.0) {
            let (x0, y0) = v.at(a, y);
            let (x1, _) = v.at(b, y);
            draw_rectangle(x0, y0, x1 - x0, 0.64 * ts, plank);
            let mut k = x0;
            while k < x1 { draw_rectangle(k, y0, s, 0.64 * ts, gap); k += 0.25 * ts; }
            // a broken end: ragged plank tips
            let tip = if a < rx { x1 } else { x0 };
            if !mended { for j in 0..3 { draw_rectangle(tip - s, y0 + j as f32 * 0.22 * ts, 2.0 * s, 0.12 * ts, plank); } }
            // posts in the water
            draw_rectangle(x0 + 0.1 * ts, y0 + 0.64 * ts, 2.0 * s, 0.3 * ts, gap);
            draw_rectangle(x1 - 0.1 * ts - 2.0 * s, y0 + 0.64 * ts, 2.0 * s, 0.3 * ts, gap);
        }
    }
}

/// Fog over the Thorne side: thick past the river bank, drifting slowly (vt is the render clock). Drawn as a
/// mesh with the fog's thickness at every tile corner, so it shades smoothly instead of in squares.
pub(crate) fn draw_thorne_fog(v: &MapView, seed: u32, vt: f32, thick_scale: f32) {
    use macroquad::models::{draw_mesh, Mesh, Vertex};
    let ts = v.ts;
    let x0 = (v.cam.0 / ts).floor().max(0.0) as usize;
    let y0 = ((v.cam.1 / ts).floor().max(0.0) as usize).max(THORNE_Y.saturating_sub(3));
    let x1 = (((v.cam.0 + screen_width()) / ts).ceil() as usize + 1).min(MAP_W);
    let y1 = (((v.cam.1 + screen_height()) / ts).ceil() as usize + 1).min(MAP_H);
    if y1 <= y0 || x1 <= x0 { return; }
    let thick = |x: usize, y: usize| -> f32 {
        let bank = river_x(y.min(MAP_H - 1), seed) + 1.2;
        let depth = (y as f32 + 1.0 - THORNE_Y as f32).min(x as f32 - bank);
        let drift = ((x as f32 * 0.35 + vt * 0.12).sin() * (y as f32 * 0.4 - vt * 0.09).cos()) * 0.07;
        (((depth + 1.5) / 4.5).clamp(0.0, 1.0) * 0.85 + drift * (depth > 0.0) as u8 as f32).clamp(0.0, 0.9) * thick_scale
    };
    // a draw batch holds only `BATCH` vertices/indices, and a zoomed-out view spans far more
    // tiles than that (the far corner was cut off). So draw blocks of BLOCK x BLOCK tiles; each block shares its
    // edge corners with its neighbours, and thick() is per corner, so the blocks join without a seam.
    const BLOCK: usize = 16;
    const { assert!((BLOCK + 1) * (BLOCK + 1) < crate::BATCH.0 && BLOCK * BLOCK * 6 < crate::BATCH.1) };
    let mut by = y0;
    while by < y1 {
        let ey = (by + BLOCK).min(y1);
        let mut bx = x0;
        while bx < x1 {
            let ex = (bx + BLOCK).min(x1);
            let cols = ex - bx;
            let mut vertices = Vec::with_capacity((cols + 1) * (ey - by + 1));
            for y in by..=ey { for x in bx..=ex {
                let (sx, sy) = v.at(x as f32, y as f32);
                let c = Color::new(0.88, 0.9, 0.93, thick(x, y));
                vertices.push(Vertex::new(sx, sy, 0.0, 0.0, 0.0, c));
            } }
            let mut indices: Vec<u16> = Vec::with_capacity(cols * (ey - by) * 6);
            let w = cols + 1;
            for j in 0..ey - by { for i in 0..cols {
                let a = (j * w + i) as u16;
                let (b, c, d) = (a + 1, a + w as u16, a + w as u16 + 1);
                indices.extend_from_slice(&[a, b, c, b, d, c]);
            } }
            draw_mesh(&Mesh { vertices, indices, texture: None });
            bx = ex;
        }
        by = ey;
    }
}

/// A place name on the map: small cream letters with a shadow, centred on (x, y) in tiles.
fn label(v: &MapView, text: &str, x: f32, y: f32) {
    if !v.visible(x, y, 3.0) { return; }
    let size = 7.0 * v.scale;
    let (sx, sy) = v.at(x, y);
    let w = measure_text(text, None, size as u16, 1.0).width;
    draw_text(text, sx - w / 2.0 + v.scale, sy + v.scale, size, Color::new(0.1, 0.08, 0.06, 0.8));
    draw_text(text, sx - w / 2.0, sy, size, Color::new(1.0, 0.96, 0.84, 1.0));
}

/// The names of Windmere's places outside Millbrook.
pub(crate) fn draw_place_names(v: &MapView, seed: u32) {
    label(v, "Tobias's farm", TOBIAS.0 as f32 - 1.5, TOBIAS.1 as f32 - 3.4);
    label(v, "The Whistler", WHISTLER.0 as f32 + 1.0, WHISTLER.1 as f32 - 3.6);
    label(v, "Stillwater", STILLWATER.0 as f32 + STILLWATER.2 as f32 / 2.0, STILLWATER.1 as f32 + STILLWATER.3 as f32 / 2.0 + 0.3);
    label(v, "Two-Penny Bridge", river_x(TWO_PENNY_Y, seed), TWO_PENNY_Y as f32 - 0.4);
    let ty = THORNE_Y as f32 + 7.0;
    label(v, "Thorne side", river_x(ty as usize, seed) + 9.0, ty);
}

/// A shop's sign above its cottage roof (`left`, `top` = the cottage picture's top-left on screen).
pub(crate) fn draw_shop_sign(name: &str, left: f32, top: f32, scale: f32) {
    let size = 6.0 * scale;
    let w = measure_text(name, None, size as u16, 1.0).width + 6.0 * scale;
    let (x, y) = (left + 24.0 * scale - w / 2.0, top - 2.0 * scale);
    draw_rectangle(x, y - size, w, size + 3.0 * scale, Color::new(0.38, 0.24, 0.14, 1.0));
    draw_rectangle_lines(x, y - size, w, size + 3.0 * scale, scale, Color::new(0.22, 0.13, 0.07, 1.0));
    draw_text(name, x + 3.0 * scale, y - scale * 0.5, size, Color::new(1.0, 0.94, 0.78, 1.0));
}

/// The rumor board on Millbrook's square: a board on two posts with notes pinned to it (bottom-left at x, y).
pub(crate) fn draw_rumor_board(x: f32, y: f32, scale: f32, notes: usize) {
    let wood = Color::new(0.4, 0.26, 0.15, 1.0);
    draw_rectangle(x + 3.0 * scale, y - 8.0 * scale, 2.0 * scale, 8.0 * scale, wood);
    draw_rectangle(x + 11.0 * scale, y - 8.0 * scale, 2.0 * scale, 8.0 * scale, wood);
    draw_rectangle(x + scale, y - 17.0 * scale, 14.0 * scale, 10.0 * scale, Color::new(0.55, 0.38, 0.22, 1.0));
    draw_rectangle_lines(x + scale, y - 17.0 * scale, 14.0 * scale, 10.0 * scale, scale, wood);
    // two old notes, and a new one for each job still open
    for &(nx, ny, c) in [(3.0, 15.0, Color::new(0.97, 0.95, 0.88, 1.0)), (8.0, 14.0, Color::new(0.92, 0.88, 0.7, 1.0)),
        (5.0, 11.0, Color::new(0.85, 0.9, 0.97, 1.0)), (10.0, 11.0, Color::new(0.97, 0.85, 0.85, 1.0)), (2.0, 9.0, Color::new(0.88, 0.95, 0.85, 1.0))].iter().take(notes) {
        draw_rectangle(x + nx * scale, y - ny * scale, 4.0 * scale, 3.0 * scale, c);
    }
}

/// Gordon, Pip's pumpkin: grows by the house all autumn, then sits at the greenhouse after the frost night until the fair.
pub(crate) fn draw_gordon(v: &MapView, world: &World) {
    if !world.story.on || world.season() != Season::Autumn || !world.story.played(27) || world.story.played(29) { return; }
    let saved = world.story.played(28);
    let (px, py) = world.place_xy(if saved { Place::GreenhouseRuin } else { Place::House });
    let (x, y) = if saved { (px as f32 + 2.2, py as f32 + 0.9) } else { (px as f32 - 2.4, py as f32 + 1.2) };
    if !v.visible(x, y, 2.0) { return; }
    let ((sx, sy), ts) = (v.at(x, y), v.ts);
    let (rind, shade, stem) = (Color::new(0.93, 0.52, 0.13, 1.0), Color::new(0.72, 0.36, 0.08, 1.0), Color::new(0.3, 0.5, 0.2, 1.0));
    draw_ellipse(sx, sy + 0.42 * ts, 0.9 * ts, 0.18 * ts, 0.0, Color::new(0.0, 0.0, 0.0, 0.22));
    draw_ellipse(sx, sy, 0.82 * ts, 0.55 * ts, 0.0, shade);
    for dx in [-0.42, 0.0, 0.42] { draw_ellipse(sx + dx * ts, sy - 0.02 * ts, 0.3 * ts, 0.5 * ts, 0.0, rind); }
    draw_rectangle(sx - 0.08 * ts, sy - 0.75 * ts, 0.16 * ts, 0.28 * ts, stem);
}

/// Lantern Night: paper lanterns drifting on Stillwater while the scene plays, and Agnes's one light on the far bank.
/// Drawn over the light layer so they glow in the dark.
pub(crate) fn draw_lanterns(v: &MapView, world: &World, seed: u32, vt: f32) {
    if !world.story.on || !matches!(world.scene_now(), Some(30 | 96)) { return; }
    let (lx, ly, w, h) = (STILLWATER.0 as f32, STILLWATER.1 as f32, STILLWATER.2 as f32, STILLWATER.3 as f32);
    let lamp = |x: f32, y: f32, k: f32| {
        let (sx, sy) = v.at(x, y);
        let flick = 1.0 + 0.08 * (vt * 5.0 + k * 1.7).sin();
        draw_circle(sx, sy, 0.55 * v.ts * flick, Color::new(1.0, 0.7, 0.3, 0.16));
        draw_rectangle(sx - 0.14 * v.ts, sy - 0.2 * v.ts, 0.28 * v.ts, 0.32 * v.ts, Color::new(1.0, 0.78, 0.42, 0.95));
        draw_rectangle(sx - 0.14 * v.ts, sy + 0.12 * v.ts, 0.28 * v.ts, 0.06 * v.ts, Color::new(0.5, 0.3, 0.15, 1.0));
    };
    // inside the lake's ellipse, each bobbing and sliding gently east, toward the river
    for i in 0..11 {
        let k = i as f32;
        let a = k * 2.4;
        let r = 0.12 + 0.07 * (k % 5.0);
        let x = lx + w * 0.5 + a.cos() * r * w + (vt * 0.08 + k).sin() * 0.3;
        let y = ly + h * 0.5 + a.sin() * r * h + (vt * 0.6 + k).sin() * 0.06;
        lamp(x, y, k);
    }
    let y = TWO_PENNY_Y as f32 - 2.0;
    lamp(river_x(TWO_PENNY_Y - 2, seed) + 4.0, y, 20.0);
}

/// Across the water: Pepper beside Agnes, and Abe's boat tied up on whichever bank Wren is on.
pub(crate) fn draw_across(v: &MapView, world: &World, seed: u32) {
    if !world.story.on || !world.story.flag(sim::story::FLAG_BOAT) { return; }
    let (ts, s) = (v.ts, v.scale);
    // Year 1 they row over; from Year 2 they walk the bridge, and the boat stays on the north shore
    let away = world.scene_now().is_some_and(|s| s < sim::story::YEAR2_FIRST && sim::story::over_the_river(s));
    let (_, fy) = world.far_bank();
    let by = if away { fy } else { sim::terrain::NORTH_SHORE.1 as f32 };
    let bx = if away { river_x(by as usize, seed) + 1.6 } else { sim::terrain::NORTH_SHORE.0 as f32 + 2.2 };
    if v.visible(bx, by, 3.0) {
        let (sx, sy) = v.at(bx, by);
        let (hull, rim) = (Color::new(0.45, 0.29, 0.17, 1.0), Color::new(0.66, 0.47, 0.28, 1.0));
        draw_ellipse(sx, sy, 0.95 * ts, 0.36 * ts, 0.0, hull);
        draw_ellipse(sx, sy - 0.06 * ts, 0.8 * ts, 0.24 * ts, 0.0, rim);
        draw_ellipse(sx, sy - 0.05 * ts, 0.66 * ts, 0.16 * ts, 0.0, hull);
        draw_rectangle(sx - 0.5 * ts, sy - 0.5 * ts, s, 0.6 * ts, rim); // an oar
    }
    let Some((ax, ay)) = world.agnes_xy() else { return };
    if !v.visible(ax, ay, 3.0) { return; }
    let (sx, sy) = v.at(ax + 1.1, ay + 0.2);
    let (black, white) = (Color::new(0.12, 0.1, 0.11, 1.0), Color::new(0.95, 0.94, 0.9, 1.0));
    draw_ellipse(sx, sy + 0.34 * ts, 0.34 * ts, 0.08 * ts, 0.0, Color::new(0.0, 0.0, 0.0, 0.22));
    draw_rectangle(sx - 0.3 * ts, sy, 0.55 * ts, 0.24 * ts, black);
    for dx in [-0.26, -0.12, 0.08, 0.17] { draw_rectangle(sx + dx * ts, sy + 0.22 * ts, 0.07 * ts, 0.13 * ts, black); }
    draw_rectangle(sx + 0.16 * ts, sy - 0.2 * ts, 0.24 * ts, 0.24 * ts, black);
    draw_rectangle(sx + 0.24 * ts, sy - 0.06 * ts, 0.18 * ts, 0.1 * ts, white);
    draw_rectangle(sx + 0.14 * ts, sy + 0.02 * ts, 0.11 * ts, 0.2 * ts, white);
    draw_rectangle(sx - 0.36 * ts, sy - 0.14 * ts, 0.08 * ts, 0.2 * ts, white);
}

/// Year 2 across the river: Agnes's farmstead (half its shed roof gone), her sheep, Pepper's basket of pups, and
/// Marisol's measuring mast above the meadow; and on the near side the flowers the wind sowed.
pub(crate) fn draw_year_two(v: &MapView, world: &World, vt: f32) {
    if !world.story.on || !world.story.played(sim::story::WIND_SONG) { return; }
    let (ts, s) = (v.ts, v.scale);
    let rgb = |r: f32, g: f32, b: f32| Color::new(r, g, b, 1.0);
    let wild = world.season() == sim::Season::Spring && (world.story.played(80) || world.scene_now() == Some(80));
    if wild {
        let (hx, hy) = world.place_xy(Place::House);
        for i in 0..40u32 {
            let (x, y) = (hx as f32 - 7.0 + (i % 14) as f32 * 1.05 + (i % 3) as f32 * 0.2, hy as f32 + 5.0 + (i / 14) as f32 * 0.6 + (i % 5) as f32 * 0.1);
            if !v.visible(x, y, 1.0) { continue; }
            let (sx, sy) = v.at(x, y);
            let c = [rgb(0.95, 0.9, 0.5), rgb(0.85, 0.55, 0.8), rgb(0.97, 0.97, 0.95), rgb(0.55, 0.65, 0.95)][(i % 4) as usize];
            draw_rectangle(sx, sy, s, 3.0 * s, rgb(0.25, 0.5, 0.25));
            draw_rectangle(sx - s, sy - s, 3.0 * s, s * 2.0, c);
        }
    }
    if !(world.story.played(81) || world.scene_now() == Some(81)) { return; }
    let (fx, fy) = world.far_bank();
    let (cx, cy) = (fx + 3.0, fy - 2.0);
    if !v.visible(cx, cy, 8.0) { return; }
    // the cottage and the shed with half a roof
    let (sx, sy) = v.at(cx, cy);
    draw_rectangle(sx, sy, 2.4 * ts, 1.4 * ts, rgb(0.62, 0.6, 0.58));
    draw_triangle(vec2(sx - 0.2 * ts, sy), vec2(sx + 2.6 * ts, sy), vec2(sx + 1.2 * ts, sy - 1.0 * ts), rgb(0.3, 0.34, 0.42));
    draw_rectangle(sx + 0.95 * ts, sy + 0.6 * ts, 0.5 * ts, 0.8 * ts, rgb(0.34, 0.22, 0.14));
    draw_rectangle(sx + 0.25 * ts, sy + 0.45 * ts, 0.4 * ts, 0.35 * ts, rgb(0.95, 0.82, 0.45));
    let bx = sx + 3.2 * ts;
    draw_rectangle(bx, sy + 0.4 * ts, 1.8 * ts, 1.0 * ts, rgb(0.45, 0.3, 0.19));
    draw_triangle(vec2(bx - 0.1 * ts, sy + 0.4 * ts), vec2(bx + 0.9 * ts, sy - 0.3 * ts), vec2(bx + 0.9 * ts, sy + 0.4 * ts), rgb(0.55, 0.42, 0.24));
    for k in 0..3 { draw_line(bx + (1.05 + k as f32 * 0.3) * ts, sy + 0.4 * ts, bx + (0.9 + k as f32 * 0.2) * ts, sy - 0.25 * ts, s, rgb(0.34, 0.22, 0.14)); }
    // a leaning fence
    for i in 0..9 {
        let x = sx + i as f32 * 0.6 * ts - 0.3 * ts;
        draw_line(x, sy + 3.3 * ts, x + if i % 3 == 0 { 0.14 * ts } else { 0.0 }, sy + 2.8 * ts, 2.0 * s, rgb(0.5, 0.36, 0.22));
    }
    draw_line(sx - 0.3 * ts, sy + 3.0 * ts, sx + 4.5 * ts, sy + 3.0 * ts, s, rgb(0.5, 0.36, 0.22));
    // sheep, grazing slowly to and fro
    for (i, (dx, dy)) in [(0.2, 2.2), (1.8, 2.4), (3.7, 2.0)].into_iter().enumerate() {
        let x = sx + (dx + 0.25 * (vt * 0.2 + i as f32 * 2.0).sin()) * ts;
        let y = sy + dy * ts;
        draw_ellipse(x, y + 0.26 * ts, 0.34 * ts, 0.08 * ts, 0.0, Color::new(0.0, 0.0, 0.0, 0.22));
        for k in [-0.18, 0.1] { draw_rectangle(x + k * ts, y + 0.1 * ts, 0.08 * ts, 0.16 * ts, rgb(0.15, 0.13, 0.13)); }
        draw_ellipse(x, y, 0.34 * ts, 0.23 * ts, 0.0, rgb(0.93, 0.91, 0.85));
        draw_rectangle(x + 0.22 * ts, y - 0.16 * ts, 0.2 * ts, 0.2 * ts, rgb(0.2, 0.17, 0.16));
    }
    // Pepper's four, in their basket by the door
    if world.story.played(83) || world.scene_now() == Some(83) {
        let (x, y) = (sx + 1.9 * ts, sy + 1.45 * ts);
        draw_rectangle(x - 0.1 * ts, y, 0.9 * ts, 0.3 * ts, rgb(0.66, 0.47, 0.28));
        for i in 0..4 {
            let px = x + i as f32 * 0.2 * ts;
            draw_rectangle(px, y - 0.14 * ts, 0.15 * ts, 0.16 * ts, rgb(0.12, 0.1, 0.11));
            draw_rectangle(px + 0.04 * ts, y - 0.04 * ts, 0.07 * ts, 0.07 * ts, rgb(0.95, 0.94, 0.9));
        }
    }
    // the old orchard below the farm: split trunks from the Glass Winter, green grafts on some
    if world.story.flag(sim::story::FLAG_ORCHARD) || world.scene_now() == Some(87) {
        let grafted = world.story.flag(sim::story::FLAG_ORCHARD);
        for i in 0..8 {
            let (x, y) = (sx - 2.6 * ts + (i % 4) as f32 * 1.6 * ts, sy + (4.6 + (i / 4) as f32 * 1.5) * ts);
            draw_ellipse(x + 0.1 * ts, y + 0.02 * ts, 0.3 * ts, 0.08 * ts, 0.0, Color::new(0.0, 0.0, 0.0, 0.22));
            draw_rectangle(x, y - 0.5 * ts, 0.2 * ts, 0.5 * ts, rgb(0.36, 0.26, 0.18));
            draw_line(x + 0.1 * ts, y - 0.45 * ts, x - 0.15 * ts, y - 0.8 * ts, 2.0 * s, rgb(0.36, 0.26, 0.18));
            if grafted && i % 3 != 2 {
                draw_line(x + 0.1 * ts, y - 0.45 * ts, x + 0.3 * ts, y - 0.85 * ts, s, rgb(0.45, 0.33, 0.2));
                draw_circle(x + 0.3 * ts, y - 0.9 * ts, 0.14 * ts, rgb(0.45, 0.75, 0.35));
                draw_rectangle(x + 0.04 * ts, y - 0.5 * ts, 0.12 * ts, 2.0 * s, rgb(0.93, 0.88, 0.75));
            }
        }
    }
    // the measuring mast: cups turning, a ribbon showing the wind
    if world.story.played(85) || world.scene_now() == Some(85) {
        let (x, y) = (sx + 6.0 * ts, sy + 0.8 * ts);
        draw_line(x, y, x, y - 2.0 * ts, 2.0 * s, rgb(0.4, 0.3, 0.22));
        for k in 0..3 {
            let a = vt * 2.5 + k as f32 * std::f32::consts::TAU / 3.0;
            let (ex, ey) = (x + a.cos() * 0.45 * ts, y - 2.0 * ts + a.sin() * 0.14 * ts);
            draw_line(x, y - 2.0 * ts, ex, ey, s, rgb(0.8, 0.8, 0.82));
            draw_circle(ex, ey, 0.09 * ts, rgb(0.85, 0.3, 0.25));
        }
        draw_line(x, y - 1.5 * ts, x + 0.6 * ts, y - (1.4 + 0.1 * (vt * 4.0).sin()) * ts, 2.0 * s, rgb(0.93, 0.76, 0.3));
    }
}

/// The great oak past the old well, and Mira's notched stones leading to it (from the Echo Woods on).
pub(crate) fn draw_echo_woods(v: &MapView, world: &World) {
    if !world.story.on || !(world.story.played(93) || world.scene_now() == Some(93)) { return; }
    let (wx, wy) = world.place_xy(Place::OldWell);
    let (ts, s) = (v.ts, v.scale);
    let (ox, oy) = (wx as f32 - 4.0, wy as f32 + 3.5);
    if !v.visible(ox, oy, 6.0) { return; }
    for (dx, dy) in [(3.4, -2.2), (2.4, -1.2), (1.4, -0.3)] {
        let (x, y) = v.at(ox + dx, oy + dy);
        draw_ellipse(x, y, 0.28 * ts, 0.18 * ts, 0.0, Color::new(0.62, 0.62, 0.64, 1.0));
        draw_rectangle(x - 0.04 * ts, y - 0.16 * ts, 0.08 * ts, 0.14 * ts, Color::new(0.3, 0.3, 0.34, 1.0));
    }
    let (x, y) = v.at(ox, oy);
    let bark = Color::new(0.38, 0.25, 0.15, 1.0);
    draw_ellipse(x, y + 0.6 * ts, 1.5 * ts, 0.3 * ts, 0.0, Color::new(0.0, 0.0, 0.0, 0.22));
    draw_rectangle(x - 0.45 * ts, y - 0.9 * ts, 0.9 * ts, 1.5 * ts, bark);
    for dx in [-0.8, 0.5] { draw_line(x, y + 0.2 * ts, x + dx * ts, y + 0.65 * ts, 3.0 * s, bark); }
    if world.season() == sim::Season::Winter {
        for (dx, dy) in [(-1.7, -1.5), (-1.0, -2.3), (0.0, -2.8), (1.0, -2.4), (1.8, -1.4)] {
            draw_line(x, y - 0.7 * ts, x + dx * ts, y + dy * ts, 3.0 * s, bark);
            draw_line(x + 0.55 * dx * ts, y + (0.55 * dy - 0.3) * ts, x + 0.6 * dx * ts, y + (dy - 0.2) * ts, 1.5 * s, bark);
            if world.snow > 0.2 { draw_circle(x + dx * ts, y + dy * ts, 0.16 * ts, Color::new(0.93, 0.95, 0.95, 1.0)); }
        }
        return;
    }
    let (dark, mid, light) = (Color::new(0.17, 0.37, 0.18, 1.0), Color::new(0.27, 0.52, 0.22, 1.0), Color::new(0.44, 0.68, 0.3, 1.0));
    for (dx, dy, r) in [(-1.1, -1.3, 0.85), (1.1, -1.3, 0.85), (0.0, -2.1, 1.1), (0.0, -1.3, 1.0)] { draw_circle(x + dx * ts, y + dy * ts, r * ts, dark); }
    for (dx, dy, r) in [(-0.9, -1.45, 0.62), (0.9, -1.45, 0.62), (-0.1, -2.25, 0.85)] { draw_circle(x + dx * ts, y + dy * ts, r * ts, mid); }
    for (dx, dy, r) in [(-1.0, -1.65, 0.25), (-0.35, -2.55, 0.35), (0.75, -1.7, 0.22)] { draw_circle(x + dx * ts, y + dy * ts, r * ts, light); }
    if world.snow > 0.2 {
        for (dx, dy, r) in [(-1.1, -1.9, 0.45), (1.1, -1.9, 0.45), (0.0, -2.75, 0.65)] { draw_ellipse(x + dx * ts, y + dy * ts, r * ts, r * 0.55 * ts, 0.0, Color::new(0.93, 0.95, 0.95, 1.0)); }
    }
}

/// Pip's puppy, at Pip's heels.
pub(crate) fn draw_gust_pup(v: &MapView, world: &World, vt: f32) {
    if !world.story.on || !world.story.flag(sim::story::FLAG_GUSTPUP) { return; }
    let Some((x, y)) = world.speaker_xy(sim::story::Who::Pip) else { return };
    if !v.visible(x, y, 2.0) { return; }
    let ((sx, sy), ts) = (v.at(x + 0.8 + 0.12 * (vt * 1.7).sin(), y + 0.35), v.ts);
    let (black, white) = (Color::new(0.12, 0.1, 0.11, 1.0), Color::new(0.95, 0.94, 0.9, 1.0));
    draw_ellipse(sx, sy + 0.2 * ts, 0.2 * ts, 0.05 * ts, 0.0, Color::new(0.0, 0.0, 0.0, 0.22));
    draw_rectangle(sx - 0.18 * ts, sy, 0.3 * ts, 0.14 * ts, black);
    for dx in [-0.16, 0.05] { draw_rectangle(sx + dx * ts, sy + 0.12 * ts, 0.05 * ts, 0.08 * ts, black); }
    draw_rectangle(sx + 0.07 * ts, sy - 0.12 * ts, 0.16 * ts, 0.16 * ts, black);
    draw_rectangle(sx + 0.12 * ts, sy - 0.03 * ts, 0.11 * ts, 0.06 * ts, white);
    draw_rectangle(sx - 0.22 * ts, sy - 0.08 * ts, 0.05 * ts, 0.12 * ts, white);
}

/// The Community Quilt on its frame beside the Kettle: twelve squares, filled as the story fills them.
pub(crate) fn draw_quilt(v: &MapView, world: &World) {
    if !world.story.on || !world.story.played(34) { return; }
    let (px, py) = world.place_xy(Place::Kettle);
    let (x, y) = (px as f32 - 1.9, py as f32 + 1.1);
    if !v.visible(x, y, 3.0) { return; }
    let ((sx, sy), ts, s) = (v.at(x, y), v.ts, v.scale);
    let wood = Color::new(0.45, 0.29, 0.17, 1.0);
    draw_rectangle(sx - s, sy - s, 1.6 * ts + 2.0 * s, 1.2 * ts + 2.0 * s, wood);
    for dx in [0.1, 1.4] { draw_rectangle(sx + dx * ts, sy + 1.2 * ts, 0.1 * ts, 0.4 * ts, wood); }
    const CLOTH: [(f32, f32, f32); 11] = [(0.55, 0.72, 0.9), (0.85, 0.3, 0.25), (0.93, 0.76, 0.3), (0.35, 0.6, 0.75), (0.5, 0.5, 0.56), (0.93, 0.88, 0.75), (0.6, 0.42, 0.66), (0.35, 0.62, 0.4), (0.9, 0.9, 0.86), (0.3, 0.72, 0.72), (0.3, 0.42, 0.62)];
    for i in 0..12u32 {
        let (cx, cy) = (sx + (i % 4) as f32 * 0.4 * ts, sy + (i / 4) as f32 * 0.4 * ts);
        // the ninth is kept for the Thornes until the bridge: Agnes's sheep
        let filled = i < 11 && world.story.quilt & (1 << i) != 0 && (i != 8 || world.story.played(42));
        let c = if filled { let k = CLOTH[i as usize]; Color::new(k.0, k.1, k.2, 1.0) } else { Color::new(0.8, 0.76, 0.66, 1.0) };
        draw_rectangle(cx, cy, 0.4 * ts - s, 0.4 * ts - s, c);
        if filled { draw_rectangle(cx + 0.14 * ts, cy + 0.14 * ts, 0.1 * ts, 0.1 * ts, Color::new(1.0, 0.97, 0.88, 1.0)); }
    }
}

/// The Long Night: a great fire on the square, drawn over the light layer so it lights the dark.
pub(crate) fn draw_bonfire(v: &MapView, world: &World, vt: f32) {
    if !world.story.on || !matches!(world.scene_now(), Some(40 | 102)) { return; }
    let (px, py) = world.place_xy(Place::Kettle);
    let (x, y) = (px as f32 + 3.4, py as f32 + 1.4);
    if !v.visible(x, y, 4.0) { return; }
    let ((sx, sy), ts) = (v.at(x, y), v.ts);
    for (r, a) in [(2.6, 0.07), (1.6, 0.11), (0.9, 0.18)] { draw_circle(sx, sy - 0.3 * ts, r * ts, Color::new(1.0, 0.62, 0.22, a)); }
    let log = Color::new(0.34, 0.2, 0.11, 1.0);
    draw_line(sx - 0.7 * ts, sy + 0.2 * ts, sx + 0.7 * ts, sy - 0.1 * ts, 0.18 * ts, log);
    draw_line(sx - 0.7 * ts, sy - 0.1 * ts, sx + 0.7 * ts, sy + 0.2 * ts, 0.18 * ts, log);
    for i in 0..5 {
        let k = i as f32;
        let (dx, h) = ((k - 2.0) * 0.2 * ts, (1.1 - (k - 2.0).abs() * 0.28 + 0.12 * (vt * 7.0 + k * 2.1).sin()) * ts);
        draw_triangle(vec2(sx + dx - 0.18 * ts, sy), vec2(sx + dx + 0.18 * ts, sy), vec2(sx + dx, sy - h), Color::new(0.96, 0.5, 0.12, 0.95));
        draw_triangle(vec2(sx + dx - 0.09 * ts, sy), vec2(sx + dx + 0.09 * ts, sy), vec2(sx + dx, sy - h * 0.6), Color::new(1.0, 0.86, 0.35, 1.0));
    }
    for i in 0..9 {
        let k = i as f32;
        let age = (vt * 0.45 + k * 0.111).fract();
        draw_rectangle(sx + (k * 2.3).sin() * 0.6 * ts * age, sy - (0.8 + 2.4 * age) * ts, v.scale, v.scale, Color::new(1.0, 0.75, 0.3, 1.0 - age));
    }
}
