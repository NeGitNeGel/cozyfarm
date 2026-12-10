//! The camera tour and the arrow tab of the top panel.

use crate::*;

/// Places the camera visits on its tour (tiles): the farm, the pond, the north forest, the rocky hill, the bridge, the village.
pub(crate) fn tour_points(seed: u32) -> [(f32, f32); 6] {
    let (hx, hy) = (HOUSE.0 as f32, HOUSE.1 as f32);
    let bx = sim::terrain::river_x(sim::terrain::road_y((hx + 36.0) as usize, seed), seed);
    let vx = HOUSE.0 + 62;
    [(hx, hy), (hx - 12.0, hy + 6.0), (hx - 6.0, hy - 22.0), (hx + 30.0, hy - 22.0), (bx, sim::terrain::road_y(bx as usize, seed) as f32), (vx as f32, sim::terrain::road_y(vx, seed) as f32)]
}

/// Where the touring camera looks at time t: it glides from place to place, lingering a little at each.
pub(crate) fn tour_at(points: &[(f32, f32)], t: f64) -> (f32, f32) {
    let leg = 14.0;
    let k = (t / leg) as usize;
    let f = ((t / leg).fract() as f32 * 1.3).min(1.0);
    let f = f * f * (3.0 - 2.0 * f);
    let (a, b) = (points[k % points.len()], points[(k + 1) % points.len()]);
    (a.0 + (b.0 - a.0) * f, a.1 + (b.1 - a.1) * f)
}

/// The arrow tab that opens and hides the top panel: centred just under the panel's visible edge, big enough
/// for a thumb.
pub(crate) fn hud_tab(hud_h: f32) -> Rect {
    let (w, h) = (56.0, 26.0);
    Rect::new((screen_width() - w) / 2.0, hud_h, w, h)
}

/// Draws the tab: a down arrow when the panel is hidden (tap to open), an up arrow when it is shown (tap to hide).
pub(crate) fn draw_hud_tab(r: Rect, open: bool) {
    draw_rectangle(r.x, r.y, r.w, r.h, Color::from_rgba(40, 30, 35, 220));
    draw_rectangle_lines(r.x, r.y, r.w, r.h, 1.0, Color::from_rgba(150, 120, 110, 255));
    let (cx, cy) = (r.x + r.w / 2.0, r.y + r.h / 2.0);
    let c = Color::from_rgba(240, 220, 170, 255);
    if open { draw_triangle(vec2(cx - 9.0, cy + 4.0), vec2(cx + 9.0, cy + 4.0), vec2(cx, cy - 5.0), c); }
    else { draw_triangle(vec2(cx - 9.0, cy - 4.0), vec2(cx + 9.0, cy - 4.0), vec2(cx, cy + 5.0), c); }
}
