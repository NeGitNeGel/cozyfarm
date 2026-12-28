//! Light and shadow: the sky's colours through the day, cast shadows, lamps and lit windows, and the shader pass that
//! puts them on the world.

use crate::*;
use macroquad::miniquad::{BlendFactor, BlendState, BlendValue, Equation, UniformDesc, UniformType};
use macroquad::models::{draw_mesh, Mesh, Vertex};

/// Darkness overlay alpha for the current time of day.
/// Daylight hours (heat veils are drawn only then).
pub(crate) fn p_day_ok(phase: f64) -> bool { (0.25..0.8).contains(&phase) }

/// The light over the whole view at one moment: what the sun (or the moon) lays on whatever it reaches, what is left
/// in the shade, and where a shadow falls.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Sky {
    pub(crate) sun: [f32; 3],
    pub(crate) shade: [f32; 3],
    /// Shadow of a thing one pixel tall, in pixels right and down (always a little up the screen: the sun stands
    /// on the viewer's side).
    pub(crate) cast: (f32, f32),
    /// 0 by day .. 1 at night.
    pub(crate) night: f32,
}

/// Sun and shade colour through the day (phase 0 midnight .. 0.5 noon): moonlit blue at night, amber at dawn and
/// dusk, clear at midday. Where the two colours meet (dawn 0.205, dusk 0.825) nothing casts a shadow, so sun and
/// moon change places there unseen.
pub(crate) fn sky(phase: f64) -> Sky {
    const NIGHT: [[f32; 3]; 2] = [[0.42, 0.53, 0.86], [0.27, 0.35, 0.64]];
    const DAY: [[f32; 3]; 2] = [[1.05, 1.03, 0.97], [0.62, 0.68, 0.84]];
    const K: [(f32, [[f32; 3]; 2]); 11] = [
        (0.0, NIGHT), (0.16, NIGHT), (DAWN, [[0.44, 0.44, 0.68]; 2]),
        (0.25, [[1.10, 0.82, 0.68], [0.54, 0.50, 0.74]]), (0.32, [[1.10, 0.99, 0.82], [0.60, 0.62, 0.81]]),
        (0.42, DAY), (0.62, DAY), (0.73, [[1.14, 0.94, 0.78], [0.62, 0.58, 0.80]]),
        (0.785, [[1.08, 0.80, 0.74], [0.50, 0.46, 0.74]]), (DUSK, [[0.44, 0.40, 0.66]; 2]), (0.88, NIGHT),
    ];
    let p = phase.rem_euclid(1.0) as f32;
    let i = K.iter().rposition(|k| k.0 <= p).unwrap_or(0);
    let (a, b) = (K[i], K.get(i + 1).copied().unwrap_or((1.0, NIGHT)));
    let t = ((p - a.0) / (b.0 - a.0)).clamp(0.0, 1.0);
    let t = t * t * (3.0 - 2.0 * t);
    let mix = |c: usize| std::array::from_fn(|j| a.1[c][j] + (b.1[c][j] - a.1[c][j]) * t);
    // -1 rising .. 1 setting, for the sun by day and the moon by night
    let day = (DAWN..DUSK).contains(&p);
    let way = if day { (p - DAWN) / (DUSK - DAWN) } else { (p - DUSK).rem_euclid(1.0) / (1.0 - DUSK + DAWN) } * 2.0 - 1.0;
    // long towards the west at sunrise, short at noon, long towards the east at sunset
    let cast = if day { (0.25 + way * (0.8 + 1.4 * way * way), -0.42 + 0.14 * way.abs()) } else { (0.2 + way * 0.7, -0.4) };
    let night = if day { 0.0 } else { ((1.0 - way.abs()) / 0.18).clamp(0.0, 1.0) };
    Sky { sun: mix(0), shade: mix(1), cast, night }
}
const DAWN: f32 = 0.205;
const DUSK: f32 = 0.825;

impl Sky {
    /// Clouds take the sun away: `grey` 0 clear .. 1 a storm. Shadows fade into an even, cooler light.
    pub(crate) fn clouded(mut self, grey: f32) -> Sky {
        let flat: [f32; 3] = std::array::from_fn(|j| (self.sun[j] * 0.5 + self.shade[j] * 0.5) * [0.93, 0.98, 1.05][j] * (1.06 - 0.24 * grey));
        // rain and snow already hide the sun: no hard shadow is left, long before the sky is at its darkest
        let even = (grey * 1.35).min(1.0);
        for j in 0..3 {
            self.sun[j] += (flat[j] - self.sun[j]) * even;
            self.shade[j] += (flat[j] - self.shade[j]) * even;
        }
        self
    }
    /// Snow takes on every tint of the light, so over white ground (`snow` 0..1) the colours are held back.
    pub(crate) fn on_snow(mut self, snow: f32) -> Sky {
        for c in [&mut self.sun, &mut self.shade] {
            let mean = (c[0] + c[1] + c[2]) / 3.0;
            for v in c { *v += (mean - *v) * 0.45 * snow; }
        }
        self
    }
    /// How strongly the low sun rims what stands: 0 at noon and at night, most in the hour after dawn and before dusk.
    pub(crate) fn rim(&self) -> f32 {
        if self.night > 0.0 { return 0.0; }
        let low = ((self.cast.0.abs() - 0.75) / 0.7).clamp(0.0, 1.0);
        // no sun, no rim: the light on top and in the shade are the same when it is down
        low * ((self.sun[0] - self.shade[0]) / 0.4).clamp(0.0, 1.0)
    }
    /// The colour to draw something with that is painted over the lit picture (signs' letters).
    pub(crate) fn over(&self, c: Color) -> Color {
        let m = |j: usize| ((self.sun[j] + self.shade[j]) * 0.5).min(1.0);
        Color::new(c.r * m(0), c.g * m(1), c.b * m(2), c.a)
    }
}

