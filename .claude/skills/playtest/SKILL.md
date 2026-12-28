---
name: playtest
description: Check a Cozy Farm change the way Leo sees it - headless tests, long-run telemetry, phone screenshots.
---
# Playtest
1. `cargo test --release -q`, then clippy native and `--target wasm32-unknown-unknown` with `-D warnings`.
2. Long run when balance or story timing changed, on seeds 7, 1 and 42:
   `COZY_SEED=7 COZY_DAYS=230 cargo test --release -q export_headless -- --ignored`, then
   `python3 tools/analyze.py logs/headless_days.csv logs/headless_events.log`. No faints; compare harvest per
   day and `min_food` with the same run on main.
3. Look at it: `cargo build --release --target wasm32-unknown-unknown`, start `python3 tools/serve_web.py 8781`
   (it copies files at start: restart it after every build), then
   `SHOT_DIR=/tmp node tools/shot_phone.js "name|seed=7&quiet=1&day=118&phase=30&speed=4&weather=0"`.
   `day` jumps the sim there, `look=N` points the camera at tour stop N.
   A change to the look: `node tools/shot_look.js /tmp/look` takes seasons, hours, places and phone sizes in one go; then
   follow the `game-designer` skill (two separate reviews and its gate).
4. Look for: speakers on screen beside their bubbles, nothing drawn on water or on top of a building, season
   art that matches the date (bare trees in winter), buttons clear of the text.
