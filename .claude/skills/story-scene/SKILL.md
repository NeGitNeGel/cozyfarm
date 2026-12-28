---
name: story-scene
description: Add or change a story scene (Year 1, Year 2 or later) without breaking saves or locking the story.
---
# Story scenes
Scenes are data: `src/sim/story/scenes_y1.rs`, `scenes_y2.rs`. Text comes from the year's script doc.
- Ids are never changed or reused. Year 1 is 1-55, Atlas pages 64-79, Year 2 80-102; Year 3 starts at 103 and
  must stay under 128 (`Story` done bitmap).
- No condition reads gusts or trust. Every scene must play in a game with no gust at all.
- Wait on `After(earlier)` plus `FromAbsDay(n)` rather than a season, so a late scene can't be missed for a year.
- Wren sleeps at dusk: `Evening` with a far `Near` never fires. Use `Daytime`; force the night look in main.rs.
- A scene across the river goes in `over_the_river`; Wren is put back on the near bank when it ends.
- A new speaker needs `Who`, a name, `speaker_xy` and a look in `sprites_folk.rs` (append, never reorder).
- Voices: if a scene has an A line it has a B line. Plain ASCII.
- Raise `STORY_UNTIL` or `YEAR2_UNTIL`; keep `the_story_plays_on_with_no_wind_at_all` covering the new days.
- A new place, prop or speaker: fill in the facts table and run the logic review of the `game-designer` skill on the
  lines and the picture together (who is there, in what light and season, what they hold, what the text claims).
Then run the `playtest` skill.
