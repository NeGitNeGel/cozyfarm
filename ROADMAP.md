# Cozy Farm Roadmap

A self-driven farmer lives alone; the player only watches. Pick the first open item that isn't waiting on Leo,
finish it fully (code + tests), then delete it here and add a one-line result under "Recent results" in
`docs/roadmap-archive.md` (the full history of finished work lives there).

## Vision
- Tiny, system-friendly: single binary, all art as text grids in `src/sprites*.rs`, no asset files.
- Utility AI in `src/sim/` makes every decision; rendering in `src/main.rs` only draws.
- Cozy 16x16 pixel art, one shared palette. The map grows roughly weekly (Leo, 2026-12-10).

## Open
- [ ] 2.4 Wheat + flour at the windmill; 2.5 autumn pumpkins; 2.8 evening crafts
- [ ] Second field as a long goal (wander still ~10% in older runs); crow-lesson memory so the farmer
      prioritises the scarecrow after a loss

## Waiting on Leo
- [ ] 1.6 Feedback form: needs a Google Form (FORM_URL / ENTRY in web/index.html)

## Parked
- [ ] 5.3 Tuning struct: keep consts until balance values must change without a rebuild

## Tried and reverted (don't repeat without a new idea)
Fishing is the only late-game filler: lowering it just moves time to wandering. The fix needs a new productive
late-game sink, not a lower fish priority. Full numbers are in the archive.
- Ice fishing (slower winter casts): fish share went up
- Pond stock (10 fish a day): gain too small for a save-format change
- Fish cap 6 -> 4, or 6 -> 2 while garden work waits: fish down, wander up 4-9%
- Cellar (fish/apples keep longer): fishing 30 -> 24% but wander 3 -> 7%; needs a use for stored fish first
- Drought without a well: no effect (the well is built before summer)
- Garden/sapling priority 0.1 -> 0.25: wander up for ~1% less fishing
- Wind chime as 7th coin goal: fish still ~35% late, garden slower, new analyzer finding
