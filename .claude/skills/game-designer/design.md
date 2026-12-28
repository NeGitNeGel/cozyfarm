# Design

## Composition
- One focal point per view: strongest contrast, warmest light or only movement. At the farm it is Wren, then the house.
- Squint test: shrink the frame to 25%. The focal point, the paths and the water must still read.
- Silhouette test: fill a sprite with one colour. If you can't name it at phone size, change the outline, not the inside.
- Rest matters. Busy pieces (flowers, tufts, stones) come in groups with calm ground between, never as an even sprinkle.
- Overlap on purpose or not at all. Two things that touch along an edge read as one broken thing.

## Proportion
- Start from the person (26 px) and the use, then size the whole, then the parts. Never stretch one side alone: when one
  measure changes, draw the thing again around it.
- A cottage is wider than high, about 4:3; door about an eighth of the front and a head's room under the eaves; windows
  at eye level, wider than the door; roof a third to a half of the height. Only towers stand taller than wide.
- Rank by use: house, barn, greenhouse, coop. Things of one kind share door, window and storey height.
- More ground for a building means paths, yard things, neighbours and old saves move with it.

## Colour
- Value first: turn the crop grey. Figure and ground must differ before hue helps.
- Ramps shift hue: lights go warm, shades go cool. Never the same hue with black or white added.
- One light: upper left in the sprites, `Sky` in the world. A sprite never paints its own cast shadow.
- Use `PALETTE` only (80 colours at most, tested). Reuse before adding. Anything drawn as rectangles in code uses the
  same colours, and gets the same dark outline `o` as the sprites beside it.
- Mood: spring fresh and light, summer deep green, autumn gold and rust, winter blue-white with brown bones. Dawn cool
  with one warm edge, noon clear, dusk amber then violet, night blue with small warm windows.

## Pixel craft
- One pixel density. One sprite pixel is one world pixel: no half-size drawings, thin lines or round `draw_circle`
  shapes next to sprites.
- Clusters, not noise: a lone pixel needs a reason (an eye, a glint, a nail).
- No banding (shades hugging each other's edge in even steps). No pillow shading (dark all round, light in the middle).
- Curves step evenly: run lengths go 1 2 3, not 1 3 1.
- Outline `o` around what stands up; none on what lies flat.

## Animation
- Anticipation, action, follow-through: a swing starts backwards and ends past its mark.
- Weight: heavy things start late and stop late. Feet stay put while they carry weight.
- Loops of neighbours never start together. Idle movement is small and rare.
- A thing that moves has a reason: wind, water, work, hunger, fear.

## World
- Ask who uses it. Paths go door to door and wear where people walk. Tools lie where the work is, benches face a view.
- A thing needs room for its use: standing room before a stall, a clear doorway, space round a well for a bucket.
- Things belong to somebody. Show it: a flower box, washing, a mended board.
- Nature has causes: moss in shade, reeds at water, flowers in sun, nothing blooming in snow.

## UI
- Order: what is happening, what can I press, the numbers. One loud thing per panel.
- A picture and the word beside it must say the same thing.
- Spacing in one step (4 px): closer inside a group than between groups.
- In a crowd a label never covers a face or another label: leave it out, a tap still names the person.
- Text is legible on the brightest and darkest ground behind it (snow at noon, night). Names stay inside their boards.
- Touch targets at least 44x44 CSS px with 8 px between, clear of the phone's edges.

## Review prompt (design)
> Look at these pictures of a pixel-art farm game at full size and enlarged. Using `design.md`, is anything unclear,
> unreadable or below the standard of the rest? For each: picture, place, which line of `design.md`, what you see, the
> smallest change. Order by how much a viewer would notice. Say so if a picture is fine. Do not judge whether the world is
> logical; someone else does that.