/// How much the weather greys the light, 0..1.
pub(crate) fn greyness(world: &World) -> f32 {
    if world.storm_now() { 1.0 } else if world.raining_now() { 0.8 } else if world.weather == Weather::Snow { 0.75 } else { 0.0 }
}

/// How thick the morning mist lies, 0..1: it gathers before dawn and thins as the sun climbs, gone by nine. Cool, damp and
/// autumn mornings have more of it; wind and storms blow it away.
pub(crate) fn mist(world: &World) -> f32 {
    let p = world.phase() as f32;
    let hour = ((p - 0.17) / 0.06).clamp(0.0, 1.0) * ((0.37 - p) / 0.12).clamp(0.0, 1.0);
    let damp = if world.weather != Weather::Sunny || matches!(world.season(), Season::Autumn | Season::Winter) { 1.0 } else { 0.65 };
    if world.storm_now() { 0.0 } else { hour * damp * (1.0 - (world.wind - 0.5).max(0.0) * 1.6).clamp(0.0, 1.0) }
}

/// Eases the light down to the cheap setting when the frames come too slowly. Once down it stays down, so the
/// picture never flips back and forth. (A phone in low-power mode is held at 30 frames a second: that is no reason.)
pub(crate) struct LightGuard { pub(crate) cheap: bool, fixed: bool, time: f32, frames: u32, slow: u32, pub(crate) fps: f32 }

impl LightGuard {
    /// `choice` from the start options: 1 cheap, 2 full, anything else decides by itself.
    pub(crate) fn new(choice: Option<u32>) -> Self {
        LightGuard { cheap: choice == Some(1), fixed: matches!(choice, Some(1 | 2)), time: 0.0, frames: 0, slow: 0, fps: 0.0 }
    }
    /// Counts a frame of `dt` real seconds. Judged a second at a time; three slow seconds in a row bring the light down.
    pub(crate) fn frame(&mut self, dt: f32) {
        // a tab in the background or a page still loading says nothing about the light
        if dt <= 0.0 || dt > 0.5 { (self.time, self.frames, self.slow) = (0.0, 0, 0); return; }
        self.time += dt;
        self.frames += 1;
        if self.time < 1.0 { return; }
        self.fps = self.frames as f32 / self.time;
        (self.time, self.frames) = (0.0, 0);
        self.slow = if self.fps < 27.0 { self.slow + 1 } else { 0 };
        if self.slow >= 3 && !self.fixed { self.cheap = true; }
    }
}

/// A light on the map: centre and radius in tiles, strength 0..1.
#[derive(Clone, Copy)]
pub(crate) struct Light { pub(crate) x: f32, pub(crate) y: f32, pub(crate) r: f32, pub(crate) k: f32 }

/// Something the light pass has to know about besides its picture, in the order it was drawn (screen pixels).
pub(crate) enum Mark {
    /// A picture that stands up: atlas index, top-left corner, flipped.
    Stand(usize, f32, f32, bool),
    /// A four-cornered piece of something that stands on the line `1` (a windmill's sail): it only casts a shadow.
    Cast([Vec2; 4], f32),
    /// Lit from within by `1` (0..1): a window, a lamp's flame.
    Glow(Rect, f32),
}

/// Where the point (x, y) of something standing on the line `base` throws its shadow on the ground.
fn shadow_of(p: Vec2, base: f32, cast: (f32, f32)) -> Vec2 {
    let h = base - p.y;
    vec2(p.x + cast.0 * h, base + cast.1 * h)
}

/// How lit the feet at `f` are under a caster `r` (its picture on screen), 0 deep in its shadow .. 1 clear of it.
fn lit_beside(f: Vec2, r: Rect, cast: (f32, f32), soft: f32) -> f32 {
    let h = (f.y - r.bottom()) / cast.1;
    let u = f.x - cast.0 * h;
    // how far inside the shadow's edges; the crown is narrower than the picture
    let d = (h - soft).min(r.h * 0.9 - h).min(u - r.x - r.w * 0.12).min(r.right() - r.w * 0.12 - u);
    1.0 - (d / soft).clamp(0.0, 1.0)
}

pub(crate) const VERTEX: &str = "#version 100
precision highp float;
attribute vec3 position; attribute vec2 texcoord; attribute vec4 color0;
varying vec2 uv; varying vec4 col;
uniform mat4 Model; uniform mat4 Projection;
void main() { gl_Position = Projection * Model * vec4(position, 1.0); uv = texcoord; col = color0 / 255.0; }";

/// Writes the plan of the light: red and green the way a surface faces, blue how lit it is, alpha what it is
/// (0 ground, 0.5 standing, 1 glowing). The vertex colour picks the kind.
const PLAN: &str = "#version 100
precision mediump float;
varying vec2 uv; varying vec4 col;
uniform sampler2D Texture;
void main() {
  vec4 a = texture2D(Texture, uv);
  if (a.a < 0.5) discard;
  if (col.r < 0.75) gl_FragColor = vec4(col.b > 0.5 ? 1.0 - a.r : a.r, a.g, col.g, 0.5);
  else gl_FragColor = vec4(0.5, 0.5, col.g, 1.0);
}";

/// How the baked ground slopes, laid under everything in the plan.
const SLOPE: &str = "#version 100
precision mediump float;
varying vec2 uv; varying vec4 col;
uniform sampler2D Texture;
void main() { gl_FragColor = vec4(texture2D(Texture, uv).rg, 1.0, 0.0); }";

