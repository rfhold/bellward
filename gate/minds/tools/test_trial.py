import io
import json
from pathlib import Path
import runpy
import unittest


trial = runpy.run_path(str(Path(__file__).with_name("trial.py")))
roster, report = trial["roster"], trial["report"]
ROWS = [dict(name=name, group=group) for name, group in zip(
    ("Reed", "Dawn", "Pine", "Dale", "Oak", "Sky", "Lake"),
    ("levelers", "fighters", "fighters", "makers", "explorers", "free", "free"))]
START = dict(event="start", rate=60, version=1, places=["Keep", "Mill", "Gate"])
FINISH = dict(event="finish", unexplained=0)
POS = dict(x=2.5, z=-3)
SOURCE = dict(by="Dawn", cause="Strike", via="bolt", weapon="Ivory wand", skill="Arcana", level=7)
UNKNOWN = dict(by="unknown", cause="unexplained", via="unknown", weapon=None, skill=None, level=None)


def join(name, tick=0, **levels):
    return dict(event="join", tick=tick, who=name, mob=None, hp=100, levels=levels, **POS)


def fatal(who="Pine", amount=100, **changes):
    source = dict(SOURCE, **changes)
    return (dict(event="hurt", who=who, amount=amount, **source),
            dict(event="death", who=who, **source, **POS))


def log(*rows):
    lines = []
    tick = 0
    for i, row in enumerate(rows, 1):
        tick = row.get("tick", tick)
        lines.append(json.dumps({"seq": i, "tick": tick, **row}))
    return io.StringIO("\n".join(lines))


class TestRoster(unittest.TestCase):
    def test_sizes(self):
        names = set()
        for size, counts in [(25, [8, 6, 6, 3, 2]), (50, [15, 13, 12, 5, 5]),
                             (100, [30, 25, 25, 10, 10])]:
            rows = roster(size)
            self.assertEqual(rows, roster(size))
            self.assertEqual(len(rows), size)
            self.assertEqual({row["kit"] for row in rows}, {"fighter", "healer", "guard"})
            for group, count in zip(("levelers", "fighters", "makers", "explorers", "free"), counts):
                members = [row for row in rows if row["group"] == group]
                self.assertEqual(len(members), count)
                self.assertGreater(len({r["ideal"] for r in members}), 1)
                if group != "free":
                    self.assertGreater(len({r["task"] for r in members}), 1)
            for row in rows:
                self.assertEqual(set(row), {"name", "group", "ideal", "task", "kit"})
                self.assertRegex(row["name"], r"^[A-Za-z]{1,24}$")
                self.assertNotIn(row["name"].lower(), names)
                names.add(row["name"].lower())
                self.assertNotRegex(" ".join(row.values()).lower(), r"\b(ai|bot|human|player|npc)\b")
                self.assertLessEqual(len(row["task"]), 600)
                if row["group"] == "free":
                    self.assertEqual(row["task"], "")
                else:
                    self.assertIn("refuse", row["task"])


