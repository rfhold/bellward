"""Local Test A roster and report. Neither command starts a session."""

import argparse
from collections import Counter
import json
import math
import random
import re


GROUPS = ("levelers", "fighters", "makers", "explorers", "free")
SIZES = {25: (8, 6, 6, 3, 2), 50: (15, 13, 12, 5, 5), 100: (30, 25, 25, 10, 10)}
KITS = ("fighter", "healer", "guard")
SKILLS = ("Strength Defense Archery Arcana Devotion Mining Forestry Foraging "
          "Smithing Fletching Tailoring Goldsmithing Enchanting Alchemy Health").split()
IDEALS = (
    "A fair bargain leaves both sides eager to meet again.",
    "I value a promise above a full pack.",
    "I trust a trick once I can repeat it.",
    "The best routes offer a way back.",
    "I like to know the story behind an old tool.",
    "A narrow escape makes a fine tale.",
    "I save a share for the last one home.",
    "I prize a quiet place above a crowd.",
    "I admire a rival who teaches me a lesson.",
    "A good friend knows when to stand aside.",
    "I prefer a clever risk to a safe routine.",
    "I find beauty in a well-made gift.",
    "I like to travel light.",
)


def suggestion(group, i):
    if group == "free":
        return ""
    if group == "levelers":
        goal = f"raise {SKILLS[i % len(SKILLS)]} at your own pace"
    elif group == "fighters":
        weapon = ("Steel side sword", "Strike spell", "Mithril scimitar",
                  "Lance spell", "Ivory wand", "shield")[i % 6]
        goal = f"try the {weapon} in duels or team fights with willing rivals"
    elif group == "makers":
        goods = ("swords", "arrows", "clothes", "rings", "potions", "bows")[i % 6]
        goal = f"make {goods} and offer to swap them for supplies"
    else:
        route = ("roads", "riverbanks", "shortcuts", "teleport circles")[i % 4]
        goal = f"seek every place and try routes via {route}"
    return f"Would you like to {goal}? Feel free to refuse."


def roster(size):
    names = [a + b for a in "Ar Bel Cor Del El Fen Gar Hal Is Jen Kel Lor Mer Nor Or Pel Rin Sel Tor Val".split()
             for b in "an en ia in is on ra us yn".split()]
    random.Random(731).shuffle(names)
    offset = {25: 0, 50: 25, 100: 75}[size]
    rows = []
    for group, count in zip(GROUPS, SIZES[size]):
        for i in range(count):
            n = offset + len(rows)
            rows.append(dict(name=names[n], group=group, ideal=IDEALS[n % len(IDEALS)],
                             task=suggestion(group, i), kit=KITS[i % len(KITS)]))
    return rows


def require(ok, message):
    if not ok:
        raise ValueError(message)


def text(value):
    return isinstance(value, str) and len(value) <= 256 and value.isprintable() and bool(value.strip())


def integer(value):
    return type(value) is int and 0 <= value < 2**64


def number(value):
    return type(value) in (int, float) and math.isfinite(value)


def counts(value):
    return (isinstance(value, dict) and len(value) <= 1024
            and all(text(k) and integer(v) for k, v in value.items()))


def optional(check):
    return lambda v: v is None or check(v)


POSITION = dict(x=number, z=number)
SOURCE = dict(by=text, cause=text, via=text, weapon=optional(text),
              skill=optional(text), level=optional(integer))
ITEM = dict(item=optional(text), count=integer)
FIELDS = {
    "join": dict(mob=optional(text), hp=number, levels=counts, **POSITION),
    "leave": {},
    "hurt": dict(amount=lambda v: number(v) and v > 0, **SOURCE),
    "heal": dict(amount=lambda v: number(v) and v > 0, **SOURCE),
    "death": {**SOURCE, **POSITION},
    "rise": dict(hp=number),
    "level": dict(skill=text, level=integer),
    "found": dict(skill=text, **ITEM),
    "made": dict(skill=text, **ITEM),
    **{event: ITEM for event in ("lost", "took", "dropped", "drank", "ate")},
    "lack": dict(item=text, count=integer),
    "stock": dict(items=counts),
    "visit": dict(place=text, **POSITION),
    "stuck": dict(seconds=lambda v: number(v) and v >= 0, **POSITION),
}


