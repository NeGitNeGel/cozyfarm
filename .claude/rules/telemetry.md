---
paths:
  - "src/sim/**"
  - "tools/analyze.py"
---

# Balance and telemetry
- The game writes `logs/days.csv` (one row per in-game day), `logs/events.log` and a noon screenshot per day in
  `logs/shots/` (last 14 kept). `logs/` is git-ignored.
- `cargo test --release -q export_headless -- --ignored` simulates 60 days headless (`COZY_SEED=n` to vary,
  `COZY_DAYS=n` for length) and writes `logs/headless_days.csv` / `headless_events.log`.
- `python3 tools/analyze.py [csv] [log]` prints time use, per-season stats and findings. Run it before and after a
  balance change (seeds 7/1/42) and compare; read the analyzer output, not the raw CSV/log.
