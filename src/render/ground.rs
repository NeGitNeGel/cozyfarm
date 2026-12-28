//! The ground that does not move, baked: grass, fields, paths, shores, the ledge at the falls, flowers and small
//! details of the view and a few tiles round it are made once into a texture, one pixel per sprite pixel, and laid
//! down in one go until something on them changes. The farm changes tile by tile, but nothing here is drawn as tiles:
//! what lies where goes into two small pictures (one pixel per tile), and shaders grow soft, ragged shapes out of
//! them. Water (render/water.rs) reads the shores made here; bridges and crops stay live and are drawn over it.
use crate::{art, sim::{terrain, Season, Tile, World, MAP_H, MAP_W}, sprites::{season_color, TILE}, sprites_gen::DETAILS, sprites_life, S_DETAIL, S_FLOWERS, S_GARDEN, S_LIFE};
use macroquad::miniquad::{UniformDesc, UniformType};
use macroquad::models::{draw_mesh, Mesh, Vertex};
use macroquad::prelude::*;

/// How many tiles beyond the view are baked too, so a gliding camera bakes only now and then.
const MARGIN: usize = 6;
/// Tiles round the baked area that the shapes at its rim still depend on.
const RING: usize = 2;
/// How far from land (in tiles) water still gets deeper.
const DEEPEST: usize = 4;

/// Which season's art the ground wears: the atlas, how far the winter atlas is laid over it (0..1), bare of blossoms.
#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Coat { pub(crate) base: usize, pub(crate) snow: f32, pub(crate) winter: bool }

/// What the last bake left behind.
struct Baked {
    /// the shapes of water, fields and paths; the ground's colours; how it slopes and where the water is.
    shapes: RenderTarget, colours: RenderTarget, lay: RenderTarget,
    what: Texture2D, land: Texture2D, palette: Texture2D,
    /// In tiles: x0, y0, x1, y1.
    area: (usize, usize, usize, usize), coat: Coat, tiles: Vec<u8>,
}

pub(crate) struct Ground { baked: Option<Baked>, shapes_mat: Material, colours_mat: Material, lay_mat: Material }

/// What the baked ground shows of a tile.
fn looks(t: Tile) -> u8 {
    match t { Tile::Pond => 1, Tile::Soil | Tile::Crop { .. } => 2, Tile::Path => 3, Tile::Flower => 4, Tile::Garden => 5, Tile::Grass => 6, _ => 0 }
}

/// A path tile with water on both sides is a bridge: water flows under it.
pub(crate) fn is_bridge(world: &World, x: usize, y: usize) -> bool {
    let wet = |dx: i32, dy: i32| {
        let (nx, ny) = (x as i32 + dx, y as i32 + dy);
        nx >= 0 && ny >= 0 && (nx as usize) < MAP_W && (ny as usize) < MAP_H && world.tile(nx as usize, ny as usize) == Tile::Pond
    };
    world.tile(x, y) == Tile::Path && (wet(-1, 0) && wet(1, 0) || wet(0, -1) && wet(0, 1))
}

/// The tiles from `from` to `to` (not included) with a margin, inside the map: (x0, y0, x1, y1).
fn around(from: (usize, usize), to: (usize, usize)) -> (usize, usize, usize, usize) {
    (from.0.saturating_sub(MARGIN), from.1.saturating_sub(MARGIN), (to.0 + MARGIN).min(MAP_W), (to.1 + MARGIN).min(MAP_H))
}

/// The palette characters the ground is painted with and their names in the shaders.
const INKS: [(&str, u8); 23] = [
    ("GRASS_DEEP", b'0'), ("GRASS_DARK", b'8'), ("GRASS", b'7'), ("GRASS_LIGHT", b'9'), ("DRY", b'T'), ("DRY_LIGHT", b'Y'),
    ("WOOD", b'J'), ("WOOD_DARK", b'Q'), ("LITTER", b'R'), ("PEBBLE", b'u'), ("PEBBLE_DARK", b'U'), ("PEBBLE_LIGHT", b'v'),
    ("SOIL_DEEP", b'm'), ("SOIL_DARK", b'5'), ("SOIL", b'4'), ("SOIL_LIGHT", b'6'), ("DIRT_LIGHT", b'{'), ("DIRT", b'}'), ("DIRT_DARK", b'|'),
    ("ROCK_LIGHT", b'x'), ("ROCK", b'X'), ("ROCK_DARK", b'z'), ("MOSS", b'M'),
];

/// Smooth noise, shared by the ground and water shaders.
pub(crate) const NOISE: &str = "
float hash(vec2 p) { return fract(sin(dot(mod(p, 289.0), vec2(12.9898, 78.233))) * 43758.5453); }
float noise(vec2 p) {
  vec2 i = floor(p), f = fract(p); f = f * f * (3.0 - 2.0 * f);
  return mix(mix(hash(i), hash(i + vec2(1, 0)), f.x), mix(hash(i + vec2(0, 1)), hash(i + vec2(1, 1)), f.x), f.y);
}
";