def unique(pairs):
    result = {}
    for key, value in pairs:
        require(key not in result, "duplicate JSON key")
        result[key] = value
    return result


def invalid_number(value):
    raise ValueError(f"invalid JSON number {value}")


class Health:
    def __init__(self):
        self.hp = {}
        self.pending = None
        self.unexplained = 0

    def record(self, row):
        event, who = row["event"], row.get("who")
        if self.pending:
            expected, hit = self.pending
            require(event == expected and who == hit["who"] and row["tick"] == hit["tick"]
                    and row["seq"] == hit["seq"] + 1,
                    f"expected {expected} of {hit['who']} at tick {hit['tick']}")
            self.pending = None
            if event == "death":
                require(all(row[k] == hit[k] for k in SOURCE), "death differs from fatal hit")
            else:
                require(math.isclose(row["hp"], hit["amount"], rel_tol=2**-23),
                        "rise differs from heal")
                self.hp[who] = (row["hp"], 0)
            return
        if event == "finish":
            require(row["unexplained"] == self.unexplained, "inconsistent unexplained count")
        elif event == "join":
            require(who not in self.hp and len(self.hp) < 65536, "invalid or excessive joins")
            require(row["hp"] >= 0, "negative join hp")
            self.hp[who] = (row["hp"], 0)
        elif event in ("leave", "rise", "death", "hurt", "heal"):
            require(who in self.hp, f"{event} outside a join")
            hp, error = self.hp[who]
            if event == "leave":
                del self.hp[who]
            elif event == "rise":
                require(hp == 0 and row["hp"] > 0, "invalid rise")
                self.hp[who] = (row["hp"], 0)
            elif event == "death":
                raise ValueError("death without fatal hit")
            else:
                delta = row["amount"] if event == "heal" else -row["amount"]
                if "hp" in row:
                    after = row["hp"]
                    require(number(after) and after >= 0 and (after > hp if delta > 0 else after < hp),
                            "invalid health after change")
                    require(math.isclose(after - hp, delta, rel_tol=1e-12, abs_tol=error),
                            "change differs from remaining hp")
                    self.hp[who] = (after, 0)
                else:
                    self.hp[who] = self.change(hp, error, delta)
                if event == "heal":
                    if hp == 0:
                        self.pending = ("rise", row)
                    return
                require(hp > 0, "hurt while dead")
                if row["cause"] == "unexplained":
                    self.unexplained += 1
                if self.hp[who][0] == 0:
                    self.pending = ("death", row)

    @staticmethod
    def change(hp, error, delta):
        # Older logs only have the rounded change, without post-hit hp.
        if math.isclose(hp, -delta, rel_tol=1e-12, abs_tol=error):
            return 0, 0
        after = hp + delta
        require(math.isfinite(after) and after > 0, "invalid remaining hp")
        # Subtraction of two f32 values within a factor of two is exact.
        # Larger changes can lose precision in the logged delta.
        if after < hp / 2 or after > hp * 2:
            error += abs(delta) * 2**-24
        return after, error


