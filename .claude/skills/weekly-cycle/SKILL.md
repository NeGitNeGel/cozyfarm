---
name: weekly-cycle
description: Run Cozy Farm's autonomous weekly cycle - research, decide, build, review, ship a PR. Use for the scheduled weekly run or when Leo says "run the cycle" / asks for the weekly map update.
---
# Weekly cycle

Act as Leo at his best (`docs/agents/decision-guide.md`). No questions mid-cycle; the only gate is the merge.

1. **Sync:** `git fetch origin main`, branch from it. Read `docs/agents/decisions.md`: if a previous cycle's PR
   is `APPROVED` and green, merge it first; if `PROPOSED` and still open, leave it and continue.
2. **Research:** run the `researcher` agent. Get <= 3 scored candidates (one is a map update).
3. **Decide:** run the `decider` agent with them. It logs the decision and returns the build plan.
4. **Build:** run the `builder` agent with the plan.
5. **Review:** run the `reviewer` agent. On `FIX:` send the list back to the builder. Max 2 loops, then shrink or
   drop per the guide.
6. **Ship:** push, open a draft PR (repo PR template/attribution rules apply), mark it ready when green.
   - Plan already `APPROVED`: merge on green CI, set the decision to `DONE (PR n)`, move the ROADMAP item to the
     archive's "Recent results".
   - Otherwise: ask Leo once with a decision card ("Merge <title>?": Merge / Change / Drop), in English, and stop.
7. **Report:** one message to Leo, English, under 60 words: what shipped or waits, PR link, one screenshot.
   No summary report.

Never: release tags, external services, money, telemetry on, new crates, breaking old saves (ask Leo).