/// What every bake shader starts with. `at()` is the map pixel being made.
const HEAD: &str = "#version 100
precision highp float;
varying vec2 uv; varying vec4 col;
uniform sampler2D Texture;
uniform vec4 Area;  // corner on the map and size, in pixels
uniform vec4 Tiles; // corner and size of the tile pictures, in tiles
uniform vec4 Falls; // middle, top, half width and height of the ledge, in pixels
uniform vec4 Snow;  // how much snow lies, 0..1
vec2 at() { return floor(uv * Area.zw) + 0.5 + Area.xy; }
// one value per tile, spread softly over its neighbours: shapes cut out of it have round corners
vec4 soft(sampler2D t, vec2 w) {
  vec2 q = w / 16.0 - Tiles.xy, c = floor(q), f = q - c - 0.5;
  vec2 a = 0.5 * (0.5 - f) * (0.5 - f), b = 0.75 - f * f, d = 0.5 * (0.5 + f) * (0.5 + f);
#define T(x, y) texture2D(t, (c + vec2(x, y) + 0.5) / Tiles.zw)
  return (T(-1.0, -1.0) * a.x + T(0.0, -1.0) * b.x + T(1.0, -1.0) * d.x) * a.y
       + (T(-1.0, 0.0) * a.x + T(0.0, 0.0) * b.x + T(1.0, 0.0) * d.x) * b.y
       + (T(-1.0, 1.0) * a.x + T(0.0, 1.0) * b.x + T(1.0, 1.0) * d.x) * d.y;
}
#define WET 0.5
#define DUG 0.38
#define TROD 0.36
";

/// The shapes: red water, green dug soil, blue paths (each cut at its own level), alpha how far out the water is.
const SHAPES: &str = "
void main() {
  vec2 w = at();
  vec4 s = soft(Texture, w);
  float big = noise(w / 9.0) - 0.5, small = noise(w / 2.3 + 40.0) - 0.5;
  // only a border wanders: where a kind is nowhere near there is nothing to add to
  vec3 near = min(s.rgb * 4.0, 1.0) * min((1.0 - s.rgb) * 4.0, 1.0);
  s.rgb += near * (vec3(0.26, 0.12, 0.20) * big + vec3(0.07, 0.10, 0.12) * small);
  gl_FragColor = s;
}";

