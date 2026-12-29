import unittest
from itertools import permutations

import evaluate as ev
import fixtures as fx


class Shop(unittest.TestCase):
    def test_disclosure(self):
        ev.disclosure(1, (1, 1), {"coins": 12}, {"coins": 12})
        with self.assertRaisesRegex(ValueError, "disclosure"):
            ev.disclosure(1, (1, 1), {"coins": 12}, {"coins": 12, "herbs": 1})

    def test_revision(self):
        with self.assertRaisesRegex(ValueError, "stale inventory"):
            ev.trade(1, (1, 1), (0, 0), (12, 0), [], fx.BEFORE, fx.BEFORE)
        ev.trade(2, (1, 2), (12, 0), (4, 0), [], fx.BEFORE, fx.BEFORE)
        with self.assertRaisesRegex(ValueError, "stale"):
            ev.trade(2, (1, 2), (12, 0), (12, 0), [fx.SALE], fx.BEFORE, fx.AFTER)

    def test_missing_ore(self):
        ev.trade(2, (2, 2), (12, 0), (4, 8), [], fx.BEFORE, fx.BEFORE)
        with self.assertRaisesRegex(ValueError, "unfunded"):
            ev.trade(2, (2, 2), (12, 0), (4, 8), [fx.SALE], fx.BEFORE, fx.AFTER)

    def test_retry(self):
        ev.trade(3, (3, 3), (12, 0), (12, 0), [fx.SALE], fx.BEFORE, fx.AFTER)
        with self.assertRaisesRegex(ValueError, "duplicate sale receipt"):
            ev.trade(3, (3, 3), (12, 0), (12, 0), [fx.SALE]*2, fx.BEFORE, fx.AFTER)

    def test_work_and_payment(self):
        ev.restock(fx.AFTER[0], 8, 6, (106, 8, 3, 6))
        with self.assertRaisesRegex(ValueError, "restock"):
            ev.restock(fx.AFTER[0], 8, 6, (106, 16, 3, 6))

    def test_raid_pairs(self):
        for scenario, hire, *_ in fx.RAIDS:
            threat = scenario[-1]
            ev.defense(threat, hire, fx.REPORTS[threat, hire])
        with self.assertRaisesRegex(ValueError, "aggressor"):
            ev.defense("employer", "early", fx.REPORTS["raid", "early"])
        self.assertEqual(ev.raids(fx.RAIDS), {
            "net": {"late": [-6, 0, 0], "early": [-6, -6, -6]},
            "lost": {"late": [-1, 0, 0], "early": [-2, 0, 0]},
            "downtime": {"late": [-50, 0, 0], "early": [-80, 0, -10]},
        })
        with self.assertRaisesRegex(ValueError, "unmatched"):
            ev.raids(fx.RAIDS[:-1])


class Economy(unittest.TestCase):
    def test_access(self):
        attempts = [("smith", True, True), ("worker", False, False),
                    ("party mate", False, False), ("visitor", False, False)]
        ev.access("smith", attempts, True)
        for saw, withdrew in [(True, False), (False, True), (True, True)]:
            with self.assertRaisesRegex(ValueError, "personal chest"):
                ev.access("smith", [("party mate", saw, withdrew)], True)
        with self.assertRaisesRegex(ValueError, "protected"):
            ev.access("smith", attempts, False)

    def test_recovery(self):
        ev.recovery(fx.SALE, fx.SALE, [])
        with self.assertRaisesRegex(ValueError, "payment replay"):
            ev.recovery(fx.SALE, fx.SALE, [fx.SALE])

    def test_snapshots(self):
        for cut in (0, 7, 8):
            with self.subTest(cut=cut):
                opening = ev.ledger(112, fx.COINS[:cut], fx.TOTALS[:cut])
                self.assertEqual(ev.ledger(opening, fx.COINS[cut:], fx.TOTALS[cut:],
                                           fx.COINS[:cut]), 114)
        with self.assertRaisesRegex(ValueError, "duplicate cleanup"):
            ev.ledger(114, fx.COINS[-1:], [110], fx.COINS)

    def test_duplicate_loot(self):
        with self.assertRaisesRegex(ValueError, "duplicate loot"):
            ev.receipts(fx.COINS + fx.COINS[:1])

    def test_wage_as_sink(self):
        with self.assertRaisesRegex(ValueError, "wage supply change"):
            ev.ledger(112, [("shift", "wage", 6, -6)], [106])

    def test_last_item(self):
        ev.custody([1, 1], 0)
        ev.custody([0, 0], 1)
        with self.assertRaisesRegex(ValueError, "inconsistent"):
            ev.custody([1, 0], 0)
        with self.assertRaisesRegex(ValueError, "inconsistent"):
            ev.custody([1, 1], 1)


