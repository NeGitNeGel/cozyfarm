# Cozy Farm

Rust + macroquad pixel-art colony sim. One farmer, fully AI-driven; the player only watches.

## Layout
- `src/sim.rs`: world, agent, utility AI. Pure logic, no macroquad. All gameplay goes here.
- `src/sprites.rs`: palette + 16x16 sprites as char grids. Every row must be exactly 16 chars.
- `src/main.rs`: rendering, HUD, input (speed only). No gameplay rules here.
- `ROADMAP.md`: ordered work list.

## Rules
- Keep the binary small: no new crates unless essential; no image/audio asset files.
- Every gameplay change needs a headless test in `sim.rs` (`cargo test --release`).
  The 10-day survival test must stay green: farmer never faints in normal conditions.
- HUD text is ASCII only (default font has no Turkish glyphs); UI language is Turkish without diacritics.
- `.cargo/config.toml` and `linklibs/` are Windows-GNU link fixes; do not remove.

## Telemetry (feedback loop)
- The game writes `logs/days.csv` (one row per in-game day), `logs/events.log` and a noon
  screenshot per day in `logs/shots/` (last 14 kept). `logs/` is git-ignored.
- `cargo test --release export_headless -- --ignored` simulates 60 days without a window
  (`COZY_SEED=n` to vary) and writes `logs/headless_days.csv` / `headless_events.log`.
- `python tools/analyze.py [csv] [log]` prints time use, per-season stats and flagged problems.
  Run it before and after a balance change and compare.

## Commands
- `cargo test --release -- --nocapture`
- `cargo build --release`