/// The ground's colours.
const COLOURS: &str = "
uniform sampler2D Land; uniform sampler2D Palette;
float snowy;
vec3 ink(float i) { return texture2D(Palette, vec2((i + 0.5) / INKS, snowy)).rgb; }
vec4 shape(vec2 d) { return texture2D(Texture, uv + d / Area.zw); }
// flat stones: how far inside one, its shade in y (0..1), and a number of its own; negative between them
vec3 stones(vec2 w, vec2 size) {
  vec2 q = w / size, c = floor(q); float one = 9.0, two = 9.0; vec2 mine = c, to = vec2(0.0);
  for (int y = -1; y <= 1; y++) for (int x = -1; x <= 1; x++) {
    vec2 k = c + vec2(x, y), o = k + 0.2 + 0.6 * vec2(hash(k), hash(k + 31.0)) - q; float d = length(o);
    if (d < one) { two = one; one = d; mine = k; to = o; } else if (d < two) two = d;
  }
  return vec3(two - one - 0.17, clamp(0.5 + to.y * 0.8 + to.x * 0.4, 0.0, 1.0), hash(mine + 7.0));
}
// a tuft of grass: 0 none, 1 its foot, 2 its blades, 3 their tips
float tuft(vec2 w, vec2 size, float share) {
  vec2 c = floor(w / size); float h = hash(c + 3.0);
  if (h > share) return 0.0;
  vec2 d = floor(w - c * size) - floor(vec2(2.0 + hash(c + 11.0) * (size.x - 5.0), size.y - 1.0));
  float tall = d.x == 0.0 ? 4.0 : d.x == 2.0 ? 3.0 : d.x == -2.0 ? 2.0 + floor(h / share * 2.0) : (abs(d.x) == 1.0) ? 1.0 : 0.0;
  if (-d.y >= tall || d.y > 0.0) return 0.0;
  return tall < 1.5 ? 1.0 : -d.y > tall - 1.5 ? 3.0 : 2.0;
}
vec3 grass(vec2 w) {
  vec4 land = soft(Land, w);
  float grain = hash(w) - 0.5, near = noise(w / 5.0) - 0.5;
  // broad, calm patches of light and shade
  float g = noise(w / 46.0 + 5.0) * 0.55 + noise(w / 19.0) * 0.45 + near * 0.10 + (land.b - 0.5) * 0.5;
  vec3 c = ink(GRASS);
  float bright = 0.0;
  if (g > 0.70) { c = mix(c, ink(GRASS_LIGHT), 0.55); bright = 1.0; }
  else if (g > 0.56) c = mix(c, ink(GRASS_LIGHT), 0.25);
  else if (g < 0.32) c = mix(c, ink(GRASS_DARK), 0.75);
  else if (g < 0.43) c = mix(c, ink(GRASS_DARK), 0.35);
  float edge = near * 0.5 + (noise(w / 14.0 + 60.0) - 0.5) * 0.6;
  float dry = (0.5 - land.b) * 2.6 + edge, wood = (land.r - 0.5) * 2.2 + edge, stone = (land.g - 0.5) * 2.2 + edge;
  if (dry > 0.75) c = mix(ink(DRY), ink(DRY_LIGHT), step(1.0, dry) * 0.5); else if (dry > 0.5) c = mix(c, ink(DRY), 0.6);
  // under the trees: deep green, moss and fallen leaves
  bool shady = wood > 0.12;
  if (wood > 0.45) c = mix(ink(WOOD), ink(GRASS_DARK), near > 0.05 ? 0.45 : 0.0); else if (wood > 0.12) c = mix(ink(GRASS_DARK), ink(WOOD), 0.25); else if (wood > 0.0) c = mix(c, ink(GRASS_DARK), 0.7);
  if (shady && hash(floor(w / vec2(2.0, 1.0)) + 17.0) > 0.982) c = ink(LITTER);
  else if (shady && grain > 0.475) c = ink(WOOD_DARK);
  float t = tuft(w, vec2(11.0, 9.0), shady ? 0.10 : 0.26);
  if (t == 0.0) t = tuft(w + vec2(5.0, 40.0), vec2(17.0, 13.0), 0.30);
  if (t > 2.5) c = mix(c, ink(shady ? GRASS_DARK : dry > 0.5 ? DRY_LIGHT : GRASS_LIGHT), bright > 0.5 ? 0.95 : 0.75);
  else if (t > 0.5) c = mix(c, ink(shady ? WOOD_DARK : GRASS_DARK), t > 1.5 ? 0.8 : 1.0);
  // stony ground: loose stones, more of them the further in
  if (stone > 0.0) {
    vec3 s = stones(w, vec2(8.0, 6.0));
    float share = 0.05 + 0.34 * min(stone, 1.0) * smoothstep(0.35, 0.75, noise(w / 23.0 + 12.0));
    if (s.z < share && s.x > 0.12) c = ink(s.y > 0.66 ? PEBBLE_LIGHT : s.y > 0.38 ? PEBBLE : PEBBLE_DARK);
    else if (s.z < share && s.x > 0.0) c = mix(c, ink(GRASS_DEEP), 0.6);
  }
  return c;
}
vec3 soil(vec2 w, float in_by) {
  // ploughed ridges, two to a tile, that never run quite straight
  float bend = (noise(vec2(w.x / 21.0, floor(w.y / 8.0) * 3.0)) - 0.5) * 3.0;
  float r = fract((w.y + bend) / 8.0), clod = hash(floor(w / vec2(2.0, 1.0)));
  float t = r < 0.14 ? 1.0 : r < 0.40 ? 2.0 : r < 0.72 ? 1.0 : 0.0;
  if (clod > 0.93) t += 1.0; else if (clod < 0.08) t -= 1.0;
  vec3 c = ink(t > 1.5 ? SOIL_LIGHT : t > 0.5 ? SOIL : SOIL_DARK);
  if (t < -0.5) c = ink(SOIL_DEEP);
  if (snowy > 0.5 && t > 1.5) c = ink(GRASS_LIGHT); else if (snowy > 0.5 && t > 0.5 && clod > 0.5) c = mix(c, ink(GRASS_DARK), 0.6);
  // the turf throws a little shade on the field below it
  if (shape(vec2(0.0, -3.0)).g < DUG) c = mix(c, ink(SOIL_DEEP), 0.55);
  if (in_by < 0.035) c = ink(SOIL_DEEP);
  return c;
}
vec3 path(vec2 w, float in_by) {
  float n = noise(w / 7.0) * 0.7 + hash(floor(w / vec2(2.0, 1.0))) * 0.3;
  vec3 c = ink(n > 0.66 ? DIRT_LIGHT : n > 0.30 ? DIRT : DIRT_DARK);
  // worn flat stones, sunk into the dirt
  vec3 s = stones(w + 200.0, vec2(9.0, 7.0));
  float laid = noise(w / 40.0 + 90.0) * 0.5 + 0.28;
  if (s.z < laid && in_by > 0.06) {
    if (s.x > 0.06) c = ink(s.y > 0.62 ? PEBBLE_LIGHT : s.y > 0.30 ? PEBBLE : PEBBLE_DARK);
    else if (s.x > -0.06) c = ink(DIRT_DARK);
  }
  if (shape(vec2(0.0, -2.0)).b < TROD) c = mix(c, ink(DIRT_DARK), 0.7);
  if (in_by < 0.03) c = mix(ink(DIRT_DARK), ink(SOIL_DARK), 0.5);
  return c;
}
// the ledge the river falls over; alpha 0 where there is none
vec4 ledge(vec2 w) {
  float side = abs(w.x - Falls.x), n = noise(vec2(w.x / 6.0, 20.0)) * 8.0 + floor(noise(vec2(w.x / 11.0, 50.0)) * 3.0) * 3.0;
  if (side > Falls.z || w.y < Falls.y - 8.0 || w.y > Falls.y + Falls.w + 9.0) return vec4(0.0);
  float tall = Falls.w * smoothstep(0.0, 40.0, Falls.z - side - n), foot = Falls.y + Falls.w - 2.0 + noise(vec2(w.x / 7.0, 4.0)) * 4.0, top = foot - tall + (n - 7.0) * 0.45;
  if (tall < 5.0 || w.y < top - 1.0) return vec4(0.0);
  if (w.y > foot) {
    // stones that broke off, and the ledge's own shade
    vec3 s = stones(w + 50.0, vec2(7.0, 5.0));
    if (w.y < foot + 7.0 && s.z < 0.45 && s.x > 0.08) return vec4(ink(s.y > 0.6 ? ROCK_LIGHT : s.y > 0.35 ? ROCK : ROCK_DARK), 1.0);
    return w.y < foot + 3.0 ? vec4(mix(grass(w), ink(GRASS_DEEP), 0.75), 1.0) : vec4(0.0);
  }
  // turf hangs over the top
  float hang = 2.5 + noise(vec2(w.x / 3.0, 3.0)) * 5.0;
  if (w.y < top + hang) return vec4(w.y < top ? ink(GRASS_LIGHT) : w.y > top + hang - 1.5 ? ink(GRASS_DEEP) : ink(GRASS_DARK), 1.0);
  vec3 s = stones(w + vec2(0.0, noise(w / 13.0) * 6.0), vec2(13.0, 8.0));
  float shade = s.y + (s.z - 0.5) * 0.35 - 0.30 * (w.y - top) / tall;
  vec3 c = ink(s.x < 0.0 ? ROCK_DARK : shade > 0.45 ? ROCK_LIGHT : shade > 0.12 ? ROCK : ROCK_DARK);
  if (s.x < -0.09) c = ink(SOIL_DEEP);
  if (snowy < 0.5 && noise(w / 8.0 + 70.0) > 0.68) c = mix(c, ink(MOSS), 0.6);
  return vec4(c, 1.0);
}
void main() {
  vec2 w = at();
  vec4 s = shape(vec2(0.0));
  // snow comes and goes in patches
  snowy = noise(w / 6.0 + 9.0) * 0.6 + noise(w / 31.0) * 0.4 < Snow.x * 1.02 - 0.01 ? 0.75 : 0.25;
  vec3 c;
  vec4 rock = ledge(w);
  if (rock.a > 0.5) c = rock.rgb;
  else if (s.b > TROD && s.b - TROD > s.g - DUG) c = path(w, s.b - TROD);
  else if (s.g > DUG) c = soil(w, s.g - DUG);
  else {
    c = grass(w);
    // trodden and dug edges: the last blades stand dark against the bare earth
    if (shape(vec2(0.0, 1.0)).g > DUG || shape(vec2(1.0, 0.0)).g > DUG || shape(vec2(-1.0, 0.0)).g > DUG
      || shape(vec2(0.0, 1.0)).b > TROD || shape(vec2(1.0, 0.0)).b > TROD || shape(vec2(-1.0, 0.0)).b > TROD) c = ink(GRASS_DARK);
    else if (shape(vec2(0.0, -1.0)).g > DUG || shape(vec2(0.0, -1.0)).b > TROD) c = ink(GRASS_LIGHT);
  }
  // the shore: damp sand and shingle down to the water
  if (rock.a < 0.5 && s.r > 0.37 + 0.07 * noise(w / 11.0 + 33.0)) {
    vec3 p = stones(w + 90.0, vec2(5.0, 4.0));
    c = ink(s.r > 0.465 ? DIRT_DARK : DIRT);
    if (p.z < 0.28 && p.x > 0.1) c = ink(p.y > 0.55 ? PEBBLE_LIGHT : PEBBLE);
  } else if (rock.a < 0.5 && s.r > 0.35) c = mix(c, ink(GRASS_DEEP), 0.5);
  gl_FragColor = vec4(c, 1.0);
}";

