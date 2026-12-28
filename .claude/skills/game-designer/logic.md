# Logic

From Leo's account skill `oyun-mantik-denetcisi` (the text of a game), carried over to pictures. The job is not to
praise or score but to find out whether what is shown can be true. Whoever made the picture never does this check.

## 1. Facts table
Fill it from code and script, never from a guess (`facts.md` holds the standing one):
- **Who**: what they can and can't do, how big they are, what they want.
- **Where**: who is where, distances, doors, what one can see from there.
- **When**: hour, day, season, weather; how long things take.
- **Objects**: who has it, in what state (open, broken, frozen, lit).
- **World rules**: what the simulation does with it, with no exceptions unless written down.

## 2. Test every picture
- Scale: does everyone fit where they go, in height and in width (the cow through the barn's door, the hen through hers)?
- Proportion: is the whole thing one a person would build? Width against height, door, windows, wall and roof against
  each other, and against the same kind of thing next to it. A right part in a wrong whole is an error.
- Ground: does everything stand on something that can hold it? Is it in front of and behind the right things?
- Room: could the person reach, use and leave the thing where it stands?
- Light: does the shadow fall away from the light, at the length for the hour, in the shape of what casts it? Is a lit
  window lit because somebody is in? Does wet or grey weather still show hard sun?
- Season: would this grow, bloom, fly, swim or be worn now?
- Tool: is it the right one, in the hand that works, touching the thing it works on?
- Agreement: do picture, words, icon, sound and simulation say the same?

**Test every correction** like a new picture: what else hangs on the measure or rule that changed (height: also width,
roof, windows, ground, neighbours)? Did closing the old error open a new one? Does the same error stand anywhere else (flowers in snow: beds,
boxes, ivy, pots)? Compare the whole before and after, not the
repaired part.

## 3. Test every event
- Is its cause visible? Is there a simpler thing the person would do?
- Do time and distance fit? Do people walk where people would walk (not through crops, water, walls)?
- Does a creature do in the picture what the simulation says it does in this weather and hour?
- What if it starts at another moment: game opened at night, a storm at noon, the last day of a season, a jump in speed?
- Does the rule hold everywhere, or only here?
- Whoever goes somewhere: is that place drawn, and its door open to them, at every stage of the story and in every season?

## 4. Read across
Same place through the day. Same hour through the seasons. One person's whole day. Then backwards: does each thing seen
have an earlier cause?

## 5. Odd on purpose
Something strange that the story explains later is a clue, not an error. Not sure: mark it *suspicion*.

## 6. Report
Each finding: picture and place; the two things that contradict (two quotes, or one picture and one line of code or
script); why it can't be true; weight (*breaks the game* / *breaks belief* / *small*); smallest fix. Without proof it
is a *suspicion*. Taste and style are not errors. If there is nothing, say "no error found" and what was checked.

A mistake this check let through changes this file: `SKILL.md`, *Learn*.

## Review prompt (logic)
> Read `logic.md` and `facts.md`. Here are pictures of the game, with the day, hour and weather of each. Is there a
> logic error in them? If so show it with proof from the picture and the code; if not, say no. Do not report taste.

Give the agent the pictures, their settings and the repository. Do not say that there are errors, how many to look for, what
was changed, what the author meant, or what was found before. Say which settings are forced by the screenshot tool
(`weather=` overrides the day's weather after the jump; `speed=0` stops people and animals).