/// A shadow in the plan: it takes the sun away and leaves the slope of the ground as it is (multiplied over it).
const SHADOW: &str = "#version 100
precision mediump float;
varying vec2 uv; varying vec4 col;
uniform sampler2D Texture;
void main() { if (texture2D(Texture, uv).a < 0.5) discard; gl_FragColor = vec4(1.0, 1.0, 0.0, 1.0); }";

/// A soft halo round something that glows, in steps like the rest of the picture. The corners' texture coordinates
/// count sprite pixels from the glowing middle; the vertex colour holds half its size, the reach and the strength.
const HALO: &str = "#version 100
precision highp float;
varying vec2 uv; varying vec4 col;
uniform sampler2D Texture;
void main() {
  vec2 d = max(abs(floor(uv) + 0.5) - col.rg * 64.0, 0.0);
  float a = 1.0 - length(d) / (col.b * 64.0);
  if (a <= 0.0) discard;
  a = floor(a * a * 7.0 + 0.5) / 7.0;
  gl_FragColor = vec4(vec3(1.0, 0.66, 0.30) * a * col.a, 1.0);
}";

/// The light itself. The cheap one (`#define CHEAP`) leaves out relief, soft shadow edges, drifting clouds, mist, contact
/// shade, the sun's rim and the soft shoulder of bright spots.
const LIGHT: &str = "
varying vec2 uv; varying vec4 col;
uniform sampler2D Texture; uniform sampler2D Plan; uniform sampler2D Lay; uniform sampler2D Mirror;
uniform vec4 Map;    // the part of the map `Lay` covers, in map pixels
uniform vec4 View;   // size of the picture, its corner on the map (world pixels)
uniform vec4 Sun;    // colour on whatever the sun reaches, night
uniform vec4 Shade;  // colour in the shade, how thick the drifting clouds are
uniform vec4 Way;    // towards the sun, animation clock, grey weather
uniform vec4 Air;    // morning mist 0..1, how far it has drifted, the low sun's rim 0..1
uniform vec4 Lamps[LAMPS]; // place in the picture, reach, strength
// how lit the ground is a step away; a neighbour that stands up says nothing about it
float ground(vec2 d, float here) { vec4 m = texture2D(Plan, uv + d / View.xy); return m.a < 0.25 ? m.b : here; }
// the water at p: what stands on the shore or swims in it hangs upside down in it, and it glitters; alpha is how much of a
// lit window shows there
vec4 water(vec3 c, vec2 p, float frozen) {
  float up = floor(texture2D(Lay, (View.zw + p - Map.xy) / Map.zw).b * 255.0 + 0.5);
  if (up > 127.5) up -= 128.0;
  vec2 w = View.zw + p;
  float T = Way.z, still = 1.0 - frozen;
  float sway = floor((sin(w.y * 0.40 + T * 1.7) * 1.3 + sin(w.y * 0.23 - T * 1.1) * 1.2) * min(1.0, up * 0.08) + 0.5) * still;
  vec4 r = texture2D(Mirror, (p + vec2(sway, 0.0)) / View.xy);
  float there = step(0.3, r.a);
  // broken by the ripples: every few rows shows less of it
  float much = mix(0.42 + 0.20 * step(0.0, sin(w.y * 0.9 + T * 1.3 + sin(w.x * 0.2))), 0.18, frozen) * max(1.0 - 0.009 * up, 0.3);
  c = mix(c, r.rgb * vec3(0.78, 0.90, 1.0), there * much);
#ifndef CHEAP
  // sun and moon glitter on open water
  vec2 g = floor(w / vec2(3.0, 1.0)); float tw = hash(g + floor(T * 2.2 + hash(g) * 9.0));
  if (tw > 0.990 && noise(w * vec2(0.03, 0.02) + 2.0) > 0.52 && up > 8.0) c += (0.26 + 0.45 * Sun.a) * still * (1.0 - there) * (1.0 - Way.w);
#endif
  // under the moon it is dark, not bright blue
  c = mix(c, dot(c, vec3(0.30, 0.55, 0.15)) * vec3(0.78, 1.0, 1.10), 0.45 * Sun.a);
  return vec4(c, there * step(r.a, 0.9) * much);
}
void main() {
  vec4 here = texture2D(Texture, uv);
  vec3 c = here.rgb;
  vec4 m = texture2D(Plan, uv);
  vec2 p = floor(uv * View.xy) + 0.5;
  float lit = m.b, face = 1.0;
  vec2 n = m.rg * 2.0 - 1.0;
  if (abs(n.x) + abs(n.y) < 0.02) n = vec2(0.0);
  float window = 0.0;
  if (here.a < 0.45) { vec4 wet = water(c, p, step(0.12, here.a)); c = wet.rgb; window = wet.a; lit = mix(lit, 1.0, 0.55); if (m.a < 0.25) n = vec2(0.0); }
#ifndef CHEAP
  if (m.a < 0.25) lit = lit * 0.4 + 0.15 * (ground(vec2(1, 0), lit) + ground(vec2(-1, 0), lit) + ground(vec2(0, 1), lit) + ground(vec2(0, -1), lit));
  // the ground's own small slopes, in steps; what stands turns smoothly
  float turn = dot(n, Way.xy) * (1.0 - Way.w);
  face = m.a < 0.25 ? 1.0 + floor(turn * 5.0 + 0.5) / 5.0 * 0.34 : 1.0 + 0.30 * turn;
  if (Shade.a > 0.0) {
    vec2 w = (View.zw + p) * vec2(0.0036, 0.0062);
    float k = noise(w + vec2(-Way.z * 0.02, Way.z * 0.004)) * 0.7 + noise(w * 2.7 - vec2(Way.z * 0.045, 0.0)) * 0.3;
    lit *= 1.0 - Shade.a * smoothstep(0.52, 0.76, k);
  }
#endif
  vec3 c0 = c; // before the contact shade
#ifndef CHEAP
  if (m.a < 0.25) {
    // contact shade: the ground darkens in the three pixels below whatever stands on it
    float near = texture2D(Plan, uv - vec2(0.0, 1.0) / View.xy).a, mid = texture2D(Plan, uv - vec2(0.0, 2.0) / View.xy).a, far = texture2D(Plan, uv - vec2(0.0, 3.0) / View.xy).a;
    c *= near > 0.25 ? 0.72 : mid > 0.25 ? 0.83 : far > 0.25 ? 0.92 : 1.0;
  }
#endif
  vec3 light = mix(Shade.rgb, Sun.rgb * face, lit);
  vec3 o = c * light;
  // the eye loses colour in the dark, and low sun takes a little of it too (more turns grass olive and water grey)
  float grey = dot(c, vec3(0.30, 0.55, 0.15));
  o = mix(o, grey * light * 1.08, 0.30 * Sun.a + clamp((Sun.r - Sun.b) * 0.5, 0.0, 0.05));
#ifndef CHEAP
  // the low sun draws a thin bright line along the side that faces it
  if (Air.z > 0.0 && m.a > 0.25 && m.a < 0.75 && texture2D(Plan, uv + vec2(sign(Way.x), 0.0) / View.xy).a < 0.25)
    o += (c * 0.7 + vec3(0.20, 0.14, 0.07)) * Sun.rgb * Air.z * m.b;
  // morning mist in flat steps, two pixels high, thinner over what stands up out of it
  if (Air.x > 0.0) {
    vec2 w = vec2(View.z + p.x, floor((View.w + p.y) * 0.5) * 2.0);
    float k = noise(vec2(w.x * 0.011 - Air.y, w.y * 0.034)) * 0.65 + noise(vec2(w.x * 0.027 + Air.y * 0.6, w.y * 0.09 + 7.0)) * 0.35;
    k = clamp((k - 0.78 + 0.50 * Air.x) * 2.6, 0.0, 1.0);
    k = floor(k * 4.0 + 0.5) / 4.0 * (m.a > 0.25 ? 0.45 : 1.0);
    o = mix(o, vec3(0.84, 0.88, 0.94) * (Sun.rgb * 0.35 + Shade.rgb * 0.45) + 0.16, k * (0.18 + 0.30 * Air.x));
  }
#endif
  // lamps: brightest close by, falling off softly, on the side that faces them
  float sum = 0.0;
  for (int i = 0; i < LAMPS; i++) {
    vec4 l = Lamps[i];
    if (l.z < 1.0) break; // the strongest come first, the rest are empty
    vec2 d = l.xy - p;
    float e = length(d * vec2(1.0, 1.25)) / l.z;
    if (e >= 1.0) continue;
    float a = (1.0 - e * e); a *= a * l.w;
#ifndef CHEAP
    a *= 1.0 + 0.45 * dot(n, d / max(length(d), 4.0));
#endif
    sum += a;
  }
  // many lamps together never burn the picture out
  sum = 1.0 - exp(-1.3 * sum);
  o += mix(c, vec3(grey), 0.38) * vec3(1.42, 0.78, 0.36) * sum * max(1.15 - dot(light, vec3(0.33)), 0.15) + vec3(0.07, 0.03, 0.008) * sum;
  o += vec3(1.0, 0.58, 0.22) * window * Sun.a;
  if (m.a > 0.75) o = mix(o, c0, m.b);
#ifndef CHEAP
  // a soft shoulder instead of a hard stop at white, on all three colours alike so the hue stays
  float top = max(o.r, max(o.g, o.b));
  if (top > 0.85) { float t = 1.0 - min((top - 0.85) / 0.30, 1.0); o *= (1.0 - 0.15 * t * t) / top; }
#endif
  gl_FragColor = vec4(o, 1.0);
}";

