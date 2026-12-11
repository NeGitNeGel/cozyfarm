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

/// One frame of pointer input: a held mouse button or the fingers on the screen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Pointer {
    /// screen pixels: the mouse, or the middle of the fingers
    pub pos: Vec2,
    pub fingers: usize,
    /// distance between the first two fingers (pinch), in screen pixels
    pub spread: Option<f32>,
}

/// The pointer this frame: fingers on a touch screen first (their middle pans, their spread zooms), else the
/// held left mouse button. Touches also raise mouse events, which jump between fingers, so they win.
pub(crate) fn pointer_now() -> Option<Pointer> {
    let t: Vec<Vec2> = touches().into_iter().filter(|t| !matches!(t.phase, TouchPhase::Ended | TouchPhase::Cancelled)).map(|t| t.position).collect();
    if !t.is_empty() {
        let mid = t.iter().fold(Vec2::ZERO, |a, &p| a + p) / t.len() as f32;
        return Some(Pointer { pos: mid, fingers: t.len(), spread: (t.len() >= 2).then(|| t[0].distance(t[1])) });
    }
    is_mouse_button_down(MouseButton::Left).then(|| Pointer { pos: mouse_position().into(), fingers: 1, spread: None })
}

/// Arrow keys and WASD as a direction, (-1..1, -1..1).
pub(crate) fn pan_keys() -> (f32, f32) {
    let k = |a: KeyCode, b: KeyCode| if is_key_down(a) || is_key_down(b) { 1.0 } else { 0.0 };
    (k(KeyCode::Right, KeyCode::D) - k(KeyCode::Left, KeyCode::A), k(KeyCode::Down, KeyCode::S) - k(KeyCode::Up, KeyCode::W))
}

/// One frame of watcher input for `CamCtl::input`. `can_grab` says whether a new press at the pointer may start a
/// drag (not on the panel or its buttons); `keys` is the pan direction (free mode only), `fast` shift held;
/// `ts` is screen pixels per tile and `view` the visible map in tiles.
#[derive(Clone, Copy, Debug)]
pub(crate) struct CamInput { pub pointer: Option<Pointer>, pub can_grab: bool, pub keys: (f32, f32), pub fast: bool, pub dt: f32, pub ts: f32, pub view: (f32, f32) }

#[derive(Clone, Copy, Debug)]
struct Grab { last: Vec2, start: Vec2, fingers: usize, spread: Option<f32>, moved: bool }

/// A pointer has to travel this far (screen pixels) before a press counts as a drag, so taps stay taps.
const DRAG_START: f32 = 8.0;
/// Fingers have to spread or close by this ratio for one zoom step (the pixel scale only takes whole steps).
const PINCH_STEP: f32 = 1.25;

/// Who steers the camera. Follow: it glides after the farmer (or the tour). Free: the watcher pans it over the
/// whole map with the keys, a mouse drag or a finger, and it glides on a little after a fling. Render-only.
#[derive(Default)]
pub(crate) struct CamCtl {
    pub free: bool,
    /// free-mode glide, tiles per second
    vel: (f32, f32),
    grab: Option<Grab>,
    /// set when follow mode takes over from a far place: glide back instead of cutting
    returning: bool,
}

impl CamCtl {
    pub fn toggle(&mut self) { self.set_free(!self.free); }

    pub fn set_free(&mut self, free: bool) {
        if self.free && !free { self.returning = true; }
        self.free = free;
        self.vel = (0.0, 0.0);
    }

