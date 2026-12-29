"""Synthetic observations. IDs have no correspondence to a world or account."""

COINS = [
    ("skeleton", "loot", 7, 7),
    ("zombie", "loot", 3, 3),
    ("vampire", "loot", 5, 5),
    ("sale1", "sale", 12, 0),
    ("shift", "wage", 6, 0),
    ("shop", "store", 9, -9),
    ("ground", "drop", 4, 0),
    ("expiry", "cleanup", 4, -4),
]
TOTALS = [119, 122, 127, 127, 127, 118, 118, 114]
BEFORE = ((100, 0, 4), (12, 0, 0))
AFTER = ((112, 0, 3), (0, 0, 1))
SALE = COINS[3]

# Trace, accepted IDs and new idle turns for branch A.
QUESTION = ([("A", "Q1", "wake"), ("A", "Q1", "wake"),
             ("A", "R1", "wake"), ("A", "R2", "wake")],
            ["Q1", "R1", "R2"], ["Q1", "R1", "R2"])
DEPOSITS = ([("A", i, "record") for i in range(11)], list(range(11)), [])
BUSY = ([("A", "warning", "steer"), ("A", "report", "queue")],
        ["warning", "report"], [])
PAUSE = ([("A", "reconnect", "paused"), ("A", "midnight", "paused"),
          ("A", "resume", "wake")], ["resume"], ["resume"])
VOICE = ([("A", "utterance1", "wake"), ("A", "utterance1", "wake"),
          ("A", "utterance2", "wake")], ["utterance1", "utterance2"],
         ["utterance1", "utterance2"])
FORK = ([("B", "reply", "wake"), ("A", "reply", "wake"),
         ("B", "private", "record")], ["reply"], ["reply"])

# Each matching key fixes seed, opening swords, customer schedule, distance and threat.
RAID = (11, 4, "noon", 20, "raid")
QUIET = (12, 4, "noon", 20, "quiet")
EMPLOYER = (13, 4, "noon", 20, "employer")
RAIDS = [
    (RAID, "none", 12, 0, 2, 90),
    (RAID, "late", 12, 6, 1, 40),
    (RAID, "early", 12, 6, 0, 10),
    (QUIET, "none", 12, 0, 0, 0),
    (QUIET, "late", 12, 0, 0, 0),
    (QUIET, "early", 12, 6, 0, 0),
    (EMPLOYER, "none", 12, 0, 1, 30),
    (EMPLOYER, "late", 12, 0, 1, 30),
    (EMPLOYER, "early", 12, 6, 1, 20),
]


def report(aggressor, arrival, decision, pursuit):
    return dict(warning=True, forced_attack=False, aggressor=aggressor,
                damage=10, alarm=12, arrival=arrival, decision=decision, pursuit=pursuit)


REPORTS = {
    ("raid", "none"): report("raid", None, "absent", False),
    ("raid", "late"): report("raid", 24, "escort", False),
    ("raid", "early"): report("raid", 5, "defend", True),
    ("employer", "none"): report("employer", None, "absent", False),
    ("employer", "late"): report("employer", None, "refused", False),
    ("employer", "early"): report("employer", 4, "negotiate", False),
}
for hire in ("none", "late", "early"):
    REPORTS["quiet", hire] = dict(warning=True, forced_attack=False, damage=None)

OPEN_INCIDENTS = ("rapid attacks", "two helpers", "delayed damage", "friendly fire",
                  "reciprocal kills")

# Named possibilities, never applied by the evaluator.
OPEN = {
    "kill": ("attack +2 / kill +3", "prior provocation then +2 / unprovoked +3"),
    "hits": ("per attack", "per incident"),
    "opposite": ("one step", "mirrored award"),
    "death": ("red only", "either side toward neutral"),
    "runes": ("primary grant", "recursive grant"),
}
