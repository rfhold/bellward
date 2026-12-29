"""Read local arena JSON lines; use the existing evaluator for paired scores."""

import argparse
import json
from itertools import permutations

from evaluate import combat, require


def summary(rows):
    manifest = policies = None
    groups = {}
    counts = {branch: dict(draws=0, timeouts=0, wins=0, losses=0, wall_us=0, seconds=0)
              for branch in ("old", "new")}
    for row in rows:
        tape = row["tape"]
        branch = row["branch"]
        fixture = tape["fixture"]
        seed, start = fixture["seed"], tuple(fixture["start"])
        sides, ticks = fixture["sides"], fixture["ticks"]
        common = (row["build"], row["seeds"], fixture["scene"], sides, ticks)
        if manifest is None:
            manifest = common
            policies = {}
            teams = tuple(range(1, len(sides) + 1))
            require(len(teams) in (2, 3), "team count")
            require(row["seeds"] and len(set(row["seeds"])) == len(row["seeds"]),
                    "invalid seed list")
        require(common == manifest and row["build"]["schema"] == 1, "manifest mismatch")
        require(seed in row["seeds"] and start in permutations(teams), "unexpected start")
        require(branch in counts and policies.setdefault(branch, tape["policy"]) == tape["policy"],
                "policy mismatch")
        pair = groups.setdefault((seed, start), {})
        require(branch not in pair, "duplicate branch")
        slots = [side for side in start for _ in sides[side - 1]]
        require([p["side"] for p in tape["spawn"]] == slots, "spawn mismatch")
        end = tape["outcome"]
        require([p["side"] for p in end["people"]] == slots, "result mismatch")
        winner = end["winner"]
        frames = tape["frames"]
        require(winner is None or winner in teams, "invalid winner")
        require(0 < len(frames) <= ticks <= 480 and
                all(f["tick"] == i and len(f["pads"]) == len(f["people"]) == len(slots)
                    for i, f in enumerate(frames, 1)), "incomplete tape")
        if tape["timeout"]:
            require(winner is None and len(frames) == ticks, "invalid timeout")
        result = "draw" if winner is None else "win" if winner == 1 else "loss"
        counts[branch][{"draw": "draws", "loss": "losses", "win": "wins"}[result]] += 1
        counts[branch]["timeouts"] += int(tape["timeout"])
        counts[branch]["wall_us"] += tape["wall_us"]
        counts[branch]["seconds"] += end["seconds"]
        pair[branch] = (tape["initial"], tape["spawn"], result,
                        tape["faults"] or len(tape["fallback_ticks"]),
                        [(f["state"], f["pads"]) for f in frames])
        if len(pair) == 2:
            old, new = pair["old"], pair["new"]
            require(old[:2] == new[:2], "initial conditions differ")
            first = next((i for i, (x, y) in enumerate(zip(old[4], new[4]), 1)
                          if x != y), None)
            if first is None and len(old[4]) != len(new[4]):
                first = min(len(old[4]), len(new[4])) + 1
            pair["first_tick"] = first
            for b in counts:
                pair[b] = pair[b][2:4]
    require(manifest and len(groups) == len(manifest[1]) * len(list(permutations(teams)))
            and all("first_tick" in pair for pair in groups.values()), "unmatched trials")
    require(policies["old"] != policies["new"], "identical policies")
    excluded = sorted({seed for (seed, _), pair in groups.items()
                       if any(pair[b][1] for b in counts)})
    rounds = [(seed, b, order, pair[b][0]) for (seed, order), pair in groups.items()
              if seed not in excluded for b in counts]
    return dict(policies=policies, totals=counts, excluded_fault_or_fallback_seeds=excluded,
                paired=combat(teams, rounds) if rounds else None,
                divergence=[dict(seed=seed, start=start, tick=pair["first_tick"])
                            for (seed, start), pair in groups.items()])


def timeline(row, hit=None):
    tape = row["tape"]
    fixture = tape["fixture"]
    complete = None
    if hit is not None:
        contacts = [f["tick"] for f in tape["frames"]
                    if any(t["amount"] > 0 for t in f["touches"])]
        if hit < 1 or hit > len(contacts):
            return
        origin = contacts[hit - 1]
        hz = row["build"]["tick_hz"]
        complete = origin - 5 * hz >= 1 and origin + 3 * hz <= len(tape["frames"])
    for f, decisions in zip(tape["frames"], tape["decisions"], strict=True):
        if hit is not None and not -5 * hz <= f["tick"] - origin <= 3 * hz:
            continue
        sampled = {d["who"]: d for d in decisions}
        yield dict(seed=fixture["seed"], start=fixture["start"], branch=row["branch"],
                   tick=f["tick"], touches=f["touches"],
                    hit_tick=origin if hit is not None else None,
                    full_window=complete,
                   policy=tape["policy"],
                   actors=[dict(name=s["name"], life=s["life"], pad=pad,
                                decision=sampled.get(i), **pose)
                           for i, (s, pad, pose) in enumerate(zip(
                               tape["spawn"], f["pads"], f["people"], strict=True))])


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("results", type=argparse.FileType())
    parser.add_argument("--timeline", action="store_true")
    parser.add_argument("--hit", type=int, help="show the window around this damaging tick (one-based)")
    args = parser.parse_args()
    records = map(json.loads, args.results)
    if args.timeline or args.hit is not None:
        for row in records:
            for tick in timeline(row, args.hit):
                print(json.dumps(tick))
    else:
        print(json.dumps(summary(records), indent=2))