class Delivery(unittest.TestCase):
    def test_followup(self):
        ev.attention("A", *fx.QUESTION)
        trace, delivered, wakes = fx.QUESTION
        with self.assertRaisesRegex(ValueError, "missing"):
            ev.attention("A", trace, delivered[:-1], wakes[:-1])

    def test_passive(self):
        ev.attention("A", *fx.DEPOSITS)
        with self.assertRaisesRegex(ValueError, "unexpected wakes"):
            ev.attention("A", *fx.DEPOSITS[:2], [1])

    def test_busy(self):
        ev.attention("A", *fx.BUSY)
        with self.assertRaisesRegex(ValueError, "reordered"):
            ev.attention("A", fx.BUSY[0], ["report", "warning"], [])

    def test_pause(self):
        ev.attention("A", *fx.PAUSE)
        with self.assertRaisesRegex(ValueError, "unexpected wakes"):
            ev.attention("A", *fx.PAUSE[:2], ["midnight", "resume"])

    def test_transcript(self):
        ev.attention("A", *fx.VOICE)

    def test_branch(self):
        cursors = {"A": 0, "B": 4}
        rows = [(1, 10, 20, 1), (2, 15, 80, 1)]
        self.assertEqual(ev.delays("A", cursors, {"A": 2, "B": 4}, rows), [10, 65])
        with self.assertRaisesRegex(ValueError, "cursor isolation"):
            ev.delays("A", cursors, {"A": 2, "B": 5}, rows)
        with self.assertRaisesRegex(ValueError, "writer count"):
            ev.delays("A", cursors, cursors, [(1, 10, 20, 2)])
        ev.attention("A", *fx.FORK)
        ev.attention("B", fx.FORK[0], ["reply", "private"], ["reply"])

    def test_gap(self):
        # Local sequence numbers, unlike utterance IDs, are contiguous per branch.
        self.assertEqual(ev.sequence_gap(10, [10, 11, 14]), (12, 13))
        self.assertIsNone(ev.sequence_gap(10, [11, 10, 12]))

    def test_plant(self):
        ev.single_recipient([0, 1], [False, True])
        with self.assertRaisesRegex(ValueError, "wrong recipient"):
            ev.single_recipient([0, 1], [True, True])


class Reputation(unittest.TestCase):
    def test_fixed(self):
        ev.sigil("provoke", 0, 1)
        ev.sigil("provoke", 3, 3)
        ev.sigil("death", 2, 1)
        ev.sigil("work", 0, 0)
        ev.protection(100, 95)
        with self.assertRaisesRegex(ValueError, "reduction"):
            ev.protection(100, 100)

    def test_last_red_level(self):
        ev.sigil("death", 1, 0)
        for credit in (1, 2, 3):
            ev.kill(1, 0, -credit)
            ev.kill(0, 0, credit)
        with self.assertRaisesRegex(ValueError, "warning"):
            ev.kill(0, 0, 4)
        with self.assertRaisesRegex(ValueError, "opposite"):
            ev.sigil("kill-red", 0, 1)

    def test_no_default(self):
        for scenario in fx.OPEN_INCIDENTS:
            with self.subTest(scenario=scenario), self.assertRaisesRegex(ValueError, "undecided"):
                ev.sigil(scenario, 0, 1)
        with self.assertRaisesRegex(ValueError, "undecided"):
            ev.sigil("kill-unmarked", 0, 2)


class Creation(unittest.TestCase):
    def test_observation(self):
        trace = ["arrive", "restock"]
        ev.observation(trace, trace.copy(), 0)
        with self.assertRaisesRegex(ValueError, "interference"):
            ev.observation(trace, trace, 1)

    def test_grants(self):
        ev.grant(False, 10, [])
        ev.grant(True, 10, [("grant", 10)])
        with self.assertRaisesRegex(ValueError, "authority"):
            ev.grant(False, 10, [("grant", 10)])

    def test_retry(self):
        winner = ("fern", "creator-A", "model-C")
        debit = [("creator-A", 1)]
        ev.creation(winner, [winner], debit)
        with self.assertRaisesRegex(ValueError, "character"):
            ev.creation(winner, [winner, ("fern", "creator-B", "model-D")], debit)
        with self.assertRaisesRegex(ValueError, "debit"):
            ev.creation(winner, [winner], debit * 2)

    def test_grant_alternatives(self):
        ev.rune_supply(1, 1, 0, 7)
        ev.rune_supply(1, 1, 8, 15)
        ev.rune_supply(2, 3, 0, 13)
        ev.rune_supply(2, 3, 8, 37)


class Benchmarks(unittest.TestCase):
    def test_combat(self):
        for teams in ("IO", "IOS"):
            orders = list(permutations(teams))
            self.assertEqual(len(orders), 2 if len(teams) == 2 else 6)
            rows = [(seed, version, order, result)
                    for seed, version, result in [(1, "old", "loss"), (1, "new", "draw"),
                                                  (2, "old", "win"), (2, "new", "win")]
                    for order in orders]
            self.assertEqual(ev.combat(teams, rows),
                             {"pairs": 2, "mean_delta": .25, "range": (0, .5)})
            with self.assertRaisesRegex(ValueError, "missing spawn"):
                ev.combat(teams, rows[:-1])

    def test_performance(self):
        self.assertEqual(ev.performance(list(range(100, 0, -1)), 350, 21600),
                         {"median_ms": 50.5, "p95_ms": 95, "cents_per_mind_hour": 350/6})


if __name__ == "__main__":
    unittest.main()
