//! The water, drawn live over the baked ground: ponds, lakes and the river with moving light on the bed, foam at the
//! shore, rings of rain, ice, and the falls. Where it lies and how deep it is comes from the bake (ground.rs, `LAY`).
//! It marks its pixels with a low alpha in the small picture, so the light pass knows what to mirror things in.
use crate::{render::{Ground, NOISE}, sprites::color_of};
use macroquad::miniquad::{UniformDesc, UniformType};
use macroquad::models::{draw_mesh, Mesh, Vertex};
use macroquad::prelude::*;

/// Texture coordinates are map pixels here.
const WATER: &str = "
varying vec2 uv; varying vec4 col;
uniform sampler2D Texture; uniform sampler2D Lay;
uniform vec4 Map;   // the part of the map `Lay` covers, in pixels
uniform vec4 Now;   // clock, how far it is frozen, rain
uniform vec4 Falls; // middle, top, half width and height of the ledge
// the water's colours, deep to white, in even steps
vec3 blue(float t) {
  t = floor(clamp(t, 0.0, 1.0) * 14.0 + 0.5) / 14.0;
  return t < 0.4 ? mix(DEEP, MID, t / 0.4) : t < 0.75 ? mix(MID, LIGHT, (t - 0.4) / 0.35) : mix(LIGHT, FOAM, (t - 0.75) / 0.25);
}
void main() {
  vec2 w = floor(uv) + 0.5;
  vec4 lay = texture2D(Lay, (w - Map.xy) / Map.zw);
  float up = floor(lay.b * 255.0 + 0.5);
  if (up < 0.5) discard;
  bool flows = up > 127.5; if (flows) up -= 128.0;
  float T = Now.x, deep = lay.a;
  if (deep > 0.9) {
    // the falls: long strands racing down, white where they break
    float v = noise(vec2(w.x * 0.55, w.y * 0.055 - T * 2.4)), v2 = noise(vec2(w.x * 0.25 + 5.0, w.y * 0.10 - T * 3.4));
    float t = 0.56 + 0.18 * step(0.46, v) + 0.18 * step(0.58, v2) - 0.16 * step(v, 0.26), y = w.y - Falls.y;
    if (y < 3.0) t = 0.92;
    if (y > Falls.w - 7.0 - 3.0 * sin(w.x * 0.6 + T)) t = 0.84 + 0.16 * step(0.42, noise(vec2(w.x * 0.3 + T * 1.5, w.y * 0.35 + T)));
    // a hard winter hangs it with ice
    if (Now.y > 0.5) t = 0.80 + 0.2 * step(0.5, noise(vec2(w.x * 0.6, w.y * 0.04)));
    gl_FragColor = vec4(blue(t), 1.0);
    return;
  }
  float d = deep * 51.0; // about pixels from the shore
  // the bank above the water, a few pixels of bare earth
  vec2 below = w - vec2(Falls.x, Falls.y + Falls.w);
  bool pool = abs(below.x) < 44.0 && below.y > -1.0 && below.y < 60.0;
  float bank = 2.0 + floor(noise(vec2(w.x / 5.0, 7.0)) * 3.0);
  if (up <= bank && !(pool && below.y < 6.0)) { gl_FragColor = vec4(up < 1.5 ? BANK : up < bank ? BANK_DARK : BANK_DEEP, 1.0); return; }

  if (Now.y > 0.02 && d < Now.y * 34.0 + 5.0 * noise(w / 6.0) - 4.0 || Now.y > 0.5) {
    // ice, growing in from the shore
    float t = 0.85 + 0.03 * step(0.55, noise(w * 0.05));
    if (abs(noise(w * 0.07) - 0.5) < 0.012) t = 1.0;
    if (hash(floor(w / vec2(3.0, 1.0))) > 0.985) t = 0.95;
    gl_FragColor = vec4(blue(t), 0.25);
    return;
  }
  float t = mix(0.62, 0.20, smoothstep(1.0, 30.0, d)), net = 1.0;
#ifdef CHEAP
  float n1 = noise(flows ? vec2(w.x * 0.13, w.y * 0.05 - T * 0.7) : vec2(w.x * 0.055 + T * 0.22, w.y * 0.13 - T * 0.10));
  net = abs(n1 - 0.5);
#else
  float n1 = noise(flows ? vec2(w.x * 0.13 + 3.0, w.y * 0.05 - T * 0.7) : vec2(w.x * 0.055 + T * 0.22, w.y * 0.13 - T * 0.10));
  float n2 = noise(flows ? vec2(w.x * 0.10, w.y * 0.035 - T * 0.45) : vec2(w.x * 0.06 - T * 0.17 + 9.0, w.y * 0.14 + T * 0.08));
  net = abs(n1 - n2);
#endif
  // light bent by the ripples: a bright net that wanders over the bed, clearest in the shallows
  float clear = 1.0 - smoothstep(4.0, 26.0, d);
  if (net < 0.03) t += 0.09 + 0.17 * clear; else if (net < 0.065) t += 0.03 + 0.08 * clear;
  if (n1 > 0.72) t -= 0.05;
  // foam breathing at the water's edge, and a second line further out now and then
  float edge = 1.3 + 0.9 * sin(T * 1.3 + w.x * 0.13 + w.y * 0.09);
  bool foam = d < edge || up == bank + 1.0 && n1 > 0.35;
  if (!foam && abs(d - (6.0 + 1.6 * sin(T * 0.8 + w.x * 0.07))) < 0.7 && noise(w * vec2(0.13, 0.2) + 3.0) > 0.52) t += 0.16;
  // where the falls come down the pool boils
  if (pool) {
    float r = length(below * vec2(0.55, 1.0)), f = noise(vec2(w.x * 0.22, w.y * 0.22 - T * 2.2));
    if (f > 0.22 + r / 42.0) { foam = true; } else if (f > 0.10 + r / 50.0) t += 0.18;
  }
  if (Now.z > 0.0) {
    // rings of rain
    vec2 size = vec2(17.0, 11.0), c = floor(w / size); float one = hash(c + 3.0), k = T * 1.3 + one, n = floor(k); k -= n;
    vec2 o = (vec2(hash(c + n), hash(c + n + 9.0)) * 0.6 + 0.2) * size;
    float r = length((w - c * size - o) * vec2(1.0, 1.7));
    if (abs(r - k * 7.0) < 0.6 && one < Now.z) t += 0.24 * (1.0 - k);
  }
  vec3 c = blue(t);
  // the sandy bed shows through where it is shallow
  c = mix(c, SAND, floor((1.0 - smoothstep(1.0, 13.0, d)) * 5.0) / 5.0 * 0.42);
  if (foam) c = blue(n1 > 0.62 ? 0.88 : 0.97);
  gl_FragColor = vec4(c, 0.0);
}";

