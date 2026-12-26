# Cozy Farm

A pixel-art farm run by a farmer who lives on their own. An AI drives the farmer: it decides what to plant, when to
sleep and what to build. You just watch (and speed up time if you like).

**Play in the browser:** https://negitnegel.github.io/cozyfarm/

## What happens on the farm

- Four seasons (28 days each), rain, snow, storms and heat waves; crows and foxes.
- Carrots, potatoes, chickens, bees, an orchard and a cow in the barn; fishing at the lake.
- Ten buildings, house upgrades, steel tools, a flag, a weather vane, garden ornaments and donations to the village square.
- Village orders, kitchen meals, festivals and a traveling trader.
- Every farmer has two character traits (hardworking, sleepy, angler, gardener, thrifty).
- The farmer writes in their diary every evening (D key); a year summary appears at the end of each year.
- "Decision scores" in the top panel show why the farmer chose the current job.

## Controls

| Key | Action |
| --- | --- |
| 1 / 2 / 3 / 4 | Speed 1x / 4x / 16x / 64x |
| P | Pause / resume |
| D | Diary |
| S | Save now (the game also saves itself every day) |
| F / F11 | Fullscreen |
| ↑ / ↓ (or the arrow on the panel) | Hide / show the top panel |
| + / - or mouse wheel | Zoom in / out |
| C | Camera tour: the camera roams the land (also on its own while the farmer sleeps) |
| Esc | Quit (desktop) |

The buttons under the panel do the same; on a phone a tap is enough.

## Start options

In the address bar on the web, or as environment variables on desktop (like `COZY_SEED=42`):

| Web | Desktop | Meaning |
| --- | --- | --- |
| `?seed=42` | `COZY_SEED` | A new world from this seed (shareable; does not overwrite your save) |
| `?day=20` | `COZY_DAY` | Fast-forward to that day |
| `?phase=50` | `COZY_PHASE` | Time of day, in percent (50 = noon) |
| `?weather=2` | `COZY_WEATHER` | 0 sunny, 1 rain, 2 storm, 3 snow |
| `?speed=16` | `COZY_SPEED` | Starting speed (0 = paused) |
| `?new=1` | `COZY_NEW=1` | Delete the save and start over |
| `?quiet=1` | `COZY_QUIET=1` | Skip the welcome card |
| `?light=1` / `?light=2` | `COZY_LIGHT` | The simple or the full light (left out, the game picks by its speed) |
| `?fps=1` | `COZY_FPS` | Shows frames per second and the light setting |

## Building

Stable Rust is all you need; the only dependency is [macroquad](https://github.com/not-fl3/macroquad).

```sh
cargo run --release                                   # desktop
cargo test --release                                  # headless tests
cargo build --release --target wasm32-unknown-unknown && python3 tools/serve_web.py   # web, http://localhost:8765
```

On Linux, macroquad needs `libx11-dev libxi-dev libgl1-mesa-dev libasound2-dev`.
For Windows-GNU, `.cargo/config.toml` and `linklibs/` fix the linking problem.

## Development

- Game rules live under `src/sim/`; drawing lives in `src/main.rs`, `src/hud.rs` and `src/font.rs`.
  All art is stored as text in `src/sprites*.rs`; there are no image or sound files.
- Before and after a balance change: `COZY_SEED=7 cargo test --release export_headless -- --ignored`
  and `python3 tools/analyze.py` (details in `CLAUDE.md`).
- Visual check: `node tools/shots.js` takes screenshots of all four seasons.
- Open work is in `ROADMAP.md`, release notes in `CHANGELOG.md`.
- Pushing a tag like `v0.2.0` makes GitHub Actions attach Linux, Windows and web packages to a release.
