# Changelog

Release notes. When a `vX.Y.Z` tag is pushed, that version's section becomes the GitHub release notes.

## [Unreleased] - Big map

### Added
- People and animals are drawn anew: everyone is taller and slimmer with a look of their own, turns to the side when they
  walk across, steps with both feet and blinks. Wren stands to her work with her arm on the tool. Biscuit runs, sits and
  wags, hens come in two colours and peck, the cow grazes at her full size, and deer, rabbits, ducks and the fox run properly.
- Light and shadow: trees, buildings, people and animals cast shadows that turn and lengthen with the hour, mornings and
  evenings are warm, nights are blue, clouds pass over the land, and lamps and windows give a soft glow instead of a flat
  yellow one. A slow phone gets a simpler light by itself (`?light=1` or `2` picks one, `?fps=1` shows the speed).
- Windows and lamps glow softly after dark, mist lies over the fields at dawn and lifts as the sun climbs, and the low sun
  rims roofs and trees. The game draws each picture with far less work, most of all zoomed out.
- A new look for everything over the map: rounded dark panels with gold accents, a small season/day/clock chip,
  resource chips and one bar of buttons at the bottom; the map now fills the screen. Tap anyone to see what they are up
  to. On phones nothing is cut off any more, letters always show whole, and lesser used buttons sit in a menu.
- Time runs slower: at 1x a day lasts 8 minutes instead of 2. The farmer walks across the screen at the same speed, but
  a walk now takes minutes of game time instead of hours; jobs take a little longer, and a day's output stays the same.
- The map grew from 48x28 to 160x96 and is generated from the seed: forest in the north, a rocky hill in the northeast,
  a stream and bridge in the east, small lakes, a village road heading east and a wall of trees at the map edge. The
  area around the farm keeps its old density.
- More detailed art: ground types (meadow, dry grass, forest soil, gravel), four tree types (oak, pine, birch, shrub),
  rocks, flowers, a paved path and small details on the ground. Seasonal palettes: orange leaves in autumn, snow in winter.
- Lake, field and path edges are soft and rounded (autotile); foam along the lakeshore, ice in winter.
- Depth: trees, buildings, the farmer and animals are drawn back to front, with shadows beneath them.
- The camera follows the farmer smoothly; zoom with + / - or the mouse wheel.
- A planned farmyard: the house, barn, greenhouse, coop, windmill and market stall are now large, detailed
  buildings several tiles in size. The house changes at every level (shutters, porch, dormer window, stone floor).
  The windmill sails turn, and roofs carry snow in winter.
- Light layer: the color shifts through the day (purple and orange at dawn, blue at night); the lantern, the farmer's
  lamp and lit windows light up the dark with soft halos.
- The farmer is seen from behind when walking up and holds the tool for the job: hoe, axe, pickaxe, fishing rod, seed
  bag, basket, hammer, watering can. The tool swings while working.
- Crops go through more stages: seed, sprout, seedling, leafy, ripe; leaves turn yellow on crops left too long.
- A village sits at the end of the road: houses, a well, a signpost. By day, villagers walk down the road to the market
  and back.
- Wildlife: rabbits in the meadow, deer grazing at the forest edge, ducks on the water, a fox at night. They run from the
  farmer and the dog.
- Wind: tree tops bend in waves with the breeze (trunks stay put, with frames drawn for each tree), more in a storm;
  smoke, the windmill, the flag, rain and leaves follow the wind.
- Trees, rocks and buildings on the shore are reflected in the water, and the reflection ripples.
- On festival days the village square has stalls, villagers dance around the well and flag garlands glow at night.
- Camera tour: with the C key (and on its own while the farmer sleeps) the camera roams the farm, lake, forest, hill,
  bridge and village.
- Construction stages: while the farmer builds, the building rises from the ground inside scaffolding.
- The stock counts in the top panel now show small icons.
- In winter, snow falls slowly and settles on the first day and melts on the first day of spring; the lake freezes and
  thaws with it.
- All game text, the web page and the docs are now in English.

### Fixed
- Horizontal lines between tile rows on phones (iPhone, landscape): the map now starts on a whole pixel and every
  sprite sits in the atlas with a 1-pixel margin.
- Buildings are drawn before they enter the frame; before, they were not drawn at all until their corner tile showed.
- The scarecrow no longer sways in the wind.
- The top panel folds away: the arrow button under the panel (or the Up arrow key) slides the panel smoothly off the
  top of the screen, and the down arrow (or the Down arrow key) brings it back. The arrow button is always visible and
  easy to tap.
- On phones the "Fullscreen" button froze the game (iPhone has no fullscreen, and the error stopped the game loop).
  Now the button does nothing in browsers without fullscreen, and the game keeps running.

### Changed
- Save format CFS2: stores the map size and seed, compressed. Old saves load moved to the middle of the new map;
  saves will be moved the same way when the map grows again.
- Buildings in old saves move to their new spots in the farmyard when loaded.

## [0.2.0] - Development plan

### Added
- Village orders, the kitchen and cooking, and a barn with a cow (cheese) in the second year.
- Garden ornaments (bench, birdhouse, fountain, statue) and endless donations to the village square: coins no longer
  just pile up.
- Two character traits per farmer; the day's events in the diary; a year summary at the end of each year.
- A pixel font with Turkish letters: all on-screen text was proper Turkish (ç, ğ, ı, İ, ö, ş, ü).
- Web: saving in the browser, address-bar options (`?seed=`, `?day=`...), clickable buttons, phone layout, welcome card.
- Saves now also keep the job in hand; a loaded farmer carries on with it.
- CI: tests, clippy, web build, size budget and 3-seed telemetry on every PR. Release packages from tags.

### Changed
- Farming no longer stops in the second year (daily harvest 0.5 -> 22-25); late-game fishing 24% -> 2-13%.
- Ripe crops no longer rot overnight.
- The code is split into modules (`src/sim/`, `hud.rs`, `font.rs`).

## [0.1.0]

- First release: a farmer who lives on their own, seasons, weather, buildings, house upgrades, fishing,
  festivals, diary, saving, telemetry and a web version on GitHub Pages.