const LAMPS: usize = 16;
const LAMPS_CHEAP: usize = 6;

/// The render targets and shaders of the light. The world is drawn into `picture` at one pixel per sprite pixel, a
/// second small picture (`plan`) says what stands, what lies in shadow and what glows, and one pass over both of
/// them makes `lit`, which is then laid on the screen as large pixels.
pub(crate) struct Lighting { picture: RenderTarget, plan: RenderTarget, mirror: RenderTarget, lit: RenderTarget, size: (u32, u32), plan_mat: Material, slope_mat: Material, shadow_mat: Material, halo_mat: Material, light_mat: [Material; 2] }

/// What the light pass needs to know about this frame.
pub(crate) struct Scene<'a> {
    /// `mist` 0..1, `drift` how far the wind has carried it.
    pub(crate) mist: f32, pub(crate) drift: f32,
    pub(crate) sky: Sky, pub(crate) grey: f32, pub(crate) clouds: f32, pub(crate) clock: f32,
    pub(crate) lights: &'a [Light], pub(crate) marks: &'a [Mark], pub(crate) cam: (f32, f32), pub(crate) scale: f32, pub(crate) cheap: bool,
    /// Which season's atlas things are drawn from.
    pub(crate) coat: usize,
}

fn target(w: u32, h: u32) -> RenderTarget {
    let t = render_target(w, h);
    t.texture.set_filter(FilterMode::Nearest);
    t
}

/// Gathers quads of one texture into meshes as large as a draw batch takes.
struct Quads { mesh: Mesh }