/// How the ground lies, for the light pass and the water: red and green the way it slopes, blue how many pixels up
/// the screen the shore is (0 on land; 128 more in flowing water), alpha how deep it is (1 where the water falls).
const LAY: &str = "
uniform sampler2D Shapes; uniform sampler2D Land;
float high(vec2 d) {
  vec2 q = uv + d / Area.zw; vec4 s = texture2D(Shapes, q);
  // light pixels stick out; fields and paths lie a little lower than the grass
  return dot(texture2D(Texture, q).rgb, vec3(0.3, 0.55, 0.15)) * 1.6 - 0.5 * step(DUG, s.g) - 0.3 * step(TROD, s.b);
}
bool falling(vec2 w) { return abs(w.x - Falls.x) < Falls.z && w.y > Falls.y - 1.0 && w.y < Falls.y + Falls.w; }
void main() {
  vec2 w = at();
  vec4 s = texture2D(Shapes, uv);
  vec2 n = clamp(vec2(high(vec2(-1, 0)) - high(vec2(1, 0)), high(vec2(0, -1)) - high(vec2(0, 1))) * 0.9, -0.9, 0.9);
  float up = 0.0, deep = 0.0;
  if (s.r > WET) {
    up = 120.0;
    for (int i = 1; i < 120; i++) {
      vec2 d = vec2(0.0, -float(i));
      if (texture2D(Shapes, uv + d / Area.zw).r <= WET || falling(w + d)) { up = float(i); break; }
    }
    n = vec2(0.0);
    deep = falling(w) ? 1.0 : clamp((s.r - WET) * 0.5 + s.a * 0.75, 0.0, 1.0) * 0.78;
    if (texture2D(Land, (w / 16.0 - Tiles.xy) / Tiles.zw).a > 0.5) up += 128.0;
  }
  // (whole steps, so flat ground is exactly the middle of the scale)
  gl_FragColor = vec4((floor(n * 127.0 + 0.5) + 128.0) / 255.0, up / 255.0, deep);
}";

