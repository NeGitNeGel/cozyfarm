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
  (`walk_clock`); `Fishing` (render/fishing.rs) times cast / wait / reel-in / catch in real seconds (`sprites_life::fishing_pose`).
- `terrain.rs`: regions, river, road; looks-only helpers `ground()` / `tree_kind()` for the renderer.
- The map grows with updates: bump `MAP_W`/`MAP_H`; everything is placed relative to `HOUSE` (map centre) and the
  generator works in house-relative coordinates, so a seed keeps its land. `save.rs` stores map size + house and
  moves a smaller saved map into the middle of the new one.
- Sprites: every row exactly 16 chars (taller allowed: trees are 16x28/32). `SEASON_PALETTE` recolours grass/leaf
  chars. `sprites_gen.rs` makes ground tiles, trees, rocks, details, cobbles; `sway()` makes wind frames: the crown
  leans, the trunk stays (never shift a whole tree picture).
- `sprites_bld.rs`: buildings at full size (house per level, barn, greenhouse, coop, windmill, market, well, lantern).
  A building stands on `Building::footprint()` tiles with its site bottom-left (house: 3x2 round `HOUSE`, the door);
  other footprint tiles are `Tile::Wall` (blocks fields and spawns, draws nothing).
- `sprites_life.rs`: farmer from behind, tools, extra crop stages, wild animals, villagers, village houses, signpost,
  HUD icons. Animals (`Critter`) and villagers are render-only state (render/critters.rs, villagers.rs), never in the sim.
- `art.rs`: one shelf-packed atlas per season (sprites any whole number of tiles wide) plus the edge-tile atlas
  (autotiled borders of water, fields, paths, ice).
- Lighting (render/light.rs): the world is drawn into a small picture, one pixel per sprite pixel (`Lighting::begin`; the
  code still draws in screen coordinates, so keep lines at least `scale` wide or they vanish). What stands up is noted as
  `Mark`s while it is drawn (`standing` in main.rs); `draw_plan` turns them into a second picture: shadows (each sprite's
  outline laid on the ground along `Sky::cast`), which way pixels face (`Art::relief`, made at startup), and what glows.
  One shader pass (`LIGHT`) joins them with `sky()` (sun and shade colour per time of day), `Light`s and drifting cloud
  shadows. Drawn after `lighting.finish`: only things that should ignore the light (stars, fireflies, HUD).
  Words on signs wait in `font::hold_signs` and are drawn at full size after the light.
- The still ground (grass, fields, paths, flowers, details) is baked into a texture (render/ground.rs) and baked again only
  when a tile's looks, the season's art or the view changes. A new thing that lies still on the ground belongs in its
  `draw_tile`; one that grows, moves or sits on water is drawn live. Soft shadows on the ground use `contact` (the disc in
  the sprite atlas): switching texture between sprites costs a draw call each time.
- Same shader pass, full light only: stepped morning mist (`mist()`), contact shade under what stands, the low sun's rim
  (`Sky::rim`), a soft shoulder for bright spots. `HALO` lays a stepped glow round every `Mark::Glow` afterwards.
- The shader has a cheap version (`#define CHEAP`): `LightGuard` switches to it after 3 seconds under 27 fps and stays
  there. `?light=1` cheap, `?light=2` full, `?fps=1` shows frames per second. Screenshots on a slow machine need `light=2`.
  `snow_cover` fades winter art in/out.
- Effects (render-only): `wind_now` drives sway/smoke/sails/rain; reflections pass after the ground; `Obj::Building`
  shows construction; festival stalls/revellers/bunting in the village; camera tour (`tour_points` in render/camera.rs, key C).
  New colours go in `PALETTE` (test `the_palette_stays_disciplined`).
- HUD: the map fills the screen and panels float over it. Everything over the map is laid out and drawn in HUD
  pixels (`hud::scale`, screen / `ui`); `hud::Layout` places it without a window, so `hud::tests` check 13 screen sizes
  for overflow and overlap: add new buttons and panels there. New panel text goes through `ui::Page` (it wraps and
  scrolls). Up/Down or "Hide panels" ease `hud_slide`. Look at `node tools/shot_ui.js "name|390x844|seed=7&day=30|tap 195,365"`.
  Text goes through `draw_text`/`measure_text` in main.rs, which shadow macroquad's (pixel font at any size).
- `web/index.html` overrides miniquad's `sapp_set_fullscreen` so it never throws (iPhone has no Fullscreen API).
- Visual review: `cargo build --release --target wasm32-unknown-unknown && python3 tools/serve_web.py`, then
  `node tools/shots.js` saves 4 seasons x noon/dusk/night/rain, a storm and two phone sizes to
  `logs/shots/review/` and fails on any page error. Look at them before merging visual work.
  Check `stat -c %s target/release/cozyfarm` before and after a render refactor.
