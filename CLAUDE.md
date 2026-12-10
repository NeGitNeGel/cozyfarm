# Cozy Farm

Rust + macroquad pixel-art colony sim. One farmer, fully AI-driven; the player only watches.

## Layout
- `src/sim/`: world, agent, utility AI. Pure logic, no macroquad. All gameplay goes here.
  `mod.rs` world/types/day cycle, `ai.rs` decide(), `actions.rs` perform(), `diary.rs` report + diary,
  `save.rs` save/load (append new state as an extension field; old saves must load), `tests.rs` headless tests,
  Time: `TIME_SCALE` (sim seconds per real second at 1x; main.rs multiplies it in), `WALK_SPEED` in sim seconds,
  `WORK_PACE` on every job time. Render animations use main.rs's own clock `vt`, not `world.time`.
  The farmer is drawn between his last two sim positions (`prev_pos`, `acc / SIM_STEP`), legs step on real time
  (`walk_clock`); `Fishing` in main.rs times cast / wait / reel-in / catch in real seconds (poses `sprites_life::fishing_pose`).
  `terrain.rs` the generated map (regions, river, road; looks-only helpers `ground()` / `tree_kind()` for the renderer).
- The map grows with updates: bump `MAP_W`/`MAP_H`; everything is placed relative to `HOUSE` (map centre) and the
  generator works in house-relative coordinates, so a seed keeps its land. `save.rs` stores map size + house position
  and moves a smaller saved map into the middle of the new one. Random events and wandering stay in `HOME` (the old
  48x28 area) so the farmer's day keeps its balance.
  Wild rocks/trees/flowers in `HOME` stop at `WILD_CAP` (mod.rs); any new spawner needs a cap too (`fade_wild` trims excess).
- `src/sprites.rs`: palette + 16x16 sprites as char grids. Every row must be exactly 16 chars (sprites may be taller:
  trees are 16x28/32). `SEASON_PALETTE` recolours grass and leaf chars per season.
- `src/sprites_gen.rs`: sprites made by code as the same char grids (ground tiles, trees, rocks, ground details, cobbles).
  `sway()` makes wind frames: the crown leans, the trunk stays (never shift a whole tree picture).
- `src/sprites_bld.rs`: buildings drawn by code at full size (house per level, barn, greenhouse, coop, windmill, market,
  well, lantern). A building stands on `Building::footprint()` tiles with its site bottom-left (the house: 3x2 round
  `HOUSE`, the door); the other footprint tiles are `Tile::Wall` (blocks fields and spawns, draws nothing).
- `src/sprites_life.rs`: farmer from behind, tools in hand, extra crop stages, wild animals, villagers, village houses,
  signpost, HUD icons. Animals (`Critter`) and villagers are render-only state in main.rs, never in the sim.
- `src/art.rs`: builds one atlas per season (shelf-packed, sprites any whole number of tiles wide) and the edge-tile atlas (autotiled borders of water, fields, paths, ice).
- Lighting (main.rs): `day_curve` gives the veil colour per time of day; `draw_light_layer` draws it as a vertex-coloured
  mesh thinned around `Light`s (lantern, farmer's lamp, `lit_windows`). `snow_cover` fades the winter art in/out.
- Phase D effects (main.rs, render-only): `wind_now` drives sway/smoke/sails/rain; reflections pass after the ground;
  `Obj::Building` shows construction while the farmer builds; festival stalls/revellers/bunting in the village;
  camera tour (`tour_points`, key C). New colours go in `PALETTE` (test `the_palette_stays_disciplined`).
- `src/main.rs`: world rendering and input (speed only; keys or HUD buttons). No gameplay rules here.
  The top panel collapses: `hud_open` (Up/Down keys or the arrow tab `hud_tab`) eases `hud_slide`; `draw_hud` takes the slide offset.
  `src/hud.rs` the top panel, `src/font.rs` the pixel-font text functions.
- `web/index.html` overrides miniquad's `sapp_set_fullscreen` with a version that never throws (iPhone has no
  Fullscreen API; the old TypeError froze the game).
- `src/platform.rs`: desktop vs web differences: save (file / localStorage), start options
  (`COZY_SEED/DAY/PHASE/WEATHER/SPEED/NEW/QUIET` env vars or `?seed=&day=...` in the URL), file logging.
- `ROADMAP.md`: ordered work list.

## Rules
- Keep the binary small: no new crates unless essential; no image/audio asset files.
- Every gameplay change needs a headless test in `src/sim/tests.rs` (`cargo test --release`).
  The 10-day survival test must stay green: farmer never faints in normal conditions.
- HUD text: proper Turkish is fine. The HUD draws with the pixel font `sprites::FONT` (printable ASCII + ç ğ ı ö ş ü Ç Ğ İ Ö Ş Ü);
  any other character shows as `?` (test: `hud_text_uses_only_letters_the_pixel_font_has`). Lower-case with `sim::lower_tr`, not `to_lowercase`.
- `.cargo/config.toml` and `linklibs/` are Windows-GNU link fixes; do not remove.

## Telemetry (feedback loop)
- The game writes `logs/days.csv` (one row per in-game day), `logs/events.log` and a noon
  screenshot per day in `logs/shots/` (last 14 kept). `logs/` is git-ignored.
- `cargo test --release export_headless -- --ignored` simulates 60 days without a window
  (`COZY_SEED=n` to vary) and writes `logs/headless_days.csv` / `headless_events.log`.
- `python tools/analyze.py [csv] [log]` prints time use, per-season stats and flagged problems.
  Run it before and after a balance change and compare.

## Visual review
- `cargo build --release --target wasm32-unknown-unknown && python3 tools/serve_web.py` serves the web build.
- `node tools/shots.js` (Playwright) saves screenshots of 4 seasons x noon/dusk/night/rain, a storm and two
  phone sizes to `logs/shots/review/`, and fails on any page error. Look at them before merging visual work.
- Text goes through `draw_text`/`measure_text` in main.rs, which shadow macroquad's and draw the pixel font at any size.

## Commands
- `cargo test --release -- --nocapture`
- `cargo build --release`