fn target(w: u32, h: u32) -> RenderTarget {
    let t = render_target(w, h);
    t.texture.set_filter(FilterMode::Nearest);
    t
}

fn texture(w: usize, h: usize, px: &[u8]) -> Texture2D {
    let t = Texture2D::from_rgba8(w as u16, h as u16, px);
    t.set_filter(FilterMode::Nearest);
    t
}

/// 0..1 as a colour byte.
fn byte(v: f32) -> u8 { (v.clamp(0.0, 1.0) * 255.0).round() as u8 }

/// Tiles to the nearest one that is not water, at most `DEEPEST`, over `DEEPEST`.
fn out_from_land(water: &dyn Fn(i32, i32) -> bool, x: i32, y: i32) -> f32 {
    let r = DEEPEST as i32;
    let mut best = r as f32;
    for dy in -r..=r { for dx in -r..=r {
        if !water(x + dx, y + dy) { best = best.min((dx as f32).hypot(dy as f32) - 0.5); }
    } }
    best.max(0.0) / r as f32
}

impl Ground {
    pub(crate) fn new() -> Self {
        let inks: String = INKS.iter().enumerate().map(|(i, (name, _))| format!("#define {name} {i}.0\n")).collect();
        let load = |body: &str, textures: &[&str]| {
            let uniforms = ["Area", "Tiles", "Falls", "Snow"].map(|n| UniformDesc::new(n, UniformType::Float4)).to_vec();
            let fragment = format!("{HEAD}{NOISE}#define INKS {}.0\n{inks}{body}", INKS.len());
            load_material(ShaderSource::Glsl { vertex: crate::render::VERTEX, fragment: &fragment },
                MaterialParams { uniforms, textures: textures.iter().map(|t| t.to_string()).collect(), ..Default::default() }).expect("ground shader")
        };
        Ground { baked: None, shapes_mat: load(SHAPES, &[]), colours_mat: load(COLOURS, &["Land", "Palette"]), lay_mat: load(LAY, &["Shapes", "Land"]) }
    }

