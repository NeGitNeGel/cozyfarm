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
3. **Design.** Read the parts of `design.md` you touch. Decide focal point, values, silhouette and the size of the
   whole before pixels. List what shares a measure with the thing you change (`grep` its size): all of it changes or is
   checked with it.
4. **Build.** Render notes: `.claude/rules/render.md`. Change the picture, not the rules of the game.
5. **Look, cheapest first.** Each stage starts only when the one before is clean; a fault found late goes back to stage 1.
   1. *Numbers*: the size tests (`cargo test --release -q sprites`).
   2. *Alone*: the object beside a person and its own kind on one small sheet
      (`cargo test --release -q dump_lineup -- --ignored` writes `/tmp/lineup.ppm`; add new kinds of things to it).
   3. *In place*: only the pictures it touches, `node tools/shot_look.js /tmp/look 'farm_summer_noon|tobias'`, cropped and
      enlarged with no smoothing.
   4. *Everything*: the full set once, at the end of the step, for the reviews. After that only what changed, and what
      shares a measure with it.
6. **Reviews by someone else**, never told what you changed, what you meant or what was found before. One agent asks the
   logic question (`logic.md`); a new look or a new place also gets a design agent (`design.md`). Give them contact
   sheets and crops, not every frame at full size.
7. **Prove, fix, recheck.** Check every finding against the code or a crop before touching anything. Fix the cause
   once, not each place it shows. A new agent rechecks what changed and what depends on it.
8. **Ship** with before/after pairs: same seed, day, hour, crop; for objects the line-up.
9. **Learn** (below), in the same pull request.

## Learn
When Leo, a player or a later check finds a mistake these files let through:
1. Find why: a missing question, a wrong measure, or only one part looked at?
2. Write **one general rule** that catches the whole kind, not the case. It goes into `logic.md`; if the drawing caused
   it, also into `design.md` as something to do while drawing.
3. Turn what can be measured into a test, and the measure into a row of `facts.md`.
4. Try the rule and the test on the faulty version. If they do not catch it, write them again.
5. Merge rules that overlap and drop ones that never help. The files stay short: a longer list is read less well.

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
