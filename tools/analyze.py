"""Turn Cozy Farm telemetry into a feedback report.

Usage: python tools/analyze.py [days.csv] [events.log]
Defaults to logs/days.csv (real play) and falls back to logs/headless_days.csv.
Prints per-season summaries plus flagged problems worth fixing next.
"""
import csv
import math
import sys
from collections import Counter, defaultdict
from pathlib import Path

YEAR = 112  # days in a game year (sim::SEASON_DAYS * 4)

ACTS = ["eat", "sleep", "harvest", "plant", "till", "forage", "shelter", "chop", "mine", "craft", "build", "wander", "fish", "sell", "upgrade", "garden", "orchard", "cook", "mill", "whittle"]


def load(path):
    with open(path, newline="", encoding="utf-8") as f:
        rows = list(csv.DictReader(f))
    for r in rows:
        for k, v in r.items():
            try:
                r[k] = float(v)
            except ValueError:
                pass
    return rows


def main():
    days_path = Path(sys.argv[1]) if len(sys.argv) > 1 else Path("logs/days.csv")
    if not days_path.exists() or sum(1 for _ in open(days_path, encoding="utf-8")) < 2:
        days_path = Path("logs/headless_days.csv")
    events_path = Path(sys.argv[2]) if len(sys.argv) > 2 else days_path.with_name(
        "headless_events.log" if "headless" in days_path.name else "events.log")
    rows = load(days_path)
    if not rows:
        print("No days recorded yet.")
        return
    print(f"# Cozy Farm report: {days_path} ({len(rows)} days)\n")

    print("## Time use (% of day, all days)")
    tot = Counter()
    for r in rows:
        for a in ACTS:
            tot[a] += r.get(f"t_{a}", 0)
    total = sum(tot.values()) or 1
    for a, t in tot.most_common():
        print(f"  {a:<8} {100 * t / total:5.1f}%")

    late = rows[30:]
    if late:
        lt = Counter()
        for r in late:
            for a in ACTS:
                lt[a] += r.get(f"t_{a}", 0)
        ltotal = sum(lt.values()) or 1
        top = ", ".join(f"{a} {100 * t / ltotal:.0f}%" for a, t in lt.most_common(4))
        print(f"\n## Late game (day 31+, {len(late)} days): {top}")

    print("\n## By season")
    by = defaultdict(list)
    for r in rows:
        by[r["season"]].append(r)
    for season, rs in by.items():
        n = len(rs)
        harvest = sum(r["harvested_today"] for r in rs) / n
        rot = sum(r["rotted_today"] for r in rs) / n
        minf = min(r["min_food"] for r in rs)
        stock = rs[-1]["carrots"] + rs[-1]["potatoes"] + rs[-1]["eggs"] + rs[-1].get("fish", 0)
        print(f"  {season:<9} days={n:<3} harvest/day={harvest:5.1f} rot/day={rot:4.1f} min_food={minf:3.0f} end_stock={stock:.0f}")

    # Year by year (YEAR days, 4 seasons of 28): shows whether later years stall (coins, buildings, harvest pace).
    print("\n## By year")
    for y in range(0, len(rows), YEAR):
        ys = rows[y:y + YEAR]
        h = sum(r["harvested_today"] for r in ys) / len(ys)
        print(f"  Year {y // YEAR + 1}: days={len(ys):<3} harvest/day={h:5.1f} end_coins={ys[-1]['coins']:.0f} buildings={ys[-1]['buildings']:.0f} min_food={min(r['min_food'] for r in ys):.0f}")

    # Variety: how evenly awake time spreads over actions (1.0 = perfectly even), and the goal timeline.
    awake = {a: t for a, t in tot.items() if a != "sleep" and t > 0}
    at = sum(awake.values()) or 1
    ent = -sum(t / at * math.log(t / at) for t in awake.values()) / math.log(len(ACTS) - 1)
    goals = [f"{int(r['day'])}" for i, r in enumerate(rows) if i and r.get("house", 0) > rows[i - 1].get("house", 0)]
    print(f"\n## Variety and goals\n  action variety (awake) {ent:.2f}; coin goals reached on days {', '.join(goals) or '-'}")
    if "orders_done" in rows[-1]:
        end = rows[-1]
        print(f"  village orders delivered {end['orders_done']:.0f}, meals in the kitchen {end.get('meals', 0):.0f}, decor {end.get('decor', 0):.0f}")

    print("\n## Findings")
    findings = []
    last = rows[-1]
    rot_total = sum(r["rotted_today"] for r in rows)
    harv_total = sum(r["harvested_today"] for r in rows) or 1
    if rot_total / harv_total > 0.1:
        findings.append(f"Rot is high: {rot_total:.0f} rotted vs {harv_total:.0f} harvested "
                        f"({100 * rot_total / harv_total:.0f}%). Field grows faster than the farmer can harvest.")
    stock = last["carrots"] + last["potatoes"] + last["eggs"] + last.get("fish", 0)
    if stock > 100:
        findings.append(f"Economy too easy: {stock:.0f} food items stored at the end. Survival pressure is gone.")
    if min(r["min_food"] for r in rows) < 10:
        findings.append("Farmer nearly starved at least once (min_food < 10).")
    if last["faints"] > 0:
        findings.append(f"Farmer fainted {last['faints']:.0f} times.")
    if 100 * tot["wander"] / total > 10:
        findings.append(f"Idle wandering is {100 * tot['wander'] / total:.0f}% of the time: the AI runs out of useful work.")
    if 100 * tot["sleep"] / total > 45:
        findings.append(f"Sleeping takes {100 * tot['sleep'] / total:.0f}% of the time.")
    done_day = next((r["day"] for r in rows if r["buildings"] >= 10 and r.get("house", 3) >= 3), None)
    late = rows[-14:]
    late_goal_time = sum(r.get("t_orchard", 0) + r.get("t_garden", 0) + r.get("t_build", 0) + r.get("t_upgrade", 0) for r in late)
    if done_day and late_goal_time == 0:
        findings.append(f"All buildings finished by day {done_day:.0f}; the last 14 days had no goal work (orchard, garden, building).")
    top, top_t = tot.most_common(1)[0]
    if top not in ("sleep",) and 100 * top_t / total > 35:
        findings.append(f"One activity ({top}) takes {100 * top_t / total:.0f}% of the time: the day lacks variety.")
    if last["farm_lvl"] >= 10 and rows[len(rows) // 3]["farm_lvl"] >= 10:
        findings.append("Farming skill maxes out in the first third of the run; progression ends early.")
    # Goals: the day the last coin goal (house, tools, flag, vane, decor) was reached, and idle coins after it.
    ups = [r.get("house", 0) for r in rows]
    last_goal_day = next((r["day"] for r in rows if r.get("house", 0) == ups[-1]), None)
    idle_days = len(rows) - (last_goal_day or len(rows))
    if idle_days > 10 and last["coins"] > 150:
        findings.append(f"No coin goal since day {last_goal_day:.0f} ({idle_days:.0f} days) and {last['coins']:.0f} coins unspent: add a coin sink.")
    # Year-2 farming stall is a problem, not a note, once orders exist to drive it.
    for y in range(YEAR, len(rows) - YEAR + 1, YEAR):
        ys = rows[y:y + YEAR]
        if sum(r["harvested_today"] for r in ys) / len(ys) < 1.0 and "orders_done" in ys[-1]:
            findings.append(f"Year {y // YEAR + 1}: farming stalled although village orders exist.")
    for f in findings or ["No problems flagged."]:
        print(f"- {f}")

    # Notes are informational (not problems): things worth a look when planning the next change.
    notes = []
    for y in range(YEAR, len(rows) - YEAR + 1, YEAR):
        ys = rows[y:y + YEAR]
        h = sum(r["harvested_today"] for r in ys) / len(ys)
        if h < 1.0:
            notes.append(f"Year {y // YEAR + 1}: farming has stalled ({h:.1f} harvests/day); the larder stays full.")
    if notes:
        print("\n## Notes")
        for n in notes:
            print(f"- {n}")

    if events_path.exists():
        print(f"\n## Most common events ({events_path.name})")
        kinds = Counter()
        for line in open(events_path, encoding="utf-8"):
            msg = line.split(": ", 1)[-1].strip()
            kinds["".join(c for c in msg if not c.isdigit())] += 1
        for msg, n in kinds.most_common(8):
            print(f"  {n:4}x {msg}")


if __name__ == "__main__":
    main()