    /// Bakes the ground of the tiles `from`..`to` again if they moved out of the baked area or look different now.
    /// Changes the camera: call it before the frame's own.
    pub(crate) fn refresh(&mut self, art: &art::Art, world: &World, from: (usize, usize), to: (usize, usize), coat: Coat) {
        // melting snow fades in steps too small to see, not anew every frame
        let coat = Coat { snow: (coat.snow * 64.0).round() / 64.0, ..coat };
        let whole = around(from, to);
        // a view that shrank a lot (zoomed in) lets go of the large texture
        let inside = |(x0, y0, x1, y1): (usize, usize, usize, usize)| from.0 >= x0 && from.1 >= y0 && to.0 <= x1 && to.1 <= y1 && (x1 - x0) * (y1 - y0) <= 4 * (whole.2 - whole.0) * (whole.3 - whole.1);
        let area = self.baked.as_ref().map(|b| b.area).filter(|a| inside(*a)).unwrap_or(whole);
        // the ring just outside counts too: the edges of fields and paths follow their neighbours
        let tiles = (area.1.saturating_sub(RING)..(area.3 + RING).min(MAP_H)).flat_map(|y| (area.0.saturating_sub(RING)..(area.2 + RING).min(MAP_W)).map(move |x| looks(world.tile(x, y))));
        if self.baked.as_ref().is_some_and(|b| area == b.area && b.coat == coat && tiles.clone().eq(b.tiles.iter().copied())) { return; }
        let tiles: Vec<u8> = tiles.collect();
        let (w, h) = ((area.2 - area.0) * TILE, (area.3 - area.1) * TILE);
        let (tw, th) = (area.2 - area.0 + 2 * RING, area.3 - area.1 + 2 * RING);

        // a dug or planted tile bakes only the few tiles round it; a moved view, a new season or new water bakes it all
        let part = self.baked.as_ref().filter(|b| b.area == area && b.coat == coat).and_then(|b| changed(&b.tiles, &tiles, area)).unwrap_or(area);
        let old = self.baked.take().filter(|b| (b.colours.texture.width(), b.colours.texture.height()) == (w as f32, h as f32));
        let (what, land) = tile_pictures(world, area);
        let palette: Vec<u8> = [coat.base, 3].iter().flat_map(|s| INKS.iter().flat_map(|(_, c)| season_color(*c, *s))).collect();
        let b = match old {
            Some(b) => {
                b.what.update_from_bytes(tw as u32, th as u32, &what);
                b.land.update_from_bytes(tw as u32, th as u32, &land);
                b.palette.update_from_bytes(INKS.len() as u32, 2, &palette);
                Baked { area, coat, tiles, ..b }
            }
            None => {
                let t = || target(w as u32, h as u32);
                Baked { shapes: t(), colours: t(), lay: t(), what: texture(tw, th, &what), land: texture(tw, th, &land), palette: texture(INKS.len(), 2, &palette), area, coat, tiles }
            }
        };

        let (cx, top, half, tall) = falls(world.seed);
        for m in [&self.shapes_mat, &self.colours_mat, &self.lay_mat] {
            m.set_uniform("Area", [(area.0 * TILE) as f32, (area.1 * TILE) as f32, w as f32, h as f32]);
            m.set_uniform("Tiles", [area.0 as f32 - RING as f32, area.1 as f32 - RING as f32, tw as f32, th as f32]);
            m.set_uniform("Falls", [cx, top, half, tall]);
            m.set_uniform("Snow", [if coat.base == 3 { 1.0 } else { coat.snow }, 0.0, 0.0, 0.0]);
        }
        self.colours_mat.set_texture("Land", b.land.clone());
        self.colours_mat.set_texture("Palette", b.palette.clone());
        self.lay_mat.set_texture("Shapes", b.shapes.texture.clone());
        self.lay_mat.set_texture("Land", b.land.clone());
        let r = Rect::new(((part.0 - area.0) * TILE) as f32, ((part.1 - area.1) * TILE) as f32, ((part.2 - part.0) * TILE) as f32, ((part.3 - part.1) * TILE) as f32);
        // (drawn as a mesh: the texture coordinates are those of the picture being made, whatever is read)
        let corners = [(r.x, r.y), (r.right(), r.y), (r.right(), r.bottom()), (r.x, r.bottom())].map(|(x, y)| Vertex::new(x, y, 0.0, x / w as f32, y / h as f32, WHITE));
        let pass = |to: &RenderTarget, from: &Texture2D, mat: &Material| {
            set_camera(&over(to));
            gl_use_material(mat);
            draw_mesh(&Mesh { vertices: corners.to_vec(), indices: vec![0, 1, 2, 0, 2, 3], texture: Some(from.clone()) });
            gl_use_default_material();
        };
        pass(&b.shapes, &b.what, &self.shapes_mat);
        pass(&b.colours, &b.shapes.texture, &self.colours_mat);
        // flowers, beds and small details over it
        for y in part.1..part.3 {
            for x in part.0..part.2 { draw_things(art, world, (x, y), ((x - area.0) * TILE, (y - area.1) * TILE), coat); }
        }
        pass(&b.lay, &b.colours.texture, &self.lay_mat);
        set_default_camera();
        self.baked = Some(b);
    }

    /// Lays the baked ground on the view: `cam` its top-left and `ts` a tile, in screen pixels.
    pub(crate) fn draw(&self, cam: (f32, f32), ts: f32) {
        if let Some(b) = &self.baked { b.cover(&b.colours.texture, cam, ts); }
    }

    /// The same for the picture of how it lies (`LAY`), with whatever material is in use.
    pub(crate) fn draw_lay(&self, cam: (f32, f32), ts: f32) {
        if let Some(b) = &self.baked { b.cover(&b.lay.texture, cam, ts); }
    }

    /// Is there water within `reach` tiles below a thing that stands on the row `y` from `x0` to `x1` (in tiles)?
    pub(crate) fn wet_below(&self, x0: f32, x1: f32, y: f32, reach: f32) -> bool {
        let Some(b) = &self.baked else { return false };
        let (ox, oy) = (b.area.0.saturating_sub(RING), b.area.1.saturating_sub(RING));
        let wide = (b.area.2 + RING).min(MAP_W) - ox;
        let (x0, x1) = ((x0 + 0.1).max(0.0) as usize, (x1 - 0.1).max(0.0) as usize);
        (y.max(0.0) as usize..=(y + reach).max(0.0) as usize).any(|y| (x0..=x1).any(|x| {
            x >= ox && y >= oy && x - ox < wide && b.tiles.get((y - oy) * wide + x - ox) == Some(&looks(Tile::Pond))
        }))
    }

    /// The picture of how the ground lies and the part of the map it covers, in map pixels (x, y, w, h).
    pub(crate) fn lay(&self) -> Option<(Texture2D, [f32; 4])> {
        let b = self.baked.as_ref()?;
        let t = &b.lay.texture;
        Some((t.clone(), [(b.area.0 * TILE) as f32, (b.area.1 * TILE) as f32, t.width(), t.height()]))
    }
}

