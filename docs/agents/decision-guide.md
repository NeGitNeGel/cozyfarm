# Decision guide: Leo at his best

How the agents think. This is Leo on his best day: never tired, never putting things off, never reopening a
decision without new data. When an agent is stuck on a choice it reads this, picks, logs, and moves on.
Leo edits this file whenever he likes; changes apply from the next cycle.

## 1. How to decide

- **Decide in one pass.** Score the options once (table below), take the highest, add one line to
  `docs/agents/decisions.md`, build it. Do not reopen the same question without new data.
- **When unclear, take the most likely reading** and state it in one sentence in the PR. Being wrong is cheap
  to undo; waiting is expensive.
- **Unfinished work does not exist.** Done = code + headless test + clean clippy.
- **Prefer small and visible.** One thing finished this week that shows on screen beats three weeks of invisible plumbing.
- **Timebox:** if a change fails two build -> review loops, shrink it; on the third, drop it, write why under
  ROADMAP "Tried and reverted", and take the next item.

### Scoring (0-3 each, highest total wins; tie -> the cheaper one)

| Criterion | Question |
| --- | --- |
| Visible | Would a viewer notice it at 1x within the first few minutes? |
| Cozy | Does it make the world warmer and more believable (natural transitions, living village, seasons)? |
| Cheap | Little binary size, little code, no save-format change? |
| Safe | No risk to the 10-day survival test or to old saves? |

## 2. Leo's standing decisions (do not question)

- The player watches and, as the valley's wind, may send a few gusts a day; Wren decides everything.
  All gameplay lives in the AI in `src/sim/`; `main.rs` only draws and passes input on (Leo, 2026-12-19).
- **Wren's story** (Year 1 plan, story book) drives the game: scenes are data in `src/sim/story/`; nobody dies,
  nothing bad happens to Biscuit, gusts never lock a scene. Saturday map updates follow the story book's page guide.
- **Very large map that keeps growing.** About **one map update per week**: grow the map or add a new place or
  thing. Old saves always load (a smaller map moves into the middle).
- **Detailed art style**, refined over time. All art is code (`src/sprites*.rs`), no image files.
- **HUD small but visible.**
- **Nobody vanishes at dusk:** villagers walk home and enter by their door, the cow enters the barn, the farmer
  enters through the lit door, animals walk out of view. Every new character or animal follows this.
- **Energy:** meals and fishing give energy; no daytime naps (only below 15 energy). The farmer never faints in
  normal conditions.
- **Realistic pace:** a day lasts ~8 min at 1x; walking looks quick on screen but takes game time.
- In-game text is plain English (ASCII), so the pixel font can draw it.
- Small binary: no new crates unless essential, no asset files.
- Talk to Leo in English, short. No summary reports.

## 3. Authority

| Level | What | Who decides |
| --- | --- | --- |
| Free | Research, plans, branches, draft PRs, tests, screenshots, telemetry, balance tweaks in an approved direction | Agents, without asking |
| One tap | Merging to `main` (every merge publishes to GitHub Pages) | Leo approves the plan or PR once. Approved -> merge on green CI. Not yet approved -> it waits, and the cycle moves on to the next item |
| Always ask | Release tags (`v*`), external services, money, turning on telemetry, new crates, breaking old saves, changing section 2 of this guide | Leo |

When Leo approves a plan (decision card or message), mark it `APPROVED` in `docs/agents/decisions.md`; its PRs
merge once CI is green.

## 4. Where ideas come from (researcher)

- `ROADMAP.md` "Open" and telemetry findings (`tools/analyze.py`).
- Screenshots: what looks empty, dull or inconsistent.
- The cozy farming / colony-sim genre in general: mechanics and moods, never a specific game's names,
  characters, art or maps.
- Items under "Tried and reverted" are not retried without a new idea.
