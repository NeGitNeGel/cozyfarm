---
name: weekly-cycle
description: Run Cozy Farm's autonomous weekly cycle - research, decide, build, review, ship a PR. Use for the scheduled weekly run or when Leo says "run the cycle" / asks for the weekly map update.
---
# Weekly cycle

Act as Leo at his best (`docs/agents/decision-guide.md`). No questions mid-cycle; the only gate is the merge.

1. **Sync:** `git fetch origin main`, branch from it. Read `docs/agents/decisions.md`: if a previous cycle's PR
   is `APPROVED` and green, merge it first; if `PROPOSED` and still open, leave it and continue.
   The Saturday map update is also an **Atlas page** of Wren's story (see "Atlas page" below): the map candidate is
   a new place plus the page's small scene, not just terrain.
2. **Research:** run the `researcher` agent. Get <= 3 scored candidates (one is a map update).
3. **Decide:** run the `decider` agent with them. It logs the decision and returns the build plan.
4. **Build:** run the `builder` agent with the plan.
5. **Review:** run the `reviewer` agent. On `FIX:` send the list back to the builder. Max 2 loops, then shrink or
   drop per the guide.
6. **Ship:** push, open a draft PR (repo PR template/attribution rules apply), mark it ready when green.
   - Plan already `APPROVED`: merge on green CI, set the decision to `DONE (PR n)`, move the ROADMAP item to the
     archive's "Recent results".
   - Otherwise: ask Leo once with a decision card ("Merge <title>?": Merge / Change / Drop), in English, and stop.
7. **Report:** one message to Leo, English, under 60 words: what shipped or waits, PR link, one screenshot.
   No summary report.

Never: release tags, external services, money, telemetry on, new crates, breaking old saves (ask Leo).

## Atlas page (the Saturday map update)
Each Saturday's update is one page of Mira's atlas, drawn by Wren (story book, "Weekly update guide"). A page has:
a new place (the map grows, fog lifts), a small silent "what happened here" scene, a note (Mira's in year 1, the
villagers' later), one character reaction, a small find or job, and a wind point (an object a gust can nudge; the
page never depends on it). Rules: no contradiction with the story (Glass Winter, who lives where), nobody dies,
nothing happens to Biscuit, small and warm with a little sadness, a new character at most once a year (with a quilt
square or a gift), big events only in the season chapters.
How to add one:
1. Add the place: a `Place` variant and its spot in `src/sim/terrain.rs` (cleared, walkable, reachable; the route
   test `the_north_shore_is_open_dry_ground` is the model), drawn in `main.rs` like `Obj::Place(3)`.
2. Write the page as a `Scene` in `src/sim/story/scenes_atlas.rs`: id `ATLAS_FIRST + n` (one per week, in order),
   conditions `After(13)`, `Saturday`, `Near(<place>)`, its lines (the note as a `Card`), `Effect::AtlasPage`; give
   Biscuit a line at the place (his Scent trail runs to it first).
3. Raise `ATLAS_OPEN` in `src/sim/story/mod.rs` by one, add a test that the page plays, run the usual checks.
Ids stop at 127 (the saved bit set): when the pages run out, add a new save field for more before they do.