/// The part of `area` (in tiles) that looks different between two bakes of it, with the tiles its shapes reach into.
/// None if water came or went: how far the shore is changes all the way across it.
fn changed(old: &[u8], new: &[u8], area: (usize, usize, usize, usize)) -> Option<(usize, usize, usize, usize)> {
    let (ox, oy) = (area.0.saturating_sub(RING), area.1.saturating_sub(RING));
    let wide = (area.2 + RING).min(MAP_W) - ox;
    let wet = looks(Tile::Pond);
    let mut b = (usize::MAX, usize::MAX, 0, 0);
    for (i, _) in old.iter().zip(new).enumerate().filter(|(_, (a, b))| a != b) {
        if old[i] == wet || new[i] == wet { return None; }
        let (x, y) = (ox + i % wide, oy + i / wide);
        b = (b.0.min(x), b.1.min(y), b.2.max(x + 1), b.3.max(y + 1));
    }
    let b = (b.0.saturating_sub(RING).max(area.0), b.1.saturating_sub(RING).max(area.1), (b.2 + RING).min(area.2), (b.3 + RING).min(area.3));
    (b.0 < b.2 && b.1 < b.3).then_some(b)
}

impl Baked {
    fn cover(&self, t: &Texture2D, cam: (f32, f32), ts: f32) {
        let (x0, y0, x1, y1) = self.area;
        draw_texture_ex(t, x0 as f32 * ts - cam.0, y0 as f32 * ts - cam.1, WHITE,
            DrawTextureParams { dest_size: Some(vec2((x1 - x0) as f32 * ts, (y1 - y0) as f32 * ts)), ..Default::default() });
    }
}

/// A camera over the whole of a target, one unit per pixel.
fn over(t: &RenderTarget) -> Camera2D {
    let (w, h) = (t.texture.width(), t.texture.height());
    Camera2D { target: vec2(w / 2.0, h / 2.0), zoom: vec2(2.0 / w, 2.0 / h), render_target: Some(t.clone()), ..Default::default() }
}

/// The ledge at the falls in map pixels: its middle, top, half width and height.
pub(crate) fn falls(seed: u32) -> (f32, f32, f32, f32) {
    let t = TILE as f32;
    (terrain::river_x(terrain::FALLS_Y, seed) * t, terrain::FALLS_Y as f32 * t, terrain::FALLS_HALF * t, terrain::FALLS_H as f32 * t)
}

/// What lies where, one pixel per tile of the area and the ring round it. First: water, dug soil, path, distance from
/// land. Second: how wooded, how stony, how lush (each 0.5 at the point where it begins to show), river or still water.
fn tile_pictures(world: &World, (x0, y0, x1, y1): (usize, usize, usize, usize)) -> (Vec<u8>, Vec<u8>) {
    let seed = world.seed;
    // beyond the map's edge everything goes on as it was
    let on = |x: i32, y: i32| (x.clamp(0, MAP_W as i32 - 1) as usize, y.clamp(0, MAP_H as i32 - 1) as usize);
    let water = |x: i32, y: i32| { let (x, y) = on(x, y); world.tile(x, y) == Tile::Pond || is_bridge(world, x, y) };
    let f = terrain::TOBIAS_FIELD;
    let tobias = |x: usize, y: usize| world.layout >= 3 && x >= f.0 && x < f.0 + f.2 && y >= f.1 && y < f.1 + f.3;
    let b = terrain::beds(seed);
    let plot = |x: usize, y: usize| world.story.on && x >= b.0 && x < b.0 + b.2 && y >= b.1 && y < b.1 + b.3;
    let r = RING as i32;
    let (mut what, mut land) = (Vec::new(), Vec::new());
    for y in y0 as i32 - r..y1 as i32 + r {
        for x in x0 as i32 - r..x1 as i32 + r {
            let wet = water(x, y);
            let deep = if wet { out_from_land(&water, x, y) } else { 0.0 };
            let (x, y) = on(x, y);
            let t = world.tile(x, y);
            let yes = |b: bool| if b { 255 } else { 0 };
            what.extend([yes(wet), yes(matches!(t, Tile::Soil | Tile::Crop { .. } | Tile::Garden) || tobias(x, y) || plot(x, y)), yes(t == Tile::Path && !wet), byte(deep)]);
            let flows = (x as f32 + 0.5 - terrain::river_x(y, seed)).abs() < 3.5;
            land.extend([byte((terrain::forest(x, y, seed) - 0.62) * 2.5 + 0.5), byte((terrain::stony(x, y, seed) - 0.62) * 2.5 + 0.5), byte(terrain::shade(x, y, seed)), yes(flows)]);
        }
    }
    (what, land)
}