def records(stream):
    tick = 0
    finished = False
    health = Health()
    limit = 1024 * 1024
    for seq, line in enumerate(iter(lambda: stream.readline(limit + 1), ""), 1):
        try:
            require(len(line) <= limit, "oversized record")
            require(not finished, "data after finish")
            row = json.loads(line, object_pairs_hook=unique, parse_constant=invalid_number)
            require(isinstance(row, dict), "expected a JSON object")
            require(integer(row.get("seq")) and row["seq"] == seq, f"expected seq {seq}")
            require(integer(row.get("tick")) and row["tick"] >= tick, "invalid or decreasing tick")
            tick = row["tick"]
            event = row.get("event")
            require(text(event), "invalid event")
            if seq == 1:
                require(event == "start", "expected start")
            if event in ("start", "finish"):
                require("who" not in row, f"unexpected who on {event}")
            if event == "start":
                require(seq == 1, "duplicate start")
                require(integer(row.get("version")) and row["version"] == 1, "unsupported version")
                require(integer(row.get("rate")) and row["rate"] == 60, "unsupported rate")
                places = row.get("places")
                require(isinstance(places, list) and all(map(text, places))
                        and len(set(places)) == len(places), "invalid places")
            elif event == "finish":
                require(integer(row.get("unexplained")), "invalid unexplained count")
                finished = True
            elif event in FIELDS:
                require(text(row.get("who")), "invalid who")
                for key, check in FIELDS[event].items():
                    require(key in row and check(row[key]), f"invalid {event}.{key}")
            else:
                continue
            health.record(row)
        except (ValueError, OverflowError, RecursionError) as error:
            raise ValueError(f"log line {seq}: {error}") from error
        yield row
    require(finished, "incomplete log: missing finish")


def summary(counter):
    return ", ".join(f"{key}: {counter[key]}" for key in sorted(counter)) or "none"


class Character:
    def __init__(self, group):
        self.group = group
        self.joined = None
        self.seen = False
        self.elapsed = 0
        self.actions = Counter()
        self.levels = {}
        self.last = {}
        self.gains = []
        self.stock = None
        self.final = None
        self.made = Counter()
        self.lacks = Counter()
        self.places = set()
        self.stalls = []
        self.items = Counter()

    def active(self, tick):
        return self.elapsed + (0 if self.joined is None else tick - self.joined)

    def record(self, row, rate):
        tick, event = row["tick"], row["event"]
        if event == "join":
            require(self.joined is None and row["mob"] is None, "invalid roster join")
            self.joined = tick
            self.seen = True
            self.levels = row["levels"]
            return
        require(self.joined is not None, f"{event} outside a join")
        if event == "leave":
            self.elapsed = self.active(tick)
            self.joined = None
            return
        if event == "stock":
            if self.stock is None:
                self.stock = row["items"]
            else:
                self.final = row["items"]
            return
        if event == "hurt" and row["via"] == "fade" and row["cause"] == "meal":
            return
        self.actions[event] += 1
        if self.group == "free" and "item" in FIELDS[event] and event != "lack":
            self.items[f"{event} {row['item'] or '(unknown)'}"] += row["count"]
            require(len(self.items) <= 6144, "too many items")
        if event == "level" and self.group == "levelers":
            skill, level = row["skill"], row["level"]
            previous = self.levels.get(skill)
            require(previous is None or level > previous, "level did not increase")
            now = self.active(tick)
            seconds = (now - self.last.get(skill, 0)) / rate
            jump = " jump" if previous is not None and level > previous + 1 else ""
            require(len(self.gains) < 4096, "too many skill gains")
            before = previous if previous is not None else "?"
            self.gains.append(f"{skill} {before}->{level}{jump} {seconds:.3f}s")
            self.levels[skill] = level
            self.last[skill] = now
        elif event == "made" and self.group == "makers":
            self.made[row["item"] or "(unknown)"] += row["count"]
            require(len(self.made) <= 1024, "too many products")
        elif event == "lack" and self.group == "makers":
            self.lacks[f"{row['item']} (needs {row['count']})"] += 1
            require(len(self.lacks) <= 4096, "too many recipe requirements")
        elif event == "visit":
            self.places.add(row["place"])
            require(len(self.places) <= 1024, "too many places")
        elif event == "stuck" and len(self.stalls) < 10:
            self.stalls.append(f"({row['x']:.2f}, {row['z']:.2f}) {row['seconds']:g}s")

    def growth(self):
        if self.final is None:
            return "unknown (need two snapshots)"
        items = self.stock.keys() | self.final.keys()
        return ", ".join(f"{item} {delta:+d}" for item in sorted(items)
                         if (delta := self.final.get(item, 0) - self.stock.get(item, 0))) or "none"


