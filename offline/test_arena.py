import unittest
from itertools import permutations

from arena import summary, timeline


def batch():
    for start in permutations((1, 2, 3)):
        people = [dict(side=s) for s in start]
        for branch in ("old", "new"):
            yield dict(build=dict(schema=1), seeds=[73], branch=branch, tape=dict(
                fixture=dict(scene="field", seed=73, start=start, sides=[["fighter"]] * 3,
                             ticks=1),
                policy=branch, spawn=people, initial="same", faults=0, fallback_ticks=[],
                frames=[dict(tick=1, pads=[branch] * 3, people=people, state=branch)],
                timeout=False, wall_us=1, outcome=dict(
                    winner=1 if branch == "new" else 3, people=people, seconds=1/60)))


class TrialReader(unittest.TestCase):
    def test_timeline_has_an_explicit_gap(self):
        row = next(batch())
        row["build"]["tick_hz"] = 60
        row["tape"]["frames"][0]["people"] = [{} for _ in row["tape"]["spawn"]]
        for i, actor in enumerate(row["tape"]["spawn"]):
            actor.update(name=str(i), life=i)
        row["tape"]["frames"][0]["touches"] = [dict(amount=1)]
        row["tape"]["decisions"] = [[dict(who=1)]]
        tick, = timeline(row, 1)
        self.assertFalse(tick["full_window"])
        self.assertIsNone(tick["actors"][0]["decision"])
        self.assertEqual(tick["actors"][1]["decision"]["who"], 1)
        self.assertEqual(list(timeline(row, 2)), [])

    def test_complete(self):
        score = summary(batch())
        self.assertEqual(score["paired"], dict(pairs=1, mean_delta=1, range=(1, 1)))
        self.assertEqual([d["tick"] for d in score["divergence"]], [1] * 6)

    def test_incomplete(self):
        rows = list(batch())
        for invalid in ([], rows[:-1], rows[2:], rows + rows[:1]):
            with self.assertRaises(ValueError):
                summary(invalid)

    def test_fallback_removes_whole_seed(self):
        rows = list(batch())
        rows[0]["tape"]["fallback_ticks"] = [1]
        self.assertIsNone(summary(rows)["paired"])

    def test_mismatched_seed_and_start(self):
        rows = list(batch())
        rows[0]["tape"]["initial"] = "other"
        with self.assertRaisesRegex(ValueError, "initial"):
            summary(rows)