pub(crate) struct Water { mat: [Material; 2] }

/// How the water is now.
pub(crate) struct Mood { pub(crate) clock: f32, pub(crate) ice: f32, pub(crate) rain: f32, pub(crate) cheap: bool }

impl Water {
    pub(crate) fn new() -> Self {
        let ink = |name: &str, c: u8| { let [r, g, b, _] = color_of(c); format!("#define {name} vec3({:.4}, {:.4}, {:.4})\n", r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0) };
        let inks: String = [("DEEP", b'N'), ("MID", b'B'), ("LIGHT", b'a'), ("FOAM", b'q'), ("SAND", b'{'), ("BANK", b'4'), ("BANK_DARK", b'5'), ("BANK_DEEP", b'm')].map(|(n, c)| ink(n, c)).concat();
        let load = |head: &str| load_material(ShaderSource::Glsl { vertex: crate::render::VERTEX, fragment: &format!("#version 100\nprecision highp float;\n{head}{inks}{NOISE}{WATER}") },
            // no blending: the alpha is a mark for the light pass, not see-through
            MaterialParams { uniforms: ["Map", "Now", "Falls"].map(|n| UniformDesc::new(n, UniformType::Float4)).to_vec(), textures: vec!["Lay".into()], ..Default::default() }).expect("water shader");
        Water { mat: [load(""), load("#define CHEAP\n")] }
    }

    /// Draws every piece of water in view into the small picture. `cam` and `scale` as for the world.
    pub(crate) fn draw(&self, ground: &Ground, seed: u32, mood: &Mood, cam: (f32, f32), scale: f32) {
        let Some((lay, map)) = ground.lay() else { return };
        let mat = &self.mat[mood.cheap as usize];
        mat.set_uniform("Map", map);
        mat.set_uniform("Now", [mood.clock, mood.ice, mood.rain, 0.0]);
        mat.set_uniform("Falls", <[f32; 4]>::from(crate::render::falls(seed)));
        mat.set_texture("Lay", lay);
        gl_use_material(mat);
        let v = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)].map(|(x, y)| {
            let (mx, my) = (map[0] + x * map[2], map[1] + y * map[3]);
            Vertex::new(mx * scale - cam.0, my * scale - cam.1, 0.0, mx, my, WHITE)
        });
        draw_mesh(&Mesh { vertices: v.to_vec(), indices: vec![0, 1, 2, 0, 2, 3], texture: None });
        gl_use_default_material();
    }
}
