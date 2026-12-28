# Cozy Farm Roadmap archive

Finished work and the history of every session, moved out of `ROADMAP.md` on 2026-12-10 to keep that file short.
Add a one-line result for each finished item at the top of "Recent results"; the old roadmap follows unchanged.

## Recent results
- Village life (new look, 2026-12-28): everyone but Wren has a home, work and a day by the hour (`sim/village.rs`), walks it
  (`render/villagers.rs`) and goes in at their own door; three new cottages, flower beds, a woodyard; tap a person for their
  plan. Nothing saved; harvest over 27 seeds: Year 1 19.50 -> 19.45, Year 2 24.08 -> 23.94 a day (noise +-0.13 and 0.24).
- Ground and water (new look, 2026-12-28): fields, paths and shores with ragged edges grown by shaders from the tile map
  (`render/ground.rs`), ploughed ridges, slopes in the light; live water (`render/water.rs`) with light on the bed, foam,
  reflections of whatever stands near it, freezing from the shore in; the falls in the northern hills (old saves too).
- Glow, mist and speed (new look, 2026-12-26): halos round lit windows and lamps, stepped morning mist, contact shade, sun
  rim, soft shoulder for bright spots (all full light only); still ground baked (`render/ground.rs`), shadows batched.
  Zoomed out 2536 -> 162 draw calls and 10.7 -> 2.4 ms of script a frame.
- Light and shadow (new look, step 1 of 7, 2026-12-26): low-resolution render targets and one light shader pass
  (`render/light.rs`), cheap setting for slow phones, `?fps=1` readout, Android test package (`docs/android.md`).
- UI restyle and phone layout (2026-12-22): the map fills the screen, panels float over it (`hud::Layout`, `pages.rs`,
  `ui.rs`); character sheets, farm book, dialogue box; `hud::tests` check 13 screen sizes and every story line.
- 28-day seasons (story part 2, 2026-12-19): year = 112 days; festivals on the story's dates (Flower spring 14,
  Fishing summer 21, Harvest autumn 20). 230-day telemetry seeds 7/1/42: 0 faints, harvest/day year 1 ~20, year 2 ~25,
  winter min_food 12 (same as before); analyze.py years are 112 days.
- Climate and time sync (Leo, 2026-12-13): sim/climate.rs adds temperature (season normal + multi-day spells +
  daily swing), persistent wind (eases over ~1 game hour, calm/breezy spells, diurnal, season, storms), soil water,
  snow and pond ice from temperature, weather that persists day to day, per-crop warmth needs, frost killing tender
  crops, forecast-aware sowing, 6 heated greenhouse beds (the greenhouse no longer warms the whole field), mill needs
  wind, bees/hens/stove/spoilage follow weather. Render: windmill/flag/sway phases integrated (the old clock x rate
  made the sails spin wildly), animals/villagers/dog/cow on game-speed time, walk frames by distance. 3 seeds x 60 d:
  0 faints, winter harvest/day 16 -> 18-21 (greenhouse), autumn 31 -> 24-28 (frost), coin goals 3-5 days later.
- 1.6 feedback form: HUD button "Geri bildirim" (8th, after Tam ekran) opens Leo's Google Form
  (`platform::FEEDBACK_FORM`): web in a new tab (window.open in web/index.html), desktop in the default browser
  (ShellExecuteA / `xdg-open` / `open`, no std::process: that cost ~34 KB). +0.4 KB binary; CI budget raised 4 KB.