def report(rows, stream):
    require(isinstance(rows, list) and 1 <= len(rows) <= 100, "invalid roster size")
    people = {}
    names = set()
    for row in rows:
        require(isinstance(row, dict) and text(row.get("name"))
                and re.fullmatch("[a-zA-Z][a-zA-Z0-9-]{0,23}", row["name"])
                and row.get("group") in GROUPS, "invalid roster name or group")
        name = row["name"]
        require(name.lower() not in names, "duplicate roster name")
        names.add(name.lower())
        people[name] = Character(row["group"])

    events = records(stream)
    start = next(events)
    rate = start["rate"]
    unseen = set(start["places"])
    unvisited = unseen.copy()
    wins = Counter()
    for row in events:
        event = row["event"]
        if event == "finish":
            end = row
            continue
        who = row["who"]
        if event == "visit" and "#" not in who:
            unvisited.discard(row["place"])
        person = people.get(who)
        source = people.get(row.get("by")) if event in ("hurt", "heal", "death") else None
        if source and source != person:
            source.actions[{"hurt": "hits", "heal": "heals", "death": "kills"}[event]] += 1
        if not person:
            continue
        try:
            person.record(row, rate)
        except ValueError as error:
            raise ValueError(f"log line {row['seq']} ({who}): {error}") from error
        if event == "visit" and person.group == "explorers":
            unseen.discard(row["place"])
        if (event == "death" and source and source != person
                and source.group == person.group == "fighters"):
            source.actions["wins"] += 1
            key = " / ".join(str(row[k]) if row[k] is not None else "-"
                             for k in ("weapon", "cause", "via", "skill", "level"))
            wins[key] += 1
            require(len(wins) <= 65536, "too many distinct win records")

    lines = [f"Test A: {(end['tick'] - start['tick']) / rate:.3f}s; "
             f"unexplained health losses: {end['unexplained']}"]
    for group in GROUPS:
        members = [(n, p) for n, p in people.items() if p.group == group]
        lines.append(f"\n{group} ({len(members)})")
        if group == "fighters":
            lines.append(f"Wins (weapon / cause / via / skill / level): {summary(wins)}")
        if group == "explorers":
            lines.append("Unvisited by explorers: " + (", ".join(sorted(unseen)) or "none"))
            lines.append("Unvisited by any character: " + (", ".join(sorted(unvisited)) or "none"))
        for name, person in members:
            if not person.seen:
                lines.append(f"{name}: missing")
                continue
            actions = summary(person.actions) if person.actions else "no activity"
            lines.append(f"{name} ({person.active(end['tick']) / rate:.3f}s): {actions}")
            if group == "levelers":
                lines.append("  Gains: " + (", ".join(person.gains) or "none"))
            elif group == "makers":
                lines.append(f"  Lack events: {summary(person.lacks)}; made: {summary(person.made)}; "
                             f"stock change: {person.growth()}")
            elif group == "explorers":
                places = ", ".join(sorted(person.places)) or "none"
                stalls = ", ".join(person.stalls) or "none"
                lines.append(f"  Visits: {places}; stuck (first 10): {stalls}")
            elif group == "free" and (person.items or person.places):
                lines.append(f"  Items: {summary(person.items)}; "
                             f"visits: {', '.join(sorted(person.places)) or 'none'}")
    return "\n".join(lines)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(required=True, dest="command")
    commands.add_parser("roster").add_argument("size", type=int, choices=SIZES)
    read = commands.add_parser("report")
    read.add_argument("roster")
    read.add_argument("log")
    args = parser.parse_args()
    if args.command == "roster":
        print(json.dumps(roster(args.size), indent=2))
        return
    try:
        with open(args.roster, encoding="utf-8") as file:
            rows = json.load(file, object_pairs_hook=unique, parse_constant=invalid_number)
        with open(args.log, encoding="utf-8") as file:
            print(report(rows, file))
    except (OSError, ValueError, OverflowError, RecursionError) as error:
        parser.error(str(error))


if __name__ == "__main__":
    main()
