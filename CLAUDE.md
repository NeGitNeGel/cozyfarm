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

## Commands
- `cargo test --release -- --nocapture`
- `cargo build --release`