- 2.8 evening crafts (PR 18): from house level 1, in the evening (phase 0.70-0.9) the farmer goes indoors and carves a spare log
  (wood beyond the next goal's need) into a spoon and a bowl (2 carvings, max 6, 6 coins each at the market); chopping leans in
  (0.21) when carving wood runs short. Save field 31, CSV t_whittle/crafts. Seeds 7/1/42, 120 days, day 31+: whittle 2.5/2.4/2.6%,
  fish share of awake time 0.8/5.5/1.7% -> 0.8/2.7/2.1% (start of this work: 7.0/32.2/7.9%), sleep 36.2/40.3/34.6% -> 37.7/39.1/35.4%,
  no faints, same findings. Seed 1's home woods (few trees) end at ~9 instead of ~14
- 2.4+2.5 (PR 18): second field (6x3, `FIELD2`) dug once the windmill stands; wheat there, Mill (2 grain -> 1 flour), bread, flour sells 4;
  pumpkins (3 seeds each summer, up to 6 plots, keep all winter, 8 coins, harvest-festival contest); save fields 27-30; ~8 KB size savings
  (font list, non-generic text, slice sprite sheet). Seeds 7/1/42, 120 days, day 31+: fish share of awake time 7.0/32.2/7.9% -> 0.8/5.5/1.7%,
  mill 9.3/9.5/9.7%, year-2 harvest/day 24.5/24.3/25.8 -> 27.8/27.1/29.4, no faints, same findings

## Old roadmap (as of 2026-12-10)


A self-driven farmer lives alone; the player only watches. Pick the first unchecked item,
finish it fully (code + tests), then check it off here.

### Vision
- Tiny, system-friendly: single binary, all art as text grids in `src/sprites.rs`, no asset files.
- Utility AI in `src/sim/` makes every decision; rendering in `src/main.rs` only draws.
- Cozy 16x16 pixel art, one shared palette.

### Development plan (2026-12-09), phases 0-6
The plan document lives in Claude Docs ("Cozy Farm Gelisim Plani"); item numbers below follow it.
- [x] 0.1 PR #5 merged; 0.2-0.3 CI runs tests, clippy -D warnings, wasm build, 1.1 MB size budget and 3-seed telemetry on every PR
- [x] 0.4-0.5 `tools/shots.js` screenshots 23 moments of the web build; fixed: WebGL "deleted texture" spam (sleeping z's grew the font atlas every frame), HUD overlaps (scores/log/coin bar/minimap)
- [x] 1.1 Browser save (localStorage); 1.2 clickable/touch HUD buttons; 1.3 welcome card; 1.4 HUD scales on narrow screens; 1.5 URL options (?seed=&day=&phase=&weather=&speed=&new=&quiet=); 1.7 page meta + favicon
- [x] 1.6 Feedback form: HUD "Geri bildirim" button opens the Google Form (see Recent results)
- [x] 2.1 Kitchen (from house level 1): fish+potato stew, apple+honey pie, egg+carrot pastry; meals keep, fill 60, sell 12
- [x] 2.3 Village orders every third day from day 10 (6+day/3 crops, max 24, 5 days, 3-4 coins each); open orders raise the larder and field goals
- [x] 2.7 Decor coin goals after the weathervane: bench, birdhouse, fountain, statue (500/650/800/1000 coins), new sprites
- [x] 2.9 Ripe crops only age by day (rot was mostly overnight): rot 9/27 -> 0/0 (seeds 7/42)
- [x] 2.10 Analyzer: variety score, coin-goal days, orders/meals/decor, finding for idle coins and for a year-2 stall
  - Result (seeds 7/1/42, 60 days): year-2 harvest/day 0.6/0.8/0.5 -> 21.4/24.5/21.8; last coin goal day 21 -> 50/51/48;
    late-game fish 24% -> 8-12%, forage 17% -> <5%; min food 23 -> 14 (no faints); old baseline now flags "228 coins unspent"
- [x] 2.6 Barn (day 29, 16 wood, 12 stone) east of the coop; its cow adds a cheese to the kitchen every other day outside winter (new sprites, tile 23)
- [x] Endless coin sink after the statue: gifts of 300 coins to the village square (`donations`, HUD goal, save field 21).
  Seeds 7/1/42: no findings (the idle-coin finding was back with the barn alone: 161/209 coins idle after day 49); goals now reached every 3-4 days to day 60
- [ ] 2.4 Wheat + flour at the windmill, 2.5 autumn pumpkins, 2.8 evening crafts
- [x] 3.1 Character: each seed gives two of five traits (caliskan, uykucu, balikci, bahcivan, tutumlu) that lean a few weights; HUD memory line, save field 22. Fish weight +0.06 for anglers (test: more fishing XP over 30 days on 3 seeds)
- [x] 3.4 Richer diary: the day's notable moments (orders, goals, storms, foxes) and a trait-coloured closing line
- [x] 3.5 Year summary on the first day banner and in the diary (harvest, orders, goals, coins).
  Seeds 7/1/42 (60 days): no findings, no faints, year-2 harvest/day 24.4/23.1/24.5, late fish 2-13% (angler seed 1 highest)
- [x] 4.1 Pixel font with Turkish letters (`sprites::FONT`, 5x11 glyphs, proportional): replaces macroquad's font in every HUD text,
  so the game now writes proper Turkish (Gün, Yıl, Çiftçilik, şenlik...). One fixed texture, no more WebGL font-atlas growth.
  Test: every label, log line and diary entry uses only letters the font has; `lower_tr` for Turkish lower case. Checked in 23 web screenshots
- [x] 4.2 HUD polish: coin bar moved right of the memory line (they overlapped)
- [x] 4.3 Visual review at 1920x1080/1366x768: HUD scales up to 1.3x on screens 900+ px tall (text was tiny); web footer note readable (shadow, Turkish letters, no click capture)
- [x] 5.1 Split modules: sim.rs -> sim/{mod, ai, actions, diary, save, tests}.rs; main.rs -> main, hud, font. No behaviour change (107 tests)
- [x] 5.2 Save keeps the task in hand (extension fields 23-25), so a loaded farmer carries on mid-job. Extension list kept instead of a new
  tagged v2 format: it already lets old saves load and new fields append
- [ ] 5.3 Tuning struct: left as consts; worth it only once balance values need changing without a rebuild
- [x] 6.1 Release workflow: a `v*` tag builds Linux, Windows and web packages and publishes a GitHub release with the CHANGELOG section
- [x] 6.2 README (Turkish: what it is, play link, keys, start options, build, workflow) and CHANGELOG; version 0.2.0

### Pace of time (2026-12-10, Leo: "the farmer took an hour to walk from the field to the pond")
- [x] `TIME_SCALE` 0.25: at 1x a day lasts 8 real minutes (was 2). The farmer walks 12 tiles per sim second (was 3), so
  on screen he moves as fast as before but a walk takes minutes of game time; animations run on a separate clock `vt`.
- [x] `WORK_PACE` 2.0 on every job time keeps the day's output where it was. 3-seed telemetry (7/1/42), year-2 harvest/day:
  before 26.2/25.4/25.4, walk only 37.4/33.3/37.6 (skill maxed early, goals every day), with WORK_PACE 2.0 28.8/25.9/29.2,
  no findings, goals every 2-5 days to day 60.

### Evenings and energy (2026-12-10)
- [x] Nobody vanishes at dusk: villagers walk home and fade in through their own cottage door (out again by day; storms too),
  the cow walks into the barn, the farmer steps in through the open, lamp-lit door, rabbits/deer/fox walk out of view,
  festival dancers fade at nightfall. At night the camera stays on the sleeping farm (the tour is key C only).
- [x] Meals give energy (0.5 per food point), each fishing spell +4; sleep is for the night, a daytime nap only below 15 energy
  (ends at 50). Awake drain 0.9 -> 1.05 days per full bar (no more naps to top up).
  Seeds 7/1/42, 60 days: daytime naps 47/38/50 -> 0/0/0, sleep share 35.5/33.8/35.8% -> 37.3/36.2/35.6%, no faints, no findings;
  year-2 harvest/day 28.8/25.9/29.2 -> 25.5/24.1/25.9; coin goals reached on about the same days (last 60/60/58 -> 59/57/60)

### Wild land caps (2026-12-10, Leo: "after a while rocks pile up everywhere")
- [x] Rocks surfaced twice a day forever (seeds 7/1/42: ~30 at start, 116-127 by day 120, 190-214 by day 200; flowers 106 -> 346-396).
  Now `WILD_CAP` (home area): rocks 40, trees 95, flowers 140; nothing new appears at the cap. New rocks and trees need open grass
  all round (never against the field, a path, a building or each other). Above the cap (old saves) the excess fades at dawn,
  crowded ones on sight, the rest slowly (test save with ~270 rocks: 116 after day 1, 42 by day 8); no save change. days.csv gains rocks,trees,flowers.
  Seeds 7/1/42, 200 days: rocks max 40/40/40 (min 15-16 after day 20), flowers max 140, no faints. 120 days vs before:
  year-2 harvest/day 25.5/24.1/25.9 -> 24.5/24.3/25.8, mining time 1.9/1.8/2.0% -> 2.0/1.8/2.1%, coin goals on the same days.

### Map and visuals (2026-12-10; list: https://claude.ai/artifact/J3AVRchQXS2BNqYB4Ma2SK)
Leo's choices: a very large map that keeps growing with roughly weekly map updates; a more detailed art style; HUD small but visible.
- [x] Phase A: map 48x28 -> 160x96 generated from the seed around the house (north forest, rocky hill, river + bridge,
  lakes, village road, forest wall at the edge); home area keeps the old tree/rock density. Save CFS2 (map size, house,
  seed, run-length map); old saves move into the middle. Generated art (ground kinds, oak/pine/birch/bush, rocks, flowers,
  cobbles) with season palettes; autotiled water/field/path/ice edges; y-sorted objects with shadows; gliding camera, zoom.
  Seeds 7/1/42 (60 days): no findings, coin goals on the same days (+/-1-3), year-2 harvest/day 24.5/21.0/25.4 (was 24.4/23.1/24.5)
- [x] Phase B: planned farmyard (house 3x2, barn/greenhouse 3x2, coop/windmill 2x2, market 2x1; `Tile::Wall` fills the
  rest of a footprint; save field 26 `layout`, older saves move their buildings). Buildings drawn by code at full size
  (sprites_bld.rs, house per level, roofs snowy in winter, turning windmill sails); shelf-packed atlas. Light layer: a
  day colour curve veil as a vertex-coloured mesh, thinned around the lantern, the farmer's lamp and lit windows.
  Snow settles over the first day of winter and melts over the first day of spring (winter art faded over).
  Seeds 7/1/42 (60 days): no findings, year-2 harvest/day 26.2/25.4/25.4 (was 24.5/21.0/25.4)
- [x] Phase C (render-only except the village tiles): farmer seen from behind when walking up, the job's tool in hand
  (swung while working; the fishing line leaves the rod tip); crop stages seeds/sprout/young/leafy/ripe/wilted; the
  village at the end of the road (cottages, well, signpost; `terrain::village_spots`, walls on the map, layout 2 lays it
  onto older saves) with villagers walking to the market stall; rabbits, deer, ducks and a night fox that wander, rest
  and flee the farmer and dog; HUD store counts as icons. Seeds 7/1/42: sim results unchanged from Phase B.
- [x] Phase D (render-only): `wind_now` (breeze with gusts, stronger in rain/storm) sways trees in a rolling gust and
  drives smoke, sails, flag, rain slant and falling leaves; shore trees, rocks and buildings reflect in the water
  (rippling, faint on ice); festival days fill the village square with stalls, dancing villagers and bunting lit at
  night; camera tour (C, and on its own while the farmer sleeps) with cinema bars; buildings rise inside scaffolding
  while the farmer builds; palette test (no duplicate chars/colours, at most 80).

### Done
- [x] macroquad window, embedded sprite atlas, procedural map
- [x] Utility-AI farmer: needs (food, energy, health), till / plant / harvest / forage / eat / sleep
- [x] Day-night cycle, speed control (1-4, P), HUD with decision scores and event log
- [x] Headless 10-day survival test

### Next
- [x] Economy pressure: crops can wither if left ripe too long; food decays faster in winter
- [x] Seasons (spring/summer/autumn/winter, 7 days each) with tint and growth modifiers
- [x] Weather: rain waters crops (faster growth), storms keep the farmer inside
- [x] Trees and rocks on the map; new actions: chop wood, mine stone (new sprites)
- [x] Crafting: hoe / axe upgrades that speed up work (AI decides when to craft)
- [x] Buildings: storage chest, greenhouse (winter growing); AI plans multi-step goals (GOAP-lite)
  - Note: greenhouse is abstracted as covering the whole field (winter growth at 0.5x).
- [x] Fence: without it a fox may take a chicken at night
- [x] Skills: farming / woodcutting XP that improves speed and yield
- [x] Second crop type (potato: 0.6x growth speed, 65 food vs carrot 40; seeds found in wild flowers)
- [x] Animals: chicken coop, eggs as food (chickens eat seeds, breed every 3 days when fed, max 6)
- [x] Memory: bad outcomes (near-starvation, rotted crops, fox attacks) shift action weights
  - Not yet: remembering good spots (e.g. dense tree areas)
- [x] Camera: 48x28 map with a follow camera snapped to whole pixels
- [x] Save/load world to a small binary file (~1.5 KB, autosave daily, S to save)
- [x] Daily diary written from the day's stats (template-based, D to open; not saved yet)

### Next (from telemetry, 60-day headless run, seed 7)
- [x] Rot is 16% of harvests: cap field growth by how much the farmer can actually harvest
- [x] Economy too easy (2000+ food stored): raise needs, lower yields, or add uses for food (selling, cooking)
- [x] Sleep is 46% of time: shorten nights or let the farmer do quiet indoor work (crafting) at night
- [x] All buildings done by day 3: well (day 8+, crops grow 1.25x) and windmill (day 16+, meals 1.3x) as long goals
  - Not yet: house upgrade, second field
- [x] Lantern (day 5+): without it night work is 1.25x slower; glows at night (new sprite + light overlay)
- [x] Diary is stored in the save file (old saves still load)
- [x] Farming maxes out early: fixed as a side effect of demand-driven planting (harvests ~2/day, no longer a finding)
- [x] Save the diary in the save file


### Next (from run on 2026-12-08, 60-day headless, 3 seeds)
- [x] Fishing pond: spare time goes to fishing (wander 34% -> ~12%; fish spoil overnight, saved in the save extension)
- [x] Market stall (day 6+): sells surplus food for coins, but only while a coin goal is pending (otherwise it just overproduced)
- [x] Coins buy 3 house upgrades (bed +30% energy regen each, visible overlays); sleep 38.6% -> ~28%
- [x] Rocks respawn daily (stone ran out for good by day ~30 and blocked the windmill)
- [x] Animate windmill blades (2 frames) and chimney smoke (thicker at night, in winter and while the farmer is home)
- [x] Perf: decide() gathers all targets and counts in one map pass (was 6 nearest + 2 count scans; output identical)
- [x] Perf: soil count comes from the decide() map pass (no extra full-map count per decision; output identical, 60-day sim 0.10s -> 0.09s)
- [x] Visuals: fishing line + bobber, frozen pond in winter, orange dawn/dusk light, fireflies on warm nights (render-only, no sim change)
- [x] Quality: tests for old-save compatibility (pre-extension saves load) and rock respawn
- [x] Steel tools: last coin goal after the 3 house levels (150 coins), hoe/axe work 0.5x -> 0.4x time; saved in the save extension
- [x] Night fishing by lantern light (wander 14% -> ~10%)
- [ ] Second field as a long goal; wander still ~10%
- [x] Skill levels go to 8 (was 5) so progression lasts the run; analyzer threshold follows
- [x] Beehive (day 20+, last building): 1 honey/day (2 in summer, none in winter), sold at the market for 5 coins; new sprite, saved in the save extension. Buildings now finish day 20 (was 16)
- [x] Flower beds: after day 18 one bed a day (36 max, 1 wood each) north of the house, new Garden action + sprite; wander 10.9/9.4/9.7% -> 7.3/7.2/7.4% (seeds 7/1/42)
- [x] Fish cap rises to 14 while saving coins at the market (no measurable change, kept: harmless)
- [x] Visuals: stars and a moon on clear nights, drifting autumn leaves, bees circling the hive (render-only)
- [x] Perf: field size kept as a counter in set() (HUD no longer scans 1344 tiles per frame; report/till use it) and HUD sorts score references instead of cloning the Vec every frame; test checks counter == map count
- [x] Quality: new-day logic pulled out of step() into start_day() with random_tile/random_wild_grass helpers (fixes the mis-indented block; 60-day output byte-identical)
- [x] Scarecrow (day 12+, before windmill): until it stands a crow may peck one crop on half the nights from day 10; new sprite; wander 7.3/7.2/7.4% -> 6.1/6.8/7.8%
- [x] HUD: day clock strip (night hours shaded), skill levels as n/8, beds and crow losses, memory line moved below (HUD 190px; render-only, not visually verified on a display)
- [ ] Idea: crow lessons memory so the farmer prioritises the scarecrow after a loss; second field


### Next (auto run 2026-12-09)
- [x] Perf: decide() evaluates can_build()/next_bed() once instead of twice each; raid_crows collects crop indices in one pass (no extra count scan); 3-seed analyzer output byte-identical
- [x] Quality: tests for market surplus reserve, field-goal larder cap and building unlock order (3 new tests, previously untested)
- [x] Crow lessons memory: a crow raid unlocks the scarecrow early and gives it build priority 0.7; saved in the save extension (7 fields), shown on the HUD memory line. Analyzer: seeds 7/1 identical, seed 42 neutral (no new findings)
- [x] Fishing skill (levels 1-8, 1 xp per cast): fish sell for 3 + level/3 coins; HUD shows Balik n/8; xp in save extension (8 fields). First tried speeding casts up, but wander rose 6->11%, so it only raises price (time use identical on seeds 7/1)
- [x] Orchard (day 22+, after all buildings): one apple tree a day (max 12, 2 wood each) north-east of the house; trees bear fruit only in autumn, picked apples are food (20, spoil to 4 overnight); new Orchard action, 3 sprites, saved (tiles 19-21 + 2 extension fields, CSV t_orchard); wander 6.1/6.8/7.8% -> 5.0/4.4/5.5% (seeds 7/1/42)
- [x] Visuals: ripe crops glint, soft shadow under the farmer (fainter at night) (render-only, builds clean, not visually verified on a display)
- [x] Visuals: lightning flashes during storms (render-only, same caveat)
- [x] HUD: goal line turns green when the farmer holds all materials, and shows the orchard (trees n/12) once everything else stands (render-only, goal_ready() tested)
- [x] Analyzer: 'no long-term goals' now means no goal work in the last 14 days (orchard/garden/build/upgrade); new finding when one non-sleep activity exceeds 35% of time. 3 seeds: 'No problems flagged'

### Next (auto run 2026-12-09, second session)
- [x] Quality: clippy-clean (0 warnings, was 20): is_multiple_of, needless borrows, `Candidate` type alias in decide(); 3-seed analyzer output byte-identical
- [x] Visuals: spring petals drift by day, summer butterflies flutter over the field (render-only, not verified on a display; binary 1,017,608 -> 1,020,344 B)
- [x] Winter firewood: the stove burns 1 wood a day in winter; with none, sleep restores 0.6x energy and the farmer chops (priority 0.45 when wood < 3). Wander 5.0/4.4/5.5% -> 3.6/4.5/4.6% (seeds 7/1/42), min winter food 54/54/56 -> 52/56/53, no new findings
- [ ] Ice fishing (winter casts 1.6x slower): tried, fish share rose 30.2/30.0/30.2% -> 31.7/33.0/32.8% (same casts, longer), reverted. A real fix needs a lower fish utility or a cap on casts per day, not slower casts
- [x] Quality: late-game save test (day 45) checks coins, house, steel, honey, beds, trees, apples, crow lessons, fish xp survive a save and the loaded world keeps thriving (resume path is not identical: the current task is not saved)
- [x] Visuals/HUD: house windows light up at night; HUD shows '(soba sonuk!)' next to wood in winter at 0 wood (render-only, not verified on a display)
- [x] Perf: scan() compares squared distances (no sqrt per tile); output identical on 3 seeds, 60-day sim 0.08-0.09s before and after (no measurable change, kept: simpler arithmetic)
- [ ] Pond stock (10 fish restocked at dawn, empty pond = no fishing): tried, fish share 30.2/30.0/30.2% -> 29.6/30.0/29.4% and wander 3.6/4.5/4.6% -> 3.3/5.6/4.3%: too small a gain for a save-format change, reverted. Fish stays the late-game idle sink; real fix is more late-game goals (second field)
- [x] Quality: test that every action/building/weather label, log line, event and diary entry is drawable over a 60-day run (was ASCII-only before the pixel font)
- [x] Visuals: drifting dawn mist on rainy mornings and in autumn/winter (render-only, not verified on a display; binary now 1,021,272 B)

### Next (auto run 2026-12-09, third session)
- [x] Cobbled paths (day 14+, 1 stone each, 16 tiles from the house door to the dock): walking on them is 1.4x faster; new Path tile + sprite, saved (tile 22 + extension field 11). Time use: fish 30.2/30.0/30.2% -> 29.2/29.5/30.3%, no new findings (seeds 7/1/42)
- [x] Quality: 3 new tests: planned sites (house, buildings, beds, orchard, paths) never overlap (caught a duplicate path tile, fixed: path now 4 down + 6 west + 6 east, fish 29.1/29.4/29.0%), truncated/corrupt saves never panic, same seed = identical world
- [ ] Fish cap 6 -> 4 when not saving: tried, fish 30% -> 23% but wander 4% -> 8-9% (idle time just moves), reverted
- [x] Visuals/HUD: pond ripples (more in rain, none when frozen), birds crossing the sky on clear days, HUD shows paved path count Yol n/16 (render-only, not verified on a display; binary 1,021,272 -> 1,025,440 B incl. path sprite)
- [x] Flower garden gives sleep bonus up to +20% (scaled by beds laid, GARDEN_BOOST), test; sleep vs previous step 23.3/23.5/24.0% (late-game only, effect small, kept: gives the garden a purpose)
- [x] Visuals: a dog companion (new sprite) trots after the farmer, waits at the door while they sleep (render-only, not part of the sim or save, not verified on a display)
- [x] Visuals: farmer carries a warm lantern glow at night once the lantern stands; fading footprints in winter snow (render-only, not verified on a display)
- [x] Analyzer prints a late-game (day 31+) time-use line; stockpile cap for wood/stone 12 -> 20 (more path/bed/orchard material): wander 3.6/4.5/4.6% -> 2.9/4.3/3.1% (seeds 7/1/42), no new findings

### Next (auto run 2026-12-09, second pass)
- [x] Golden fish: from fishing level 3, 1 cast in 20 lands a golden fish worth 12 coins; counted and saved (extension field 12, old saves load). 60-day sims: 12/12/22 catches, no new analyzer findings (fish time 30.2/29.0/30.8% -> 30.6/29.3/31.4%)
- [x] Perf: decide() scores into a fixed array and reuses the HUD score Vec (no per-decision allocations); 3-seed analyzer output byte-identical, binary 1028504 -> 1028568 bytes (neutral)
- [ ] Cellar building (day 21+, fish/apples keep 10 overnight instead of 4): reverted. It cut fishing 30% -> 24% but wander rose 3% -> 7% (late game 13-16%) because the fish stock stays full and the spare-time filler vanishes, even with a higher fish cap. Needs a new use for stored fish (cooking, trading) first
- [x] Quality: HUD drawing moved out of the 450-line main() into draw_hud() (render-only, no behaviour change, builds without warnings)
- [x] Visuals: soft cloud shadows drift over the ground on sunny days (render-only, builds clean, not visually verified on a display)
- [x] Fix + test: the low-food boost (+0.3) revived blocked actions (winter planting without a greenhouse, fishing in a storm or in the dark); it now only boosts actions that already score > 0. New test basic_priorities_hold also covers eat/sleep priorities. 3-seed analyzer output byte-identical
- [x] Survival pressure: awake energy drains 1.25x in rain or snow (new test). Seeds 7/1/42 sleep 22.7/23.8/23.1% -> 24.3/24.7/24.2%, wander unchanged (2.0/3.4/3.2 -> 1.9/3.3/3.6%), no findings, no faints
- [x] HUD readability: need bars get quarter ticks and a pulsing red outline below 25 (render-only, builds clean, not visually verified)
- [x] Visuals: floating z's rise from the house while the farmer sleeps (render-only, same caveat)
- [x] Quality: doc comments of COLD_HOUSE_REST / CROW_DAY were swapped; fixed

### Next (auto run 2026-12-09, fifth session)
- [x] Harvest festival on the last autumn day (day 21 of each year): prize 5 + stock/10 coins if the farmer ever harvested; no save change; test. Analyzer output on seeds 7/1/42 identical (coins only matter during coin goals)
- [x] Heat wave: ~1 in 4 summer days (from the day number, no rng, no save change) drains awake energy 1.2x (1.1x once the well stands); HUD/visual tint. Fish 30.1/30.4/28.5% -> 29.3/29.5/~28%, sleep 24.3/24.7/24.2% -> 25.2/25.0/23.6%, wander 1.9/3.3/3.6% -> 3.1/3.4/4.0%, no findings, no faints
- [x] Quality: clippy clean (manual is_multiple_of)
- [x] Visuals/HUD: heat haze veil on heat-wave days, confetti all day at the harvest festival, HUD tag SICAK DALGASI / HASAT SENLIGI (render-only, compile-checked, not verified on a display; binary 1,029,608 -> 1,031,272 B)
- [x] Storm damage: each storm day flattens one growing crop (`storm_losses`, test); seed 42 min food 26/42/49/54 -> 26/41/37/51 (autumn dips as storms hit), no findings, no faints. Not saved (counter only)
- [x] Perf/quality: crow raids and storms share crop_count()/flatten_crop() (no per-night Vec of crop indices, duplicate code removed); 3-seed analyzer output byte-identical
- [x] Visuals: rain splash rings on the ground (more in storms) and snow caps on the house, coop and market roofs in winter (render-only, compile-checked, not verified on a display)
- [x] Flagpole: fifth and last coin goal (250 coins, 6 wood, 4 stone, after steel tools): a waving flag on the roof, HUD goal `bayrak`, saved as extension field 13 (old saves load); test. The longer coin goal keeps the market busy: fish 30.1/30.4/28.5% -> 26.9/27.8/28.2%, wander 1.9/3.3/3.6% -> 3.2/3.3/2.8%; it pushed farming XP to the old cap by day 20, so skill cap 8 -> 10 (analyzer follows). No findings, no faints

### Next (auto run 2026-12-09, sixth session)
- [x] Quality: tests for pure helpers (fish_price, level, skill_speed, season_of, upgrade_cost) and the field-goal larder cap (2 new tests, no behaviour change)
- [x] Weathervane: sixth and last coin goal (400 coins, 8 wood, 6 stone) after the flag; a swinging cock on the roof, HUD goal `yelkovan`, saved as extension field 14 (old saves load); tests updated. Wander 3.2/3.3/2.8% -> 1.0/2.3/~2%, fish 26.9/27.8/28.2% -> 27.5/27.2/27.2%, no findings, no faints (render-only part not verified on a display)
- [x] Visuals/quality: the farmer bobs while working (dig, plant, harvest, chop, mine, fish, garden, build); removed a duplicated `prints.retain` line in main.rs (render-only, builds clean, not verified on a display)
- [x] Size: release opt-level "z" -> "s": binary 1,032,936 -> 957,584 B (-7.3%), tests 0.28s -> 0.24s, same behaviour
- [x] HUD: gold progress bar (coins / price of the next coin goal) beside the day clock once all buildings stand (render-only, builds clean, not verified on a display)
- [ ] Drought (heat-wave days slow crops 0.8x without a well): tried, 3-seed analyzer output byte-identical (the well stands before the first summer heat wave matters), reverted
- [x] Visuals: shooting stars streak across clear night skies (render-only, clippy and build clean, not verified on a display)
- [x] Visuals: work debris (dirt, wood chips, stone dust, water drops) flies from the target tile while the farmer works (render-only, clippy clean, not verified on a display)
- [x] Quality: test for fishing rules (no night fishing without a lantern, lantern allows it, full basket stops it)

### Next (auto run 2026-12-09, seventh session)
- [x] Visuals: a rainbow arches over the field when the sun returns after rain (fades over 0.3 day), a snowman stands by the house all winter (render-only, clippy clean, not verified on a display)
- [x] Quality: test that 60 days of daily CSV rows keep the header width, needs inside 0..=100 and action time ~1 day (no behaviour change)
- [x] Flower festival on the last spring day (day 7 of each year): 3 + beds/3 coins if any flower bed is laid; HUD tag CICEK SENLIGI; test. 3-seed CSV byte-identical (no beds laid by day 7/35 in the 60-day sims, matters only from year 2 on)
- [ ] Garden/orchard sapling priority 0.1 -> 0.25 (above fishing 0.2): tried, garden starts earlier but wander 1.0/2.3/1.3% -> 2.6/3.6/~2% for ~1% less fishing, reverted. Finding: seed 7 lays no flower bed until day ~38 because fishing (0.2) beats garden (0.1) and chop (0.12); fish basket is what lets goal work run
- [ ] Fish cap 6 -> 2 while garden/path/sapling work waits: tried, fish 27.5/27.2/27.2% -> 22.4/21.8/22.0% but wander 1.0/2.3/1.3% -> 4.1/6.1/3.8% (late game 8-12%), reverted. Fishing is the only filler; lowering it only moves time to wander. Needs a new productive late-game sink (not just a lower fish priority)
- [ ] Wind chime as 7th coin goal (600 coins, 10 wood, 8 stone): tried; wander 1.0/2.3/1.3% -> 0.0/1.1/0.6% but fish stays ~35% late, forage 15 -> 22%, garden/orchard slower (no beds by day 45 in the save test) and a new analyzer finding (farming skill capped early); reverted
- [x] Visuals: slanting sunbeams on clear mornings (spring-autumn, fade in/out around phase 0.33; render-only, clippy clean, not verified on a display)
- [x] HUD: day banner "Gun N - season" fades in and out over the world at each new day (only at speed 1x/4x, render-only, clippy clean, not verified on a display)
- [x] Quality: test that over a year on two seeds the farmer and every task target stay on the map and needs stay finite and in 0..=100 (no behaviour change)
- [x] Quality: sprite sheet moved from main() into sprites::sheet() and a test checks every sprite row is 16 chars wide and uses only palette colours (the 16-char rule was unenforced). No behaviour change
- [x] Visuals: lily pads (summer blossoms) float on the pond and a fish leaps every 9 s by day, spring to autumn (render-only, clippy clean, not verified on a display)
- [x] Visuals: the farmer holds a small red umbrella outdoors in rain and storms while walking (render-only, clippy clean, not verified on a display)

### Next (auto run 2026-12-09, eighth session)
- [x] Quality: tests for food spoilage (carrots spoil in warm months, chest and winter preserve them) and for the flock/egg caps (2 new tests, no behaviour change)
- [x] Visuals: the farmer's breath puffs in winter, dew sparkles on the grass on sunny mornings (render-only, clippy clean, not verified on a display; binary 966,920 -> 967,832 B)
- [x] HUD: a sun (day) / crescent moon (night) rides the day clock instead of a gold bar (render-only, clippy clean, not verified on a display)
- [x] Quality: test that a built market sells nothing once every coin goal is done (1 new test)
- [x] Visuals: three bats flutter across the sky at dusk and dawn on mild evenings (render-only, clippy clean, not verified on a display)
- [x] Quality: test for the eating order (perishables first, potatoes when starving)
- [x] Travelling trader: every fifth day the market pays 1.5x and the farmer sells a little more eagerly (0.45 vs 0.4); HUD tag GEZGIN TUCCAR; no save change; test (honey test pinned to a non-trader day). Seeds 7/1/42: fish 15.5/16.1/17.4% -> 16.8/15.7/16.4%, wander 0.0% unchanged, 'No problems flagged' on all, no faints
- [x] Visuals: a covered cart stands beside the market on trader days (render-only, clippy clean, not verified on a display; binary 966,920 -> 969,880 B over the whole run)

### Next (auto run 2026-12-09, ninth session)
- [x] Quality: test that fainting wakes the farmer beside the house with reset needs and that health regrows when fed (1 new test, no behaviour change)
- [x] Visuals: moon glitter on the pond on clear nights, spring to autumn (render-only, clippy clean, not verified on a display)
- [x] Autumn mushrooms: foraging a flower in autumn gives a 1-in-3 chance of a 12-food snack on the spot (no save change); test. Seeds 7/1/42: fish 16.8/15.7/16.4% -> 17.0/15.3/16.7%, late-game sleep 45/45/46% -> 46/46/44%, wander 0.0%, no findings, no faints
- [x] Visuals: an owl perches on the market roof on calm nights and blinks (render-only, clippy clean, not verified on a display)
- [x] HUD: season countdown "Kis (3)" in the top line, from a tested season_days_left() helper (render-only part not verified on a display)
- [x] Visuals: chickens roam less as dusk falls and huddle by the coop door at night (render-only, clippy clean, not verified on a display)
- [x] Quality: test that chop/mine stop scoring at 20 wood/stone but keep scoring below (1 new test, no behaviour change)
- [x] Visuals: puddles gleam on grass tiles while it rains (render-only, clippy clean, not verified on a display)

### Next (auto run 2026-12-09, tenth session)
- [x] Quality: 3 new tests (weather matches the season, festival days never collide and repeat yearly, every building site starts on open ground); no behaviour change
- [x] Visuals: three fish shadows glide under the pond surface by day, spring to autumn (render-only, clippy clean, not verified on a display)
- [x] Visuals: until the scarecrow stands (day 10+), two crows hop and peck around the field on dry mornings (render-only, clippy clean, not verified on a display)
- [x] Quality: test that decision scores stay finite (0..=3) and the event log stays at six lines over 20 days (no behaviour change)
- [x] Visuals: in storms trees, apple trees and the scarecrow sway one pixel in the wind (render-only, clippy clean, not verified on a display)
- [x] Visuals: a heart floats up from the dog when it sits beside the standing farmer (render-only, clippy clean, not verified on a display)
- [x] Quality: test that starvation fear counts once a day and caps at 0.4 (no behaviour change)
- [x] Visuals: pollen motes rise from the flower beds on warm dry days, spring and summer (render-only, clippy clean, not verified on a display)
- [x] Visuals: the lantern glow flickers slightly at night (render-only, clippy clean, not verified on a display)

### Next (auto run 2026-12-09, eighth session)
- [x] Quality: removed a duplicate bats/dew effect (they already existed from an earlier session)
- [x] HUD: whole-map minimap (2 px per tile, blinking farmer dot) in the HUD corner on wide windows (render-only, clippy clean, not verified on a display)
- [x] Apples (beyond two kept) sell at the market for 2 coins each; surplus() gets a 6th field, test extended. 3-seed CSV byte-identical (orchard bears only from year 2), full-year test green
- [x] Quality: four-year survival test on 3 seeds (no faints, farming keeps going, orchard grows; 0.8 s)
- [x] Visuals: winter frost vignette on the screen edges, autumn pumpkins beside the house (render-only, clippy clean, not verified on a display)
- [x] Analyzer: per-year table (harvest/day, coins, buildings, min food). Shows seed 7 harvest 10.5/day in year 1 vs 0.6/day in year 2 (the full larder stops farming; not flagged, a possible year-2 goal sink)
- [x] World::year() with a test (also checks action labels are unique); HUD line and day banner show "Yil n" (banner/HUD render-only, not verified on a display)
- [x] Quality: main.rs tests (atlas constants match the sprite sheet, minimap colours opaque); first tests in the binary crate

### Next (auto run 2026-12-09, eleventh session)
- [x] Visuals: summer sunflowers beside the house lean with the sun (render-only, clippy clean, not verified on a display)
- [x] Perf: HUD decision-score list picks the top four without a Vec and sort every frame (top_scores helper, tested against a stable sort; render output identical)
- [x] Visuals: spring tulips sway beside the door (render-only, clippy clean, not verified on a display)
- [x] Visuals: red mailbox by the house, flag up on trader days (render-only, clippy clean, not verified on a display)
- [x] Fishing contest on the last summer day: basket of fish (up to 10) pays 4-9 coins, HUD tag, test; analyzer seeds 7/1/42 unchanged except coins (yr-1 end 59/2/89 -> 59/2/94 for seed 42, yr-2 138/129/192 -> 144/136/204); no new findings
- [x] Visuals: bunting strung across the dock on fishing-contest day (render-only, clippy clean, not verified on a display)
- [x] Quality: test that the three festivals pay 1-18 coins once a year each over four years and no coins appear on other days
- [x] Visuals: icicles under the winter roof snow, longer while it snows (render-only, clippy clean, not verified on a display)

### Next (auto run 2026-12-09, twelfth session)
- [x] Visuals: a moth circles the lantern at night, frogs sit on the pond bank in warm rain, sun glints sparkle on winter snow (render-only, clippy clean, not verified on a display)
- [x] Quality: test that scan() agrees with a brute-force nearest-tile search and exact field/crop/soil counts (1 new test, no behaviour change)
- [x] HUD: "Senlik: Balik (5)" countdown to the next yearly festival under the day tag, from a tested next_festival() helper (render-only part not verified on a display)
- [x] Visuals: windfall apples lie in the grass under bearing apple trees in autumn (render-only, clippy clean, not verified on a display)
- [x] Note: "second field" needs no code: the till action picks the grass tile nearest FIELD_ANCHOR, so the field already spreads (up to 40 tiles, field_goal). Closed as already covered
- [x] Quality: test that save -> load -> save gives identical bytes at day 3/23/63 and the save stays under 8 KB (3.8 KB at day ~63, diary included; 1 new test, no behaviour change)
- [x] Visuals: wind streaks sweep the screen in storms, a small bird perches on the scarecrow on calm days (render-only, clippy clean, not verified on a display)
- [x] Analyzer: a "Notes" section (not findings) reports full years with under 1 harvest/day; seed 7 year 2 shows 0.6 (the year-2 goal sink question stays open). Findings output unchanged
- [x] Visuals: mushrooms sprout beside trees on damp autumn days (render-only, clippy clean, not verified on a display; binary 975,400 -> 980,696 B over this session, seed 7 CSV byte-identical)

### Next (auto run 2026-12-09, thirteenth session)
- [x] Visuals: summer dandelion fluff drifts across the screen by day (render-only, clippy clean, not verified on a display)
- [x] Visuals: the farmer's breath puffs rise in winter (render-only, clippy clean, not verified on a display)
- [x] Quality: test that different seeds give different worlds and a zero time step changes nothing (1 new test, no behaviour change)
- [x] Visuals: bats flit across the sky at summer/autumn dusk (render-only, clippy clean, not verified on a display)
- [x] Visuals: a V of geese crosses the sky on sunny autumn days (render-only, clippy clean, not verified on a display)
- [x] Quality: test that the diary is capped at 60 entries, keeps the newest and survives a save (1 new test, no behaviour change)
- [x] Visuals: an owl perches on the house roof on clear nights and blinks (render-only, clippy clean, not verified on a display)
- [x] Quality: test that night, storm and heat-wave flags follow the clock and season (1 new test, no behaviour change)
