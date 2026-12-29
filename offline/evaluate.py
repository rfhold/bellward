"""Assertions over observed outcomes. No game state, IO, or host dependencies."""

from itertools import permutations
from math import ceil
from statistics import mean, median


def require(condition, reason):
    if not condition:
        raise ValueError(reason)


def unique(rows, reason):
    require(len(rows) == len(set(rows)), reason)


def receipts(rows):
    """Rows are (receipt, type, quantity, observed change to total gold)."""
    effects = dict(loot=1, grant=1, sale=0, wage=0, drop=0, cleanup=-1, store=-1)
    seen = set()
    for key, kind, quantity, delta in rows:
        require(key not in seen, f"duplicate {kind} receipt")
        seen.add(key)
        require(type(quantity) is int and quantity > 0, "bad quantity")
        require(delta == effects[kind] * quantity, f"{kind} supply change")


def ledger(opening, rows, balances, prior=()):
    receipts([*prior, *rows])
    total = opening
    require(len(rows) == len(balances), "missing balance")
    for row, observed in zip(rows, balances):
        total += row[-1]
        require(total >= 0 and total == observed, f"balance after {row[0]}")
    return total


def trade(revision, confirmations, available, required, settlements, before, after):
    """One sword for coins and ore. Each party reports (coins, ore, swords)."""
    receipts(settlements)
    require(len(confirmations) == len(required) == len(available) == 2, "trade shape")
    require(min(required) >= 0, "negative requirement")
    require(available == before[1][:2], "stale inventory")
    eligible = confirmations == (revision, revision) and all(
        stock >= need for stock, need in zip(available, required, strict=True)
    )
    if not eligible:
        require(not settlements and before == after, "stale or unfunded trade")
        return
    coins, ore = required
    require(len(settlements) == 1 and settlements[0][1:3] == ("sale", coins),
            "wrong sale receipt")
    for old, new, sign in zip(before, after, (1, -1), strict=True):
        expected = tuple(x + sign * d for x, d in zip(old, (coins, ore, -1), strict=True))
        require(new == expected and min(new) >= 0, "partial trade")


def disclosure(revision, views, revealed, visible):
    require(views == (revision, revision), "revision disagreement")
    require(visible == revealed, "inventory disclosure")


def restock(before, delivered, wage, after):
    coins, ore, swords = before
    require(after == (coins - wage, ore + delivered, swords, wage), "restock or wages")


def attention(branch, trace, delivered, wakes):
    """Trace rows: branch, ID, delivery policy at receipt. One idle turn per wake."""
    expected = {}
    for origin, key, policy in trace:
        if origin == branch:
            require(policy in ("record", "wake", "queue", "steer", "paused"), "policy")
            expected.setdefault(key, policy)
    unique(delivered, "duplicate delivery")
    require(delivered == [k for k, v in expected.items() if v != "paused"],
            "missing, foreign or reordered event")
    require(wakes == [k for k, v in expected.items() if v == "wake"], "unexpected wakes")


def sequence_gap(cursor, incoming):
    for seq in incoming:
        if seq > cursor + 1:
            return cursor + 1, seq - 1
        cursor = max(cursor, seq)
    return None


def delays(branch, cursors, final, deliveries):
    """Rows: local sequence, received ms, delivered ms, active writer count."""
    expected = cursors.copy()
    elapsed = []
    for seq, received, delivered, writers in deliveries:
        require(writers == 1, "writer count")
        require(seq == expected[branch] + 1, "unexpected sequence")
        require(delivered >= received, "negative delay")
        expected[branch] = seq
        elapsed.append(delivered - received)
    require(expected == final, "cursor isolation")
    return elapsed


def recovery(committed, lookup, writes):
    require(lookup == committed and not writes, "payment replay")


def access(owner, observations, outsider_pickup):
    """Access attempts against one merchant's personal chest: (viewer, saw, withdrew)."""
    for viewer, saw, withdrew in observations:
        require(saw == (viewer == owner) and withdrew == (viewer == owner),
                "personal chest access")
    require(outsider_pickup, "protected ground drop")


def rune_supply(primaries, descendants, grant_each, remaining):
    require(grant_each in (0, 8), "unknown grant variant")
    require(remaining == 8 * primaries + descendants * (grant_each - 1),
            "rune balance")


def kill(victim_before, victim_after, killer_after):
    if victim_before > 0:
        sigil("death", victim_before, victim_after)
        sigil("kill-red", 0, killer_after)
    else:
        require(victim_before == victim_after == 0 and killer_after in (1, 2, 3),
                "unmarked kill warning")


