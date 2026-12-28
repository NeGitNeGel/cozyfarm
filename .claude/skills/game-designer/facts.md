# Facts

Standing facts for checks, each with where it is proven. Check a line against its source before leaning on it, and correct
it here when the game changes. Story facts: `src/sim/story/` and `docs/agents/decision-guide.md`.

## Size (sprite pixels; a tile is 16)
| Thing | Size | Source |
| --- | --- | --- |
| Grown-up | picture 16x28, bare head to foot about 26; Pip is a child | `sprites_folk.rs`, `render/villagers.rs` `FOOT` |
| Doors | a grown-up fits through every door people use (24 px or more), the cow through the barn's | `sprites_bld::door`, test `everyone_fits_through_their_door` |
| Cow about 19 high, hen 10, dog 10, deer 28 long | | `sprites_animal.rs` |
| Building ground | house and every cottage 5x2 tiles, door in the middle; barn 4x2; greenhouse, windmill, Whistler 3x2; coop 2x2; stall 2x1; rest 1x1 | `sim::HOUSE_WIDE`, `sim::Building::footprint` |
| Building pictures | house and cottage 80x60, door 10x24, windows 12x10; barn 64x48; greenhouse 48x40; mill 48x56; coop 32x32; well 16x32 | `sprites_bld.rs`, test `a_building_keeps_its_proportions` |

## Time
| Fact | Source |
| --- | --- |
| Phase 0 is midnight, 0.5 noon. Sun up 0.205 (04:55), down 0.825 (19:48), the same all year | `render/light.rs` `DAWN`, `DUSK` |
| 28-day seasons: spring 1-28, summer 29-56, autumn 57-84, winter 85-112 | `sim::SEASON_DAYS` |
| Festivals: Flower day 14, Fishing day 49, Harvest day 76 | `sim::FESTIVALS` |
| The clock stops while a scene plays | `World::step` |

## Light
| Fact | Source |
| --- | --- |
| Shadows fall left (west) in the morning, short at noon, right (east) in the evening, always a little up the screen | `Sky::cast` |
| Rain, storm and snow take the hard shadows away | `Sky::clouded` |
| House windows glow in the evening, dark once Wren sleeps past midnight; barn, coop and mill keep a dim lamp; cottages are lit from dusk to about 23:00 | `lit_windows` |

## Who is out when
| Who | Rule | Source |
| --- | --- | --- |
| Wren ("they") | works by day, sleeps at dusk, goes in by the lit door | `sim/ai.rs` |
| Villagers | walk to the farm's stall by day, home and in at their own door at dusk or in a storm | `render/villagers.rs` |
| Cow | grazes by the barn by day; inside at night, in a storm and all winter | `main.rs` `cow_home` |
| Hens | peck in front of the coop by day, go in through the pop hole at dusk or in a storm | `main.rs` `chickens` |
| Bees | fly on mild dry days only (9 C and up) | `sim/mod.rs`, `main.rs` |
| Trader's cart | every fifth day, until nightfall | `trader_today` |
| Rabbits, deer | by day. Fox: by night. Ducks: on open water only, none on ice | `render/critters.rs` |

## Seasons
| Fact | Source |
| --- | --- |
| Winter: bare trees, snow on roofs, water frozen in a long frost, nothing sown outside, nothing in bloom outside | `sim/climate.rs`, `render/ground.rs` |
| Tobias covers his rows for winter; the greenhouse is green all year | `render/windmere.rs`, `sim/climate.rs` |
| Apples ripen in autumn and are gone by winter; pumpkins are sown early in summer, the first picked in midsummer | `sim/mod.rs` |

## Places
| Fact | Source |
| --- | --- |
| Farmyard, relative to the door `HOUSE`: barn and coop west, greenhouse below the barn, well between, stall south, field east, second field south-west, flower beds and orchard north | `Building::site`, `FIELD_ANCHOR`, `FIELD2`, `bed_site`, `orchard_site` |
| People walk on paths, roads and grass, not through crops, water or walls | `sim/route.rs`; tests `villagers_keep_to_dry_land`, `villagers_walk_round_the_field` |
| Two-Penny Bridge is broken until the story mends it. Fog lies over the Thorne side until then | `render/windmere.rs` |