class TestReport(unittest.TestCase):
    def test_active_time_by_skill(self):
        data = log(START, join("Reed", 60, Forestry=1, Health=2),
                   dict(event="level", who="Reed", tick=120, skill="Forestry", level=2),
                   dict(event="leave", who="Reed", tick=150),
                   join("Reed", 750, Forestry=2, Health=2),
                   dict(event="level", who="Reed", tick=780, skill="Health", level=3),
                   dict(event="level", who="Reed", tick=840, skill="Forestry", level=5),
                   dict(event="leave", who="Reed", tick=900),
                   join("Reed", 1200, Forestry=5, Health=3), dict(FINISH, tick=1260))
        out = report(ROWS, data)
        self.assertIn("Reed (5.000s)", out)
        self.assertIn("Forestry 1->2 1.000s", out)
        self.assertIn("Health 2->3 2.000s", out)
        self.assertIn("Forestry 2->5 jump 2.000s", out)

    def test_fighter_deaths(self):
        rise = dict(event="rise", who="Pine", hp=90)
        out = report(ROWS, log(
            START, join("Pine"), join("Dawn"), join("Dale"),
            dict(join("wolf#3"), mob="wolf"), dict(join("wolf#2"), mob="wolf"),
            dict(event="hurt", who="Pine", amount=10, **SOURCE), *fatal(amount=90),
            rise, *fatal(amount=90), rise, *fatal(amount=90, by="Dale"),
            rise, *fatal(amount=90, by="wolf#2"), rise,
            *fatal("Dale"), *fatal("wolf#3"), *fatal("Dawn"),
            dict(rise, who="Dawn"), *fatal("Dawn", 90, by="Pine", cause="blow", via="hand",
                                          weapon=None, skill=None, level=None), FINISH))
        self.assertIn("Ivory wand / Strike / bolt / Arcana / 7: 2", out)
        self.assertIn("- / blow / hand / - / -: 1", out)
        self.assertIn("wins: 2", out)
        self.assertIn("death: 4", out)

    def test_invalid_deaths(self):
        for body in (join("Pine"), dict(join("wolf#3"), mob="wolf"), join("Other")):
            who = body["who"]
            hit, death = fatal(who)
            leave = dict(event="leave", who=who)
            rise = dict(event="rise", who=who, hp=75)
            heal = dict(hit, event="heal", amount=75)
            for rows in ((death,), (hit,), (hit, death, death), (hit, death, hit, death),
                         (dict(hit, amount=10), death), (dict(hit, amount=110), death),
                         (hit, dict(death, tick=1)), (hit, dict(death, who="Dawn")),
                         (hit, dict(event="stock", who=who, items={}), death),
                         (hit, leave, death), (leave, hit, death), (rise,), (hit, death, rise, rise),
                         (hit, death, heal), (hit, death, heal, dict(rise, hp=74)),
                         (heal, hit, death), (hit, death, rise, hit, death)):
                with self.subTest(rows=rows), self.assertRaises(ValueError):
                    report(ROWS, log(START, join("Dawn"), body, *rows, FINISH))
            for key, value in dict(by=who, cause="phantom", via="hand", weapon=None,
                                   skill=None, level=8).items():
                with self.subTest(who=who, field=key), self.assertRaisesRegex(ValueError, "fatal"):
                    report(ROWS, log(START, join("Dawn"), body, hit,
                                     dict(death, **{key: value}), FINISH))

    def test_health_across_lives(self):
        out = report(ROWS, log(
            START, join("Dawn"), join("Pine"), *fatal(),
            dict(event="heal", who="Pine", amount=75, **SOURCE),
            dict(event="rise", who="Pine", hp=75), *fatal(amount=75),
            dict(event="leave", who="Pine"), dict(join("Pine"), hp=0.3),
            dict(event="hurt", who="Pine", amount=0.1, **SOURCE),
            *fatal(amount=0.2), FINISH))
        self.assertIn("wins: 3", out)

    def test_rounded_hit_before_fatal_hit(self):
        hit, death = fatal(amount=0.10000000149011612)
        rows = (START, join("Dawn"), join("Pine"), dict(hit, amount=99.9000015258789))
        self.assertIn("wins: 1", report(ROWS, log(*rows, hit, death, FINISH)))
        with self.assertRaises(ValueError):
            report(ROWS, log(*rows, dict(hit, amount=0.09), death, FINISH))

    def test_health_after_each_hit(self):
        rows = START, join("Dawn"), join("Pine")
        hit, death = fatal()
        near = dict(hit, amount=100 - 1e-6, hp=1e-6)
        last = dict(hit, amount=1e-6, hp=0)
        self.assertIn("wins: 1", report(ROWS, log(*rows, near, last, death, FINISH)))
        for events in ((near, death), (dict(near, hp=0), death), (dict(hit, hp=-1), death),
                       (dict(hit, hp=None), death), (dict(hit, hp=True), death),
                       (dict(hit, event="heal", hp=100),)):
            with self.subTest(events=events), self.assertRaises(ValueError):
                report(ROWS, log(*rows, *events, FINISH))

    def test_unexplained(self):
        rows = (START, join("Pine"), dict(join("wolf#3"), mob="wolf"),
                *fatal("wolf#3", **UNKNOWN), dict(event="hurt", who="Pine", amount=20, **UNKNOWN),
                dict(event="heal", who="Pine", amount=20, **UNKNOWN))
        out = report(ROWS, log(*rows, dict(FINISH, unexplained=2)))
        self.assertIn("unexplained health losses: 2", out)
        for count in (0, 1, 3):
            with self.subTest(count=count), self.assertRaisesRegex(ValueError, "unexplained"):
                report(ROWS, log(*rows, dict(FINISH, unexplained=count)))

    def test_makers(self):
        stock = dict(event="stock", who="Dale")
        lack = dict(event="lack", who="Dale", item="Iron", count=3)
        out = report(ROWS, log(
            START, join("Dale"), dict(stock, items={"Coal": 2, "Ore": 1}),
            lack, lack, dict(event="made", who="Dale", skill="Smithing", item="Bar", count=4),
            dict(stock, items={}), dict(stock, items={"Bar": 3, "Ore": 1}), FINISH))
        self.assertIn("Iron (needs 3): 2; made: Bar: 4; stock change: Bar +3, Coal -2", out)
        self.assertNotIn("Ore", out)
        out = report(ROWS, log(START, join("Dale"), dict(stock, items={}), FINISH))
        self.assertIn("stock change: unknown", out)
        out = report(ROWS, log(START, join("Dale"), dict(stock, items={}),
                               dict(stock, items={"Oil": 4}), FINISH))
        self.assertIn("stock change: Oil +4", out)

    def test_explorers_and_free(self):
        visit = dict(event="visit", who="Oak", place="Keep", **POS)
        stalls = [dict(event="stuck", who="Oak", seconds=2, z=-3, x=i) for i in range(12)]
        out = report(ROWS, log(
            START, join("Oak"), join("Sky"), join("Other"), visit, *stalls,
            dict(visit, who="Sky", place="Mill"), dict(visit, who="wolf#4", place="Gate"),
            dict(event="found", who="Sky", item="Ore", count=3, skill="Mining"),
            dict(event="heal", who="Other", amount=20, **dict(SOURCE, by="Sky")),
            dict(event="future"), FINISH))
        self.assertIn("Unvisited by explorers: Gate, Mill", out)
        self.assertIn("Unvisited by any character: Gate\n", out)
        self.assertIn("stuck: 12", out)
        self.assertIn("(9.00, -3.00) 2s", out)
        self.assertNotIn("(10.00,", out)
        self.assertIn("heals: 1", out)
        self.assertIn("found Ore: 3; visits: Mill", out)

    def test_a_fading_meal_changes_health_without_counting_as_an_attack(self):
        source = dict(SOURCE, by="Sky", cause="meal", via="fade", weapon=None, skill=None, level=None)
        out = report(ROWS, log(
            START, join("Sky"), dict(event="ate", who="Sky", item="Skewer", count=1),
            dict(event="heal", who="Sky", amount=10, hp=110, **dict(source, via="eat")),
            dict(event="hurt", who="Sky", amount=2, hp=108, **source),
            dict(event="hurt", who="Sky", amount=8, hp=100, **source),
            dict(event="hurt", who="Sky", amount=5, hp=95, **SOURCE), FINISH))
        self.assertIn("ate Skewer: 1", out)
        self.assertIn("hurt: 1", out)
        self.assertIn("unexplained health losses: 0", out)

    def test_empty(self):
        out = report(ROWS, log(START, join("Sky"), dict(event="stock", who="Sky", items={}),
                               dict(FINISH, tick=60)))
        self.assertIn("Sky (1.000s): no activity", out)
        self.assertIn("Lake: missing", out)
        self.assertIn("level): none", out)

    def test_large_stream(self):
        class Stream:
            def __init__(self):
                self.seq = 0

            def readline(self, limit):
                self.seq += 1
                if self.seq > 20003:
                    return ""
                row = {1: START, 2: join("Sky"), 20003: FINISH}.get(self.seq)
                if row is None:
                    row = dict(event="took", who="Sky", item="Ore", count=3)
                return json.dumps(dict(row, tick=self.seq, seq=self.seq)) + "\n"

        out = report(ROWS, Stream())
        self.assertIn("took: 20000", out)
        self.assertIn("took Ore: 60000", out)
        self.assertLess(len(out), 1000)

    def test_damage(self):
        for bad in (log(), log(START), log(FINISH), log(START, START, FINISH),
                    log(START, FINISH, FINISH), log(START, dict(event="future", seq=8), FINISH),
                    log(START, dict(FINISH, seq=True)), log(START, dict(FINISH, unexplained=-1)),
                    log(dict(START, rate=0), FINISH), log(dict(START, version=2), FINISH),
                    log(START, join("Dawn", 1), dict(FINISH, tick=0)),
                    log(START, join("Dawn"), join("Dawn"), FINISH),
                    log(START, dict(event="leave", who="Dawn"), FINISH),
                    log(START, dict(event="death", who="Other"), FINISH),
                    log(START, dict(event="stock", who="Other", items={"Bar": -1}), FINISH),
                    io.StringIO('{"seq":1,"seq":1}'), io.StringIO("{")):
            with self.subTest(data=bad.getvalue()), self.assertRaises(ValueError):
                report(ROWS, bad)
        with self.assertRaisesRegex(ValueError, "duplicate roster"):
            report(ROWS + [ROWS[0]], log(START, FINISH))


if __name__ == "__main__":
    unittest.main()
