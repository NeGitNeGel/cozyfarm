# Cozy Farm

Rust + macroquad pixel-art colony sim. One farmer, fully AI-driven; the player only watches.

## Layout
- `src/sim/`: all gameplay, pure logic, no macroquad. `mod.rs` world/types/day cycle, `ai.rs` decide(),
  `actions.rs` perform(), `diary.rs` report + diary, `save.rs` (append new state as an extension field; old saves
  must load), `terrain.rs` the generated map, `village.rs` who lives where and everyone's day (nothing saved, no effect on the farm), `tests/` headless tests split by topic (`tests/mod.rs` lists them).
- `src/main.rs`: rendering and input only (speed keys, HUD buttons). No gameplay rules here. The `main()` loop
  draws the frame; render helpers live in `src/render/` (`sheet` atlas indices, `light`, `critters`, `villagers`,
  `fishing`, `camera`).
  `src/hud.rs` layout, top chips, bottom bar and menu, `src/pages.rs` what the character sheets, farm book and
  diary say, `src/ui.rs` colours, panels and scrolling pages, `src/font.rs` pixel-font text.
- Sprites: `src/sprites.rs` (palette, 16x16 char grids), `sprites_gen.rs` (code-made rocks/details, sway), `sprites_tree.rs`
  (trees), `sprites_crop.rs` (crops), `sprites_bld.rs` (buildings), `sprites_folk.rs` (people), `sprites_animal.rs` (animals), `sprites_life.rs` (tools, village, icons), `src/art.rs` (season atlases).
- `src/platform.rs`: desktop vs web vs Android (save, start options `COZY_*` env / `?seed=&day=...`, logging).
  `web/`: web shell. `tools/`: analyzer, web server, screenshots, `tools/android/` test package (`docs/android.md`).
- `ROADMAP.md`: open work only. Finished items live in `docs/roadmap-archive.md` (read it only when you need history).
- Detail for render and telemetry work loads from `.claude/rules/` when you open those files.
- Autonomous agents: `docs/agents/decision-guide.md` (how to decide, Leo's standing decisions, what needs Leo),
  `docs/agents/decisions.md` (log), `.claude/agents/` (researcher, decider, builder, reviewer), skill `weekly-cycle`.
- Anything that changes how the game looks: skill `game-designer` (design and logic rules, facts table, two reviews, gate).

## Rules
- Story: gusts (the viewer's wind) never gate a main scene or story progress. A game with no gusts at all must
  play every scene to the finale (test `the_story_plays_on_with_no_wind_at_all`). A gust may only make a scene a
  little earlier, change where it starts or its tone, or open a small side detail; every script moment that a
  gust "triggers" has a no-gust fallback (see `src/sim/story/wind.rs`). No `Cond` reads gust or trust state.
- Keep the binary small: no new crates unless essential. Generated PNG atlases (sprites, height and normal maps) are
  allowed; no other image or audio asset files. The engine stays macroquad.
- Every gameplay change needs a headless test (`cargo test --release -q`). The 10-day survival test must stay
  green: the farmer never faints in normal conditions.
- Time: `TIME_SCALE` (sim seconds per real second at 1x; main.rs multiplies it in), `WALK_SPEED` in sim seconds,
  `WORK_PACE` on every job time. Render animations use main.rs's own clock `vt`, not `world.time`.
- Random events and wandering stay in `HOME` (the old 48x28 area). Wild rocks/trees/flowers there stop at
  `WILD_CAP` (mod.rs); any new spawner needs a cap too (`fade_wild` trims excess).
- All game text is plain English (ASCII), drawn in the pixel font `sprites::FONT` (printable ASCII; it also keeps
  ç ğ ı ö ş ü Ç Ğ İ Ö Ş Ü so Turkish lines in old saves still draw; anything else shows `?`, test
  `hud_text_uses_only_letters_the_pixel_font_has`).
- `.cargo/config.toml` and `linklibs/` are Windows-GNU link fixes; do not remove.

## Working within a token budget
- Run tests as `cargo test --release -q`; for the one test you are debugging use
  `cargo test --release -q <name> -- --nocapture`.
- `src/main.rs` (~1,700 lines, mostly the `main()` loop) and `src/sim/mod.rs` are large: find the spot with `grep -n`, then read that
  range, not the whole file. Add a new test to the `src/sim/tests/` file for its topic.
- In `ROADMAP.md`, read the open items; don't load the archive unless the task is about past work.
- Pipe long command output through `tail`/`grep`; never print whole logs or CSVs.

## Commands
- `cargo test --release -q`
- `cargo build --release`
- `cargo clippy --release --all-targets -- -D warnings`

# Compact instructions
When compacting, keep: the task, files changed, test results, open decisions. Drop file contents already applied.
