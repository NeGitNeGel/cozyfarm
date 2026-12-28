---
name: game-designer
description: Design and check how Cozy Farm looks. Use for any change to sprites, light, ground, places, props, animation or UI, for "make it look better", and for a visual or logic review of the game.
---
# Game designer

Two jobs, never mixed: **design** (is it beautiful and clear?) and **logic** (could it be true?). A picture ships
when both have been checked by someone who did not draw it.

## Flow
1. **Brief.** One sentence each: what the viewer should notice first, the mood, where and when it is seen.
2. **Facts.** Read `facts.md`. Add the rows your change needs, each with the line of code or script that proves it.
   A fact that a test can hold becomes a test.
3. **Design.** Read the parts of `design.md` you touch. Decide focal point, values and silhouette before pixels.
4. **Build.** Render notes: `.claude/rules/render.md`. Change the picture, not the rules of the game.
5. **Look.** `node tools/shot_look.js /tmp/look` takes the real game in every season and hour, on desktop and phone.
   Take the same pictures before you start. Crop and enlarge 4x with no smoothing; full frames hide mistakes.
6. **Two reviews, two agents**, neither told what you changed, what you meant or what was found before:
   - logic: the prompt in `logic.md`
   - design: the prompt in `design.md`
7. **Prove, fix, recheck.** Check every finding against the code or a crop before touching anything. Fix the cause
   once, not each place it shows. Then a *new* agent asks the same logic question again, over the whole set.
8. **Ship** with before/after pairs: same seed, day, hour, crop.

## Gate
- A proven logic finding marked *breaks the game* or *breaks belief* blocks the merge until closed.
- Design findings do not block by themselves, except text that can't be read or a button that can't be hit.
- A *suspicion* (no proof) never changes the art on its own.
- "No error found" is a complete answer. Do not ask for a number of findings.

## Works with
- `playtest`: tests, long runs, phone. Its step 4 is this skill's step 5.
- `story-scene`: a scene with a new place, prop or speaker runs steps 2 and 6 on its text and its picture together.
- `reviewer` agent: runs the gate on every visual change.
- The logic half is the English, visual version of Leo's account skill `oyun-mantik-denetcisi`. For dialogue and plot
  alone, use that skill.