/// What lies on a tile of ground: a flower, a garden bed's plants, or now and then a small detail.
fn draw_things(art: &art::Art, world: &World, (x, y): (usize, usize), at: (usize, usize), coat: Coat) {
    let (t, seed) = (world.tile(x, y), world.seed);
    let th = terrain::tile_hash(x, y, seed);
    let draw = |i: usize| {
        let params = DrawTextureParams { source: Some(art.rects[i]), ..Default::default() };
        draw_texture_ex(&art.atlas[coat.base], at.0 as f32, at.1 as f32, WHITE, params.clone());
        if coat.snow > 0.0 { draw_texture_ex(&art.atlas[3], at.0 as f32, at.1 as f32, Color::new(1.0, 1.0, 1.0, coat.snow), params); }
    };
    let b = terrain::beds(seed);
    let plot = t == Tile::Wall && world.story.on && x >= b.0 && x < b.0 + b.2 && y >= b.1 && y < b.1 + b.3;
    match if plot { Tile::Garden } else { t } {
        // nothing blooms in the snow: brown stalks and seed heads stand till spring
        Tile::Flower if coat.winter => draw(S_LIFE + sprites_life::WINTER_FLOWER),
        Tile::Garden if coat.winter => draw(S_LIFE + sprites_life::WINTER_BED),
        Tile::Flower => draw(S_FLOWERS + (th >> 4) as usize % 2),
        Tile::Garden => draw(S_GARDEN),
        Tile::Grass if th.is_multiple_of(7) => {
            let d = (th >> 8) as usize % DETAILS;
            if match d { 0 | 2 | 5 => !coat.winter, 4 => !coat.winter && terrain::forest(x, y, seed) > 0.62, _ => true } { draw(S_DETAIL + d); }
        }
        _ => {}
    }
}

/// The coat of the season: the winter art is laid over the season's as snow settles (see main.rs).
pub(crate) fn coat(world: &World) -> Coat {
    let winter = world.season() == Season::Winter;
    let bare = if winter { 2 } else { world.season() as usize };
    let (base, snow) = if world.snow >= 0.999 { (3, 0.0) } else { (bare, world.snow) };
    Coat { base, snow, winter }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim;

    #[test]
    fn the_baked_area_reaches_past_the_view_but_not_off_the_map() {
        assert_eq!(around((50, 40), (60, 50)), (50 - MARGIN, 40 - MARGIN, 60 + MARGIN, 50 + MARGIN));
        assert_eq!(around((0, 2), (MAP_W, MAP_H - 1)), (0, 0, MAP_W, MAP_H));
    }

    #[test]
    fn a_growing_crop_does_not_bake_the_ground_again_but_a_dug_tile_does() {
        let crop = |growth| Tile::Crop { growth, kind: sim::CropKind::Potato };
        assert_eq!(looks(crop(0.1)), looks(crop(1.9)));
        assert_eq!(looks(crop(0.1)), looks(Tile::Soil));
        assert_ne!(looks(Tile::Grass), looks(Tile::Soil));
        // a felled tree uncovers grass, which may carry a detail
        assert_ne!(looks(Tile::Tree), looks(Tile::Grass));
    }

    /// The pictures the shaders grow the ground from say what the map says, and water is deepest far from land.
    #[test]
    fn the_tile_pictures_follow_the_map() {
        let world = World::new(7);
        let area = (sim::HOUSE.0 - 20, sim::HOUSE.1 - 5, sim::HOUSE.0 + 10, sim::HOUSE.1 + 15);
        let (what, land) = tile_pictures(&world, area);
        let wide = area.2 - area.0 + 2 * RING;
        assert_eq!((what.len(), land.len()), (wide * (area.3 - area.1 + 2 * RING) * 4, what.len()));
        let at = |x: usize, y: usize| { let i = ((y + RING - area.1) * wide + x + RING - area.0) * 4; &what[i..i + 4] };
        for y in area.1..area.3 { for x in area.0..area.2 {
            assert_eq!(at(x, y)[0] == 255, world.tile(x, y) == Tile::Pond || is_bridge(&world, x, y), "{x},{y}");
            assert_eq!(at(x, y)[3] > 0, at(x, y)[0] == 255, "only water is deep");
        } }
        let p = sim::POND;
        assert!(at(p.0 + 3, p.1 + 2)[3] > at(p.0 + 3, p.1 + p.3 - 1)[3], "the middle of the pond is the deepest");
    }

    #[test]
    fn a_dug_tile_bakes_only_the_tiles_round_it() {
        let area = (40, 30, 60, 50);
        let wide = 20 + 2 * RING;
        let old = vec![looks(Tile::Grass); wide * wide];
        let at = |x: usize, y: usize| (y + RING - area.1) * wide + x + RING - area.0;
        let mut new = old.clone();
        new[at(50, 40)] = looks(Tile::Soil);
        assert_eq!(changed(&old, &new, area), Some((50 - RING, 40 - RING, 51 + RING, 41 + RING)));
        new[at(40, 30)] = looks(Tile::Soil);
        assert_eq!(changed(&old, &new, area), Some((40, 30, 51 + RING, 41 + RING)), "it stays inside the baked area");
        new[at(45, 35)] = looks(Tile::Pond);
        assert_eq!(changed(&old, &new, area), None, "new water bakes everything");
    }

    #[test]
    fn every_ink_is_in_the_palette() {
        for (name, c) in INKS { assert_eq!(season_color(c, 1)[3], 255, "{name}"); }
    }
}