impl Quads {
    const MOST: usize = 256;
    fn new(texture: &Texture2D) -> Self {
        const { assert!(Self::MOST * 4 < crate::BATCH.0 && Self::MOST * 6 < crate::BATCH.1) };
        Quads { mesh: Mesh { vertices: Vec::with_capacity(Self::MOST * 4), indices: Vec::with_capacity(Self::MOST * 6), texture: Some(texture.clone()) } }
    }
    fn add(&mut self, p: [Vec2; 4], uv: Rect) {
        let uvs = [(uv.x, uv.y), (uv.right(), uv.y), (uv.right(), uv.bottom()), (uv.x, uv.bottom())];
        let n = self.mesh.vertices.len() as u16;
        self.mesh.vertices.extend((0..4).map(|k| Vertex::new(p[k].x, p[k].y, 0.0, uvs[k].0, uvs[k].1, BLACK)));
        self.mesh.indices.extend([0, 1, 2, 0, 2, 3].map(|i| n + i));
        if self.mesh.vertices.len() == Self::MOST * 4 { self.flush(); }
    }
    fn flush(&mut self) {
        if !self.mesh.vertices.is_empty() { draw_mesh(&self.mesh); }
        self.mesh.vertices.clear();
        self.mesh.indices.clear();
    }
}

impl Lighting {
    pub(crate) fn new() -> Self {
        let uniforms = || vec![UniformDesc::new("View", UniformType::Float4), UniformDesc::new("Sun", UniformType::Float4),
            UniformDesc::new("Shade", UniformType::Float4), UniformDesc::new("Way", UniformType::Float4),
            UniformDesc::new("Air", UniformType::Float4), UniformDesc::new("Map", UniformType::Float4)];
        let load = |fragment: &str, params: MaterialParams| load_material(ShaderSource::Glsl { vertex: VERTEX, fragment }, params).expect("light shader");
        let light = |head: &str, lamps: usize| {
            let mut u = uniforms();
            u.push(UniformDesc::new("Lamps", UniformType::Float4).array(lamps));
            load(&format!("#version 100\n{head}#define LAMPS {lamps}\nprecision highp float;\n{}{LIGHT}", crate::render::NOISE), MaterialParams { uniforms: u, textures: vec!["Plan".into(), "Lay".into(), "Mirror".into()], ..Default::default() })
        };
        Lighting {
            picture: target(1, 1), plan: target(1, 1), mirror: target(1, 1), lit: target(1, 1), size: (1, 1),
            plan_mat: load(PLAN, MaterialParams::default()),
            slope_mat: load(SLOPE, MaterialParams::default()),
            shadow_mat: load(SHADOW, MaterialParams { pipeline_params: PipelineParams { color_blend: Some(BlendState::new(Equation::Add,
                BlendFactor::Zero, BlendFactor::Value(BlendValue::SourceColor))), ..Default::default() }, ..Default::default() }),
            // each halo brightens what is left up to white, so overlapping ones never burn out
            halo_mat: load(HALO, MaterialParams { pipeline_params: PipelineParams { color_blend: Some(BlendState::new(Equation::Add,
                BlendFactor::OneMinusValue(BlendValue::DestinationColor), BlendFactor::One)), ..Default::default() }, ..Default::default() }),
            light_mat: [light("", LAMPS), light("#define CHEAP\n", LAMPS_CHEAP)],
        }
    }

    /// A camera that draws screen coordinates into `t`: one target pixel for each `scale` screen pixels, on the
    /// sprites' own pixel grid (`cam` is the view's top-left in screen pixels).
    fn camera(&self, t: &RenderTarget, cam: (f32, f32), scale: f32) -> Camera2D {
        let (w, h) = (self.size.0 as f32 * scale, self.size.1 as f32 * scale);
        let off = (-cam.0.rem_euclid(scale), -cam.1.rem_euclid(scale));
        Camera2D { target: vec2(off.0 + w / 2.0, off.1 + h / 2.0), zoom: vec2(2.0 / w, 2.0 / h), render_target: Some(t.clone()), ..Default::default() }
    }

    /// From here on the world is drawn into the small picture, in screen coordinates as before.
    pub(crate) fn begin(&mut self, cam: (f32, f32), scale: f32) {
        let size = ((screen_width() / scale).ceil() as u32 + 1, (screen_height() / scale).ceil() as u32 + 1);
        if size != self.size {
            self.size = size;
            let t = || target(size.0, size.1);
            (self.picture, self.plan, self.mirror, self.lit) = (t(), t(), t(), t());
        }
        set_camera(&self.camera(&self.picture, cam, scale));
        clear_background(BLACK);
    }

