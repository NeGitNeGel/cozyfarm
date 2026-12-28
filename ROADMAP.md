# Cozy Farm Roadmap

A self-driven farmer lives alone; the player only watches. Pick the first open item that isn't waiting on Leo,
finish it fully (code + tests), then delete it here and add a one-line result under "Recent results" in
`docs/roadmap-archive.md` (the full history of finished work lives there).

## Vision
- Tiny, system-friendly: single binary, art as text grids in `src/sprites*.rs`; generated PNG atlases are allowed.
- Utility AI in `src/sim/` makes every decision; rendering in `src/main.rs` only draws.
- Cozy 16x16 pixel art, one shared palette. The map grows roughly weekly (Leo, 2026-12-10).

## Open
- [ ] Wren's story, Year 1, 16 parts ([plan](https://claude.ai/artifact/TcQhkBfBmXWemGkQVoPvgb)): parts 1-2 and the dialogue fix merged (PRs 27-29); part 3, the Windmere map, merged (PR 30); part 4, Tobias, merged (PR 31); part 5, the village cast and rumor board, merged (PR 32); fix before part 6 (walking routes round water, every character's own look) merged (PR 33); part 6, Biscuit's bond and the Atlas pages, merged (PR 34); part 7, the wind's gusts, merged (PR 35); part 8, Marisol and the Five Gears, merged (PR 36); part 9, the bottle, the bridge, the storm night and Kite Day, merged (PR 37); part 10, Wake the Whistler and Bread Day (scenes 24, 49-52, 25-27; the first flour raises the Breath to 2, three gusts a day), in review
- [ ] Weekly map update (recurring, `weekly-cycle` skill): grow the map or add a place/thing each week
- [ ] Look review (2026-12-28, `game-designer` skill), small things left: Wren tends the greenhouse at its corner, not its
  door (`Building::Greenhouse.site()`, a sim change); the pond mirrors the greenhouse with a hard edge, also in ice; ripe
  wheat ends in a straight edge; an off-screen bubble can hide under the top chips; pumpkins are
  picked in midsummer (a balance choice for autumn ones); the snowman has no outline and melts into the snow around it; Wren may choose fishing on solid ice;
  the festival bunting crosses doors and signs; the pond's dock, the rumor board and the quilt frame have no outline; faint level
  lines cross the picture at some zooms; a bubble at the screen's edge does not say whose it is
- [ ] The Thorne side (2026-12-28 logic review): Agnes's bank lies on Millbrook's side of the river with open ground between, so the
  story's boat and bridge are not needed to get there. Needs a barrier (a side stream or a ledge) on every seed and in old saves
- [ ] Village life, later: more tasks than a tool in the hand (washing, carrying), evenings at the Kettle
- [ ] Crow-lesson memory so the farmer prioritises the scarecrow after a loss

## Waiting on Leo
- [ ] Anonymous daily telemetry rows (consent card, `FEEDBACK` in web/index.html): stays off until Leo wants it
  and gives a form field (entry.NNN) for it; the 1.6 feedback button does not need it

## Parked
- [ ] 5.3 Tuning struct: keep consts until balance values must change without a rebuild

## Tried and reverted (don't repeat without a new idea)
Fishing used to be the only late-game filler: lowering it just moved time to wandering. Since PR 18 the mill, the
second field and evening carving are the productive sinks (late fish share of awake time 1-3%). Full numbers are in the archive.
- Ice fishing (slower winter casts): fish share went up
- Pond stock (10 fish a day): gain too small for a save-format change
- Fish cap 6 -> 4, or 6 -> 2 while garden work waits: fish down, wander up 4-9%
- Cellar (fish/apples keep longer): fishing 30 -> 24% but wander 3 -> 7%; needs a use for stored fish first
- Drought without a well: no effect (the well is built before summer)
- Garden/sapling priority 0.1 -> 0.25: wander up for ~1% less fishing
- Wind chime as 7th coin goal: fish still ~35% late, garden slower, new analyzer finding
