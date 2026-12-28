---
paths:
  - "src/main.rs"
  - "src/render/**"
  - "src/hud.rs"
  - "src/font.rs"
  - "src/art.rs"
  - "src/sprites*.rs"
  - "src/sim/terrain.rs"
  - "web/**"
  - "tools/shots.js"
  - "tools/serve_web.py"
---

# Render notes
- The farmer is drawn between his last two sim positions (`prev_pos`, `acc / SIM_STEP`); legs step on real time
  (`walk_clock`); `Fishing` (render/fishing.rs) times cast / wait / reel-in / catch in real seconds (an arm pose of `sprites_folk`).
- `terrain.rs`: regions, river, road; looks-only helpers `ground()` / `tree_kind()` for the renderer.
- The map grows with updates: bump `MAP_W`/`MAP_H`; everything is placed relative to `HOUSE` (map centre) and the
  generator works in house-relative coordinates, so a seed keeps its land. `save.rs` stores map size + house and
  moves a smaller saved map into the middle of the new one.
- Sprites: every row a whole number of 16s wide, any height. `SEASON_PALETTE` recolours grass/leaf
  chars. `sprites_gen.rs` makes rocks, details; `sway()` makes wind frames: the crown
  leans, the trunk stays (never shift a whole tree picture).
- `sprites_tree.rs`: trees are 32 px wide on a 16 px tile (`stand` in main.rs centres them, shifts wild ones a few px and thins a
  tree out while Wren is behind it). A crown is a heap of lit clumps (`crown`); leaf colours `! E F M` (oak), `+ -` (birch),
  `< = >` (blossom: pink in spring, crimson in autumn), rim `*`; `&` is bark that snow whitens. Keep 2 px free at the sides for sway.
- `sprites_crop.rs`: a picture per crop kind and stage; ask `crop_pic(kind, growth, lean)` (render/sheet.rs), never an index.
- `COZY_FROM=42 COZY_TO=58 cargo test --release -q dump_sheet -- --ignored` writes those sprites in all four seasons to /tmp/sheet.ppm.
- `sprites_bld.rs`: buildings at full size (house per level, barn, greenhouse, coop, windmill, market, well, lantern).
  Doors are as tall as people (`door()`, tested); `ridge()` gives a building's shadow its gable.
  A building stands on `Building::footprint()` tiles with its site bottom-left (house and cottages: `HOUSE_WIDE` x 2, the door in the middle);
  other footprint tiles are `Tile::Wall` (blocks fields and spawns, draws nothing).
- `sprites_folk.rs`: everyone, tall and slim, 16x28 px (`FOOT` rows above the spot they stand on). A `Look` is a head from the
  front and side, a front, and colours; back, side body, legs, walk and blink are shared. Ask `folk_pic(look, view, frame)` or
  `standing_pic` (render/sheet.rs); `gait` turns steps into frames; Wren at work is `WREN_WORK` + an arm pose, `HAND` says where
  she holds the tool. Clothes may not use season colours (tested). `sprites_animal.rs`: animals, all facing right.
  `cargo test --release -q dump_folk -- --ignored` draws them all to /tmp/folk.ppm.
- `sprites_life.rs`: tools, umbrella, village houses, signpost, HUD icons, winter stalks, cart, boat, washing line, old well. Animals (`Critter`) are render-only
  (render/critters.rs). People other than Wren: `sim/village.rs` says where each should be and what they do, a `Walker`
  (render/villagers.rs) walks them there (`folk_route`), fades them only at a door, and answers a scene's call (`called_to`).
  Who is seen working needs an entry in `sprites_folk::WORKERS`.
- `art.rs`: one shelf-packed atlas per season (sprites any whole number of tiles wide).
- Lighting (render/light.rs): the world is drawn into a small picture, one pixel per sprite pixel (`Lighting::begin`; the
  code still draws in screen coordinates, so keep lines at least `scale` wide or they vanish). What stands up is noted as
  `Mark`s while it is drawn (`standing` in main.rs); `draw_plan` turns them into a second picture: shadows (each sprite's
  outline laid on the ground along `Sky::cast`), which way pixels face (`Art::relief`, made at startup), and what glows.
  One shader pass (`LIGHT`) joins them with `sky()` (sun and shade colour per time of day), `Light`s and drifting cloud
  shadows. Drawn after `lighting.finish`: only things that should ignore the light (stars, fireflies, HUD).
  Words on signs wait in `font::hold_signs` and are drawn at full size after the light.
- The still ground (grass, fields, paths, shores, the ledge at the falls, flowers, details) is baked (render/ground.rs) and
  baked again only when a tile's looks, the season's art or the view changes. The game stays tile by tile, the look does not:
  `tile_pictures` writes what lies where, one pixel per tile, and three shader passes grow it into ragged shapes (`SHAPES`,
  cut at `WET`/`DUG`/`TROD`), colours (`COLOURS`, painted with `INKS` from the palette) and `LAY` (slope for the light pass,
  distance up to the shore, depth). Lying things drawn as sprites go in `draw_things`; what grows or moves is drawn live. Soft
  shadows on the ground use `contact` (the disc in the sprite atlas): switching texture between sprites costs a draw call.
- Water (render/water.rs) is one live quad reading `LAY`: net of light on the bed, foam, rain rings, ice, the falls. It writes a
  low alpha into the small picture (0 water, 0.25 ice); the light pass reads that and lays the `mirror` target on it (every
  `Mark::Stand` near water, upside down below its feet). Keep things drawn over water mostly opaque or faint.
- The falls: `terrain::FALLS_*`, rock is `Tile::Wall`; older saves get them on load (`build_falls`).
- Same shader pass, full light only: stepped morning mist (`mist()`), contact shade under what stands, the low sun's rim
  (`Sky::rim`), a soft shoulder for bright spots. `HALO` lays a stepped glow round every `Mark::Glow` afterwards.
- The shader has a cheap version (`#define CHEAP`): `LightGuard` switches to it after 3 seconds under 27 fps and stays
  there. `?light=1` cheap, `?light=2` full, `?fps=1` shows frames per second. Screenshots on a slow machine need `light=2`.
  `snow_cover` fades winter art in/out.
- Effects (render-only): `wind_now` drives sway/smoke/sails/rain; `Obj::Building`
  shows construction; festival stalls/revellers/bunting in the village; camera tour (`tour_points` in render/camera.rs, key C).
  New colours go in `PALETTE` (test `the_palette_stays_disciplined`).
- HUD: the map fills the screen and panels float over it. Everything over the map is laid out and drawn in HUD
  pixels (`hud::scale`, screen / `ui`); `hud::Layout` places it without a window, so `hud::tests` check 13 screen sizes
  for overflow and overlap: add new buttons and panels there. New panel text goes through `ui::Page` (it wraps and
  scrolls). Up/Down or "Hide panels" ease `hud_slide`. Look at `node tools/shot_ui.js "name|390x844|seed=7&day=30|tap 195,365"`.
  Text goes through `draw_text`/`measure_text` in main.rs, which shadow macroquad's (pixel font at any size).
- `web/index.html` overrides miniquad's `sapp_set_fullscreen` so it never throws (iPhone has no Fullscreen API).
- Visual review: `cargo build --release --target wasm32-unknown-unknown && python3 tools/serve_web.py`, then
  `node tools/shot_look.js <dir>` (the set the `game-designer` skill reviews); `node tools/shots.js` saves 4 seasons x noon/dusk/night/rain, a storm and two phone sizes to
  `logs/shots/review/` and fails on any page error. Look at them before merging visual work.
  Check `stat -c %s target/release/cozyfarm` before and after a render refactor.