    /// Lights the picture and lays it on the screen; drawing goes to the screen again afterwards.
    pub(crate) fn finish(&self, art: &art::Art, ground: &Ground, s: &Scene) {
        self.draw_plan(art, ground, s);
        self.draw_mirror(art, ground, s);
        let (w, h) = (self.size.0 as f32, self.size.1 as f32);
        set_camera(&Camera2D { target: vec2(w / 2.0, h / 2.0), zoom: vec2(2.0 / w, 2.0 / h), render_target: Some(self.lit.clone()), ..Default::default() });
        let mat = &self.light_mat[s.cheap as usize];
        let (left, top) = ((s.cam.0 / s.scale).floor(), (s.cam.1 / s.scale).floor());
        let way = vec2(-s.sky.cast.0, -0.8).normalize();
        mat.set_uniform("View", [w, h, left, top]);
        mat.set_uniform("Sun", [s.sky.sun[0], s.sky.sun[1], s.sky.sun[2], s.sky.night]);
        mat.set_uniform("Shade", [s.sky.shade[0], s.sky.shade[1], s.sky.shade[2], s.clouds]);
        mat.set_uniform("Way", [way.x, way.y, s.clock, s.grey]);
        mat.set_uniform("Air", [s.mist, s.drift, s.sky.rim() * (1.0 - s.grey), 0.0]);
        // the lamps in view, the strongest first when there are more than the shader takes
        let t = TILE as f32;
        let mut lamps: Vec<[f32; 4]> = s.lights.iter().map(|l| [l.x * t - left, l.y * t - top, l.r * t, l.k])
            .filter(|l| l[0] > -l[2] && l[0] < w + l[2] && l[1] > -l[2] && l[1] < h + l[2]).collect();
        lamps.sort_by(|a, b| (b[2] * b[3]).total_cmp(&(a[2] * a[3])));
        lamps.resize(if s.cheap { LAMPS_CHEAP } else { LAMPS }, [0.0; 4]);
        mat.set_uniform_array("Lamps", &lamps.iter().map(|l| Vec4::from(*l)).collect::<Vec<_>>());
        mat.set_texture("Plan", self.plan.texture.clone());
        if let Some((lay, map)) = ground.lay() {
            mat.set_uniform("Map", map);
            mat.set_texture("Lay", lay);
            mat.set_texture("Mirror", self.mirror.texture.clone());
        }
        gl_use_material(mat);
        draw_texture_ex(&self.picture.texture, 0.0, 0.0, WHITE, DrawTextureParams { dest_size: Some(vec2(w, h)), ..Default::default() });
        gl_use_default_material();
        if !s.cheap { self.draw_halos(s); }
        set_default_camera();
        draw_texture_ex(&self.lit.texture, -s.cam.0.rem_euclid(s.scale), -s.cam.1.rem_euclid(s.scale), WHITE,
            DrawTextureParams { dest_size: Some(vec2(w * s.scale, h * s.scale)), ..Default::default() });
    }

    /// A halo round every lit window, door and lamp, laid over the lit picture.
    fn draw_halos(&self, s: &Scene) {
        gl_use_material(&self.halo_mat);
        let off = vec2(s.cam.0.rem_euclid(s.scale), s.cam.1.rem_euclid(s.scale));
        for m in s.marks {
            let Mark::Glow(r, k) = *m else { continue };
            if k < 0.05 { continue; }
            let (mid, half) = (((r.center() + off) / s.scale).round(), r.size() / s.scale / 2.0);
            let reach = 7.0 + half.x.max(half.y) * 1.2;
            let e = (half + reach).ceil();
            let c = Color::new(half.x / 64.0, half.y / 64.0, reach / 64.0, 0.6 * k);
            let v = [(-e.x, -e.y), (e.x, -e.y), (e.x, e.y), (-e.x, e.y)].map(|(x, y)| Vertex::new(mid.x + x, mid.y + y, 0.0, x, y, c)).to_vec();
            draw_mesh(&Mesh { vertices: v, indices: vec![0, 1, 2, 0, 2, 3], texture: None });
        }
        gl_use_default_material();
    }

    /// Everything that stands near water upside down below its feet, for the light pass to lay on the water.
    fn draw_mirror(&self, art: &art::Art, ground: &Ground, s: &Scene) {
        set_camera(&self.camera(&self.mirror, s.cam, s.scale));
        clear_background(BLANK);
        let ts = TILE as f32 * s.scale;
        let wet = |r: Rect| ground.wet_below((r.x + s.cam.0) / ts, (r.right() + s.cam.0) / ts, (r.bottom() + s.cam.1) / ts, r.h / ts);
        for (k, m) in s.marks.iter().enumerate() {
            let Mark::Stand(i, x, y, flip) = *m else { continue };
            let a = Rect { h: art.foot[i], ..art.rects[i] };
            let r = Rect::new(x, y, a.w * s.scale, a.h * s.scale);
            if !wet(r) { continue; }
            draw_texture_ex(&art.atlas[s.coat], x, r.bottom(), WHITE, DrawTextureParams { source: Some(a), dest_size: Some(r.size()), flip_x: flip, flip_y: true, ..Default::default() });
            // its lit windows (marked after it) are half see-through: that is how the light pass knows them
            for g in s.marks[k + 1..].iter().take_while(|m| matches!(m, Mark::Glow(..))) {
                if let Mark::Glow(w, k) = *g { if k > 0.3 && r.contains(w.center()) { draw_rectangle(w.x, 2.0 * r.bottom() - w.bottom(), w.w, w.h, Color::new(1.0, 0.7, 0.35, 0.5)); } }
            }
        }
    }