    /// One frame of watcher input. Returns the zoom steps asked for by a pinch. A drag turns free mode on.
    pub fn input(&mut self, cam: &mut (f32, f32), i: &CamInput) -> i32 {
        let CamInput { pointer: p, can_grab, keys, fast, dt, ts, view } = *i;
        let mut zoom = 0;
        let dt = dt.clamp(1e-4, 0.1);
        let mut dragged = None;
        match (p, self.grab) {
            (Some(p), Some(mut g)) if g.fingers == p.fingers => {
                if !g.moved && p.pos.distance(g.start) > DRAG_START {
                    g.moved = true;
                    if !self.free { self.set_free(true); }
                }
                if g.moved { dragged = Some(p.pos - g.last); }
                if let (Some(s), Some(s0)) = (p.spread, g.spread) {
                    if s > s0 * PINCH_STEP { zoom += 1; g.spread = Some(s); }
                    else if s * PINCH_STEP < s0 { zoom -= 1; g.spread = Some(s); }
                }
                g.last = p.pos;
                self.grab = Some(g);
            }
            // a finger added or lifted: take hold again where the pointer is now, so the view does not jump
            (Some(p), Some(g)) => self.grab = Some(Grab { last: p.pos, start: p.pos, fingers: p.fingers, spread: p.spread, moved: g.moved }),
            (Some(p), None) if can_grab => self.grab = Some(Grab { last: p.pos, start: p.pos, fingers: p.fingers, spread: p.spread, moved: false }),
            (Some(_), None) => {}
            (None, _) => self.grab = None,
        }
        if !self.free { return zoom; }
        if let Some(d) = dragged {
            // the map sticks to the pointer; remember how fast it went for a fling
            let (mx, my) = (-d.x / ts, -d.y / ts);
            cam.0 += mx;
            cam.1 += my;
            let k = 1.0 - (-dt * 20.0).exp();
            self.vel.0 += (mx / dt - self.vel.0) * k;
            self.vel.1 += (my / dt - self.vel.1) * k;
        } else if self.grab.is_some() {
            self.vel = (0.0, 0.0); // held still
        } else {
            // keys: about one screen height in 1.2 s (twice that with shift), easing in and out
            let speed = view.1 / 1.2 * if fast { 2.0 } else { 1.0 };
            let goal = (keys.0 * speed, keys.1 * speed);
            let rate = if keys != (0.0, 0.0) { 10.0 } else { 4.0 };
            let k = 1.0 - (-dt * rate).exp();
            self.vel.0 += (goal.0 - self.vel.0) * k;
            self.vel.1 += (goal.1 - self.vel.1) * k;
            if self.vel.0.hypot(self.vel.1) < 0.05 { self.vel = (0.0, 0.0); }
            cam.0 += self.vel.0 * dt;
            cam.1 += self.vel.1 * dt;
        }
        *cam = clamp_view(*cam, view);
        zoom
    }

    /// Follow mode: glide after `goal` (the farmer, or the tour). A long jump of the goal (a loaded farm, a faint)
    /// cuts straight there; coming back from free mode always glides.
    pub fn follow(&mut self, cam: &mut (f32, f32), goal: (f32, f32), rate: f32, dt: f32) {
        let far = (goal.0 - cam.0).hypot(goal.1 - cam.1);
        if self.returning && far < 0.5 { self.returning = false; }
        if far > 25.0 && !self.returning { *cam = goal; return; }
        let k = 1.0 - (-dt * if self.returning { rate.max(3.0) } else { rate }).exp();
        cam.0 += (goal.0 - cam.0) * k;
        cam.1 += (goal.1 - cam.1) * k;
    }
}

/// Keeps the middle of the view where the view still lies on the map (the whole map is reachable, nothing past
/// its edge), so a pan at the edge stops at once instead of drifting on out of sight.
pub(crate) fn clamp_view(c: (f32, f32), view: (f32, f32)) -> (f32, f32) {
    let axis = |v: f32, half: f32, size: f32| if size <= 2.0 * half { size / 2.0 } else { v.clamp(half, size - half) };
    (axis(c.0, view.0 / 2.0, MAP_W as f32), axis(c.1, view.1 / 2.0, MAP_H as f32))
}

/// The camera button beside the arrow tab: shows the mode and switches it on a tap (V on the keyboard).
pub(crate) fn cam_button(tab: Rect) -> Rect { Rect::new(tab.right() + 8.0, tab.y, 96.0, tab.h) }

pub(crate) fn cam_label(free: bool) -> &'static str { if free { "Serbest" } else { "Takip" } }

pub(crate) fn draw_cam_button(r: Rect, free: bool) {
    draw_rectangle(r.x, r.y, r.w, r.h, if free { Color::from_rgba(200, 160, 70, 230) } else { Color::from_rgba(40, 30, 35, 220) });
    draw_rectangle_lines(r.x, r.y, r.w, r.h, 1.0, Color::from_rgba(150, 120, 110, 255));
    let label = cam_label(free);
    let tw = crate::font::measure_text(label, None, 18, 1.0).width;
    crate::font::draw_text(label, r.x + (r.w - tw) / 2.0, r.y + r.h / 2.0 + 6.0, 18.0, if free { BLACK } else { WHITE });
}