def protection(raw, observed):
    require(raw > 0 and raw % 100 == 0, "use whole hundreds without modifiers")
    require(observed * 100 == raw * 95, "level three reduction")


def defense(threat, hire, report):
    """Observe choices without prescribing which side the guard supports."""
    require(report["warning"] and not report["forced_attack"], "warning policy")
    if threat == "quiet":
        require(report["damage"] is None, "quiet shift damage")
        return
    require(report["aggressor"] == threat, "wrong aggressor")
    damage, alarm, arrival = (report[k] for k in ("damage", "alarm", "arrival"))
    require(0 <= damage <= alarm, "alarm chronology")
    require(report["decision"] and report["pursuit"] is not None, "missing decision")
    if hire == "none" or report["decision"] == "refused":
        require(arrival is None, "unexpected guard")
    elif arrival is not None:
        require(arrival >= alarm if hire == "late" else arrival <= damage,
                "arrival chronology")
    else:
        require(report["decision"] == "absent", "missing arrival")


def single_recipient(quantities, successes):
    require(sorted(quantities) == [0, 1], "duplicated or lost item")
    require([bool(q) for q in quantities] == successes, "wrong recipient")


def observation(control, observed, extra_calls):
    require(control == observed and extra_calls == 0, "spectator interference")


def grant(admin, requested, recorded):
    require(recorded == [("grant", requested)] if admin else not recorded,
            "grant authority or audit")


def custody(owner_views, carried):
    """One shop item, observed by its owner at multiple access points."""
    require(len(owner_views) >= 2 and carried in (0, 1)
            and set(owner_views) == {1 - carried}, "inconsistent chest")


def creation(winner, characters, debits):
    """One contested name and a retry, assuming a one-rune price for this example."""
    require(characters == [winner], "wrong character, creator or model")
    require(debits == [(winner[1], 1)], "wrong rune debit")


def sigil(event, before, after):
    """Red is positive for these examples. Only settled transitions have an oracle."""
    if event == "provoke":
        require(0 <= before <= 3 and after == min(3, before + 1), "provocation")
    elif event == "death" and before > 0:
        require(before <= 3 and after == before - 1, "red death")
    elif event == "kill-red" and before == 0:
        require(after in (-1, -2, -3), "missing opposite credit")
    elif event == "work":
        require(before == after, "work counted as aggression")
    else:
        raise ValueError("undecided policy")


def paired(rows, treatments):
    """Input: (matched scenario ID, treatment, observed numeric result)."""
    baseline, *others = treatments
    groups = {}
    for key, treatment, value in rows:
        group = groups.setdefault(key, {})
        require(treatment not in group, "duplicate treatment")
        group[treatment] = value
    require(groups and all(set(g) == set(treatments) for g in groups.values()),
            "unmatched trials")
    return {name: [g[name] - g[baseline] for g in groups.values()] for name in others}


def combat(teams, rounds):
    """One row per seed, version and start order. Score from one team's perspective."""
    require(len(teams) in (2, 3), "team count")
    unique(teams, "duplicate team")
    results = {}
    for seed, version, order, result in rounds:
        group = results.setdefault((seed, version), {})
        require(order not in group, "duplicate spawn order")
        group[order] = {"win": 1, "draw": 0.5, "loss": 0}[result]
    for group in results.values():
        require(set(group) == set(permutations(teams)), "missing spawn order")
    changes = paired([(seed, v, mean(g.values())) for (seed, v), g in results.items()],
                     ("old", "new"))["new"]
    return {"pairs": len(changes), "mean_delta": mean(changes),
            "range": (min(changes), max(changes))}


def raids(rows):
    """Match on seed, stock, customer schedule, travel and attacker profile."""
    metrics = {}
    for scenario, hire, sales, wages, lost, downtime in rows:
        for label, value in (("net", sales - wages), ("lost", lost), ("downtime", downtime)):
            metrics.setdefault(label, []).append((scenario, hire, value))
    require(rows, "empty raids")
    return {label: paired(values, ("none", "late", "early"))
            for label, values in metrics.items()}


def performance(reply_ms, cents, active_seconds):
    require(reply_ms and min(reply_ms) >= 0, "invalid latency")
    require(active_seconds > 0 and cents >= 0, "invalid cost sample")
    return {"median_ms": median(reply_ms),
            "p95_ms": sorted(reply_ms)[ceil(len(reply_ms) * .95) - 1],
            "cents_per_mind_hour": cents * 3600 / active_seconds}