    /// Draws the plan: first every shadow on the ground, then what stands up over them, then what glows.
    fn draw_plan(&self, art: &art::Art, ground: &Ground, s: &Scene) {
        set_camera(&self.camera(&self.plan, s.cam, s.scale));
        clear_background(Color::new(0.5, 0.5, 1.0, 0.0));
        gl_use_material(&self.slope_mat);
        ground.draw_lay(s.cam, TILE as f32 * s.scale);
        gl_use_material(&self.shadow_mat);
        let (cast, size) = (s.sky.cast, vec2(art.relief.width(), art.relief.height()));
        // a picture's place on screen, down to its lowest drawn row
        let place = |i: usize, x: f32, y: f32| { let r = art.rects[i]; Rect::new(x, y, r.w * s.scale, art.foot[i] * s.scale) };
        let small = |i: usize| art.rects[i].w <= TILE as f32 && !(S_TREES..S_ROCKS).contains(&i) && !(S_SWAY..S_FOLK).contains(&i) && !(S_BLD..S_LIFE).contains(&i);
        // shadows are all one flat colour, so their order does not matter: gathered into a few large meshes
        let mut shadows = Quads::new(&art.relief);
        // (the sails cast whole quads: they borrow the middle of a drawn pixel)
        let solid = { let r = art.rects[S_SOIL]; Rect::new((r.x + 8.5) / size.x, (r.y + 8.5) / size.y, 0.0, 0.0) };
        for m in s.marks {
            match *m {
                Mark::Stand(i, x, y, flip) => {
                    // ducks lie on the water, and the cheap light leaves small things to their contact shadow
                    if (S_ANIMAL + sprites_animal::DUCKS..S_ANIMAL + sprites_animal::FOXES).contains(&i) || s.cheap && small(i) { continue; }
                    let (r, a) = (place(i, x, y), art.rects[i]);
                    let mut uv = Rect::new(a.x / size.x, a.y / size.y, a.w / size.x, art.foot[i] / size.y);
                    if flip { uv = Rect::new(uv.right(), uv.y, -uv.w, uv.h); }
                    // a building is as deep as its walls: its shadow is swept back over them
                    let cottage = (S_LIFE + sprites_life::VHOUSE..S_LIFE + sprites_life::SIGN).contains(&i);
                    let deep = if !((S_BLD..S_LIFE).contains(&i) || cottage) || a.w < 32.0 { 0 } else if a.w >= 48.0 { 20 } else { 12 };
                    // (one whose ridge runs along the front is highest halfway back: its shadow ends in a gable)
                    let ridge = if cottage { sprites_bld::ridge(0) } else if deep > 0 { sprites_bld::ridge(i - S_BLD) } else { 0.0 };
                    let whole = uv;
                    for k in 0..=deep {
                        let back = vec2(0.0, -(k as f32) * s.scale);
                        let cut = ((k as f32 * 2.0 / deep.max(1) as f32 - 1.0).abs() * ridge).round();
                        let (top, uv) = (r.y + cut * s.scale, Rect::new(whole.x, whole.y + cut / size.y, whole.w, whole.h - cut / size.y));
                        let corners = [vec2(r.x, top), vec2(r.right(), top), vec2(r.right(), r.bottom()), vec2(r.x, r.bottom())];
                        shadows.add(corners.map(|p| shadow_of(p, r.bottom(), cast) + back), uv);
                    }
                }
                Mark::Cast(p, base) => shadows.add(p.map(|p| shadow_of(p, base, cast)), solid),
                Mark::Glow(..) => {}
            }
        }
        shadows.flush();
        gl_use_material(&self.plan_mat);
        // (whoever walks under a tree or behind a house is shaded as a whole; shadows fall away from us, so only what is
        // drawn after someone, in front of them, can shade them)
        let casters: Vec<(usize, Rect)> = if s.cheap { Vec::new() } else {
            s.marks.iter().enumerate().filter_map(|(n, m)| match *m { Mark::Stand(i, x, y, _) if i < S_FOLK && !small(i) && !(S_BLD..S_LIFE).contains(&i) | (art.rects[i].w > TILE as f32) => Some((n, place(i, x, y))), _ => None }).collect()
        };
        for (n, m) in s.marks.iter().enumerate() {
            match *m {
                Mark::Stand(i, x, y, flip) => {
                    let r = place(i, x, y);
                    let feet = vec2(r.center().x, r.bottom());
                    let lit = if small(i) { casters.iter().filter(|c| c.0 > n).fold(1.0f32, |l, c| l.min(lit_beside(feet, c.1, cast, 3.0 * s.scale))) } else { 1.0 };
                    let a = art.rects[i];
                    draw_texture_ex(&art.relief, x, y, Color::new(0.5, lit, if flip { 1.0 } else { 0.0 }, 1.0),
                        DrawTextureParams { source: Some(a), dest_size: Some(vec2(a.w, a.h) * s.scale), flip_x: flip, ..Default::default() });
                }
                Mark::Glow(r, k) => draw_rectangle(r.x, r.y, r.w, r.h, Color::new(1.0, k, 0.0, 1.0)),
                Mark::Cast(..) => {}
            }
        }
        gl_use_default_material();
    }
}

/// A lit window: (light centre x, y in tiles, pane top-left in tiles, pane size in tiles, strength).
pub(crate) type LitWindow = (f32, f32, (f32, f32), (f32, f32), f32);

/// Windows that glow after dark: (see `LitWindow`).
/// The house stays lit in the evening and goes dark once the farmer is asleep past midnight; the barn, coop and
/// mill show a dim lamp. The `cottages` (their bottom-left tiles) are lit from dusk until each household goes to bed.
pub(crate) fn lit_windows(world: &World, sleeping: bool, cottages: &[(usize, usize)]) -> Vec<LitWindow> {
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
    if !late { add((world.agent.house_lvl as usize).min(3), sim::HOUSE_LEFT as f32, (HOUSE.1 + 1) as f32, 1.0); }
    for (b, pic) in [(Building::Barn, sprites_bld::BARN), (Building::Coop, sprites_bld::COOP), (Building::Windmill, sprites_bld::WINDMILL)] {
        if world.has(b) { let (x, y) = b.site(); add(pic, x as f32, (y + 1) as f32, 0.5); }
    }
    for (i, &(x, y)) in cottages.iter().enumerate() {
        let bedtime = 0.925 + 0.02 * (i * 2 % 3) as f64; // 22:12 to 23:10
        if (0.5..bedtime).contains(&p) { add(0, x as f32, (y + 1) as f32, 0.7); }
    }
    v
}

pub(crate) fn darkness(phase: f64) -> f32 {
    // brightest at noon (0.5), darkest at midnight (0.0)
    let light = (phase * std::f64::consts::TAU - std::f64::consts::PI).cos() as f32; // -1 midnight .. 1 noon
    ((0.3 - light) * 0.55).clamp(0.0, 0.6)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Shadows point west in the morning and east in the evening, shortest around noon, and never jump: sun and
    /// moon change places only while nothing casts a shadow.
    #[test]
    fn low_sun_keeps_grass_green_and_water_blue() {
        for p in [0.25, 0.70, 0.73, 0.75, 0.77, 0.785] {
            let [r, g, b] = sky(p).sun;
            assert!(0.70 * g > 0.49 * r, "grass turns olive at {p}");
            assert!(0.66 * b > 0.50 * g && 0.50 * g > 0.35 * r, "water turns grey at {p}");
        }
    }
    #[test]
    fn shadows_turn_and_lengthen_with_the_hour() {
        let len = |p: f64| { let c = sky(p).cast; c.0.hypot(c.1) };
        assert!(sky(0.27).cast.0 < -1.0 && sky(0.77).cast.0 > 1.0);
        assert!(len(0.5) < 0.6 && len(0.27) > 2.0 * len(0.5) && len(0.77) > 2.0 * len(0.5));
        let mut last = sky(0.0);
        for i in 1..=2000 {
            let s = sky(i as f64 / 2000.0);
            let depth = (0..3).map(|j| (s.sun[j] - s.shade[j]).abs()).fold(0.0, f32::max);
            assert!(depth < 0.03 || (s.cast.0 - last.cast.0).abs() < 0.03, "a shadow jumps at {i}");
            for j in 0..3 { assert!((s.sun[j] - last.sun[j]).abs() < 0.05 && (s.shade[j] - last.shade[j]).abs() < 0.05, "the light jumps at {i}"); }
            assert!(s.cast.1 < -0.2, "a shadow always falls a little behind (lit_beside divides by it)");
            last = s;
        }
    }

    #[test]
    fn dusk_is_warm_night_is_blue_and_a_storm_takes_the_shadows() {
        let (noon, dusk, night) = (sky(0.5), sky(0.75), sky(0.95));
        assert!(dusk.sun[0] > 1.45 * dusk.sun[2] && noon.sun[0] < 1.2 * noon.sun[2]);
        assert!(night.sun[2] > 1.5 * night.sun[0] && night.sun[1] < 0.6 * noon.sun[1]);
        assert_eq!((noon.night, night.night), (0.0, 1.0));
        let storm = noon.clouded(1.0);
        assert!((0..3).all(|j| (storm.sun[j] - storm.shade[j]).abs() < 1e-5 && storm.sun[j] < noon.sun[j]));
        assert_eq!(noon.clouded(0.0), noon);
        let snowy = dusk.on_snow(1.0);
        assert!(snowy.sun[0] > snowy.sun[2] && snowy.sun[0] - snowy.sun[2] < 0.6 * (dusk.sun[0] - dusk.sun[2]));
    }

    #[test]
    fn the_rim_belongs_to_the_low_sun() {
        assert_eq!((sky(0.5).rim(), sky(0.95).rim(), sky(0.05).rim()), (0.0, 0.0, 0.0));
        assert!(sky(0.27).rim() > 0.3 && sky(0.76).rim() > 0.3);
        assert_eq!(sky(0.76).clouded(1.0).rim(), 0.0);
        for i in 1..=2000 {
            let (a, b) = (sky((i - 1) as f64 / 2000.0).rim(), sky(i as f64 / 2000.0).rim());
            assert!((a - b).abs() < 0.06, "the rim jumps at {i}");
        }
    }

    #[test]
    fn mist_gathers_at_dawn_and_is_gone_by_nine() {
        let mut world = World::new(7);
        world.weather = Weather::Sunny;
        world.wind = 0.2;
        let mut at = |hour: f64| { world.time = hour / 24.0 * DAY; mist(&world) };
        assert!(at(6.0) > 0.4 && at(7.5) < at(6.0) && at(7.5) > 0.0);
        assert_eq!((at(9.0), at(12.0), at(20.0), at(3.0)), (0.0, 0.0, 0.0, 0.0));
    }

    #[test]
    fn feet_in_a_shadow_are_shaded() {
        let tree = Rect::new(100.0, 100.0, 16.0, 30.0);
        let cast = (1.5, -0.3);
        // halfway up the tree's shadow, beside it, and in front of the tree
        assert!(lit_beside(vec2(108.0 + 22.5, 130.0 - 4.5), tree, cast, 3.0) < 0.1);
        assert_eq!(lit_beside(vec2(108.0 - 22.5, 130.0 - 4.5), tree, cast, 3.0), 1.0);
        assert_eq!(lit_beside(vec2(108.0, 134.0), tree, cast, 3.0), 1.0);
    }

    #[test]
    fn the_light_gets_cheaper_only_when_frames_stay_slow() {
        let run = |g: &mut LightGuard, fps: f32, secs: f32| for _ in 0..(fps * secs) as u32 { g.frame(1.0 / fps); };
        let mut g = LightGuard::new(None);
        run(&mut g, 60.0, 10.0);
        run(&mut g, 30.0, 10.0); // a phone saving power
        run(&mut g, 15.0, 2.0); // a hiccup
        run(&mut g, 60.0, 5.0);
        for _ in 0..20 { g.frame(2.0); } // a hidden tab
        assert!(!g.cheap);
        run(&mut g, 18.0, 5.0);
        assert!(g.cheap);
        run(&mut g, 60.0, 10.0);
        assert!(g.cheap, "it never flips back");
        // the URL option decides for good
        let mut full = LightGuard::new(Some(2));
        run(&mut full, 10.0, 10.0);
        assert!(!full.cheap && LightGuard::new(Some(1)).cheap);
    }
}
