"""Checks assets/balance.txt without the game, and works out what its numbers come to.

python3 -I balance.py [FILE] [--against OLD.txt] [--dry | --list]

Writes recipes.md and report.md into target/balance, or nothing with --dry. --list only prints every
recipe with level, seconds and experience, which a test of the game compares with its own.
"""
import math, re, sys
from pathlib import Path
GAME_DIR = Path(__file__).resolve().parent.parent
OUT = GAME_DIR / 'target' / 'balance'
ITEMS = GAME_DIR / 'src' / 'sim' / 'items.rs'
MAKING = ['Smithing', 'Fletching', 'Tailoring', 'Goldsmithing', 'Enchanting', 'Alchemy', 'Cooking']
GATHERING = ['Mining', 'Forestry', 'Foraging']
GAME = {m[2]: (m[1], m[3]) for m in re.finditer(r'item\(\s*"([A-Z]\d\d)",\s*"([^"]+)",\s*Slot::\w+,\s*Kind::(\w+),\s*\d,?\s*\)', ITEMS.read_text())}

SIM = GAME_DIR / 'src' / 'sim'
# Rare powers have no recipes or ordinary placements. Breath goes with the Dragon book.
RARE = set(re.findall(r'"([A-Z]\d\d)" => "', ITEMS.read_text().split('pub fn ability(')[1].split('_ => return None')[0]))
RARE.add(re.search(r'BREATH_PAGE: &str = "(\w+)"', ITEMS.read_text())[1])
# The moves of each animal, by the names that its row in the code gives them.
MOVES = {m[1]: re.findall(r'(?:head|blow|Move::new|boss::skill)\(\s*(?:Button::\w+,\s*)?"([^"]+)"', m[2]) + ['leap'] * ('LEAP' in m[2]) + ['bite'] * ('snap(' in m[2])
         for m in re.finditer(r'^    ([A-Z]\w+) "\w+" \{(.*?)^    \}', (SIM / 'beasts.rs').read_text(), re.M | re.S)}
AILS = re.findall(r'Self::\w+ => "(\w+)"', (SIM / 'ails.rs').read_text())

class Wrong(Exception): pass
class Row(dict): __getattr__ = dict.__getitem__

def amount(text, line):
    m = re.fullmatch(r'(?:(\d+) )?(\S.*)', text.strip())
    if not m: raise Wrong(f'line {line}: cannot read "{text}"')
    return m[2], int(m[1] or 1)

def number(text, line):
    try: return float(text)
    except ValueError: raise Wrong(f'line {line}: "{text}" should be a number')

class Balance:
    def __init__(self, path, old=False):
        self.sections, self.where = {}, {}
        part = None
        for i, raw in enumerate(Path(path).read_text().split('\n'), 1):
            s = raw.split('#')[0].strip()
            if not s: continue
            if m := re.fullmatch(r'\[(.+)\]', s): part = self.sections.setdefault(m[1], []); continue
            if part is None: raise Wrong(f'line {i}: a row before the first [section]')
            part.append((i, [c.strip() for c in s.split('|')]))
        columns = dict(meals=2, harvest=3, levels=2, failing=2, fuel=2, fighting=2, metals=3, rocks=7, ores=2, finds=4, gather=8, animals=3, moves=5, leaves=5, drops=4, stations=4, anvil=6, goods=3, same=2, lessons=2, casting=4, holding=2, stamina=2, spells=2, healing=2, weapons=2, tiers=6, armor=2, wear=3, burning=2, potions=2, pages=2, necklaces=2, teleport=2)
        plain = ('fighting', 'lessons', 'casting', 'holding', 'stamina', 'spells', 'healing', 'weapons', 'tiers', 'armor', 'wear', 'burning', 'potions', 'pages', 'necklaces', 'teleport')
        for name, rows in self.sections.items():
            low = columns.get(name) or (3 if name.startswith('make ') else 0)
            if not low: raise Wrong(f'[{name}] is not a section this script knows')
            for i, c in rows:
                if len(c) < low: raise Wrong(f'line {i}: {len(c)} columns, {low} needed')
                if name in plain: [number(x, i) for x in c[1:]]
        def value(section, name):
            for i, c in self.sections.get(section, []):
                if c[0] == name: return number(c[1], i)
            raise Wrong(f'[{section}] has no "{name}"')
        self.top = int(value('levels', 'top level'))
        self.first = value('levels', 'seconds of work from level 1 to 2')
        self.growth = value('levels', 'each level needs this much more experience')
        self.richer = value('levels', 'things pay this much more for each level')
        self.pay = value('levels', 'experience for a second of work at level 1')
        self.start, self.step = value('failing', 'percent at the level a thing needs'), value('failing', 'percent less for each level above it')
        self.fuel = value('fuel', 'pieces that 1 Log heats')
        self.metals = [(c[0], int(number(c[1], i)), number(c[2], i)) for i, c in self.sections['metals']]
        self.same = {c[0]: c[1] for _, c in self.sections.get('same', [])}
        self.raw = {c[0]: Row(skill=c[1], level=self.level(c[2], i), tool=c[3], seconds=number(c[4], i), gives=int(number(c[5], i)), back=number(c[6], i), at=c[7], line=i) for i, c in self.sections['gather']}
        self.rocks = {c[0]: Row(level=self.level(c[1], i), seconds=number(c[2], i), pieces=int(number(c[3], i)), back=number(c[4], i), miss=None if c[5] == '-' else c[5], look=c[6], finds={}, line=i) for i, c in self.sections.get('rocks', [])}
        ores = {c[0]: (self.level(c[1], i), i) for i, c in self.sections.get('ores', [])}
        for i, (rock, ore, low, high, *_) in self.sections.get('finds', []):
            if rock not in self.rocks: raise Wrong(f'line {i}: {rock} is not in [rocks]')
            if ore not in ores: raise Wrong(f'line {i}: {ore} is not in [ores]')
            if ore in self.rocks[rock].finds: raise Wrong(f'line {i}: {rock} has {ore} twice')
            self.rocks[rock].finds[ore] = (number(low, i), number(high, i), i)
        for n, (level, i) in [*((r.miss, (r.level, r.line)) for r in self.rocks.values() if r.miss), *ores.items()]:
            if n in self.raw: raise Wrong(f'line {i}: {n} is already on line {self.raw[n].line}')
            self.raw[n] = Row(skill='Mining', level=level, tool='pickaxe', at=', '.join(k for k, r in self.rocks.items() if n in r.finds or n == r.miss), rock=True, line=i)
        self.drops = {}
        self.animals(old)
        self.stations = {(c[0], c[1]): Row(tool=c[2], seconds=number(c[3], i)) for i, c in self.sections['stations']}
        self.goods = {}
        for i, c in self.sections.get('goods', []):
            count, minutes = number(c[1], i), number(c[2], i)
            if c[0] not in GAME: raise Wrong(f'line {i}: the game has no item "{c[0]}"')
            if count != int(count) or count < 1: raise Wrong(f'line {i}: "{c[1]}" should be a whole number from 1 on')
            if minutes <= 0: raise Wrong(f'line {i}: {c[2]} is too little, it has to be more than 0')
            if c[0] in self.goods: raise Wrong(f'line {i}: {c[0]} lies about twice')
            self.goods[c[0]] = Row(count=int(count), back=minutes, line=i)
        self.made, self.pieces = {}, []
        self.anvil()
        for name, rows in self.sections.items():
            if m := re.fullmatch(r'make (.+) at (.+)', name):
                for i, c in rows:
                    risk = None
                    if len(c) > 3 and c[3]:
                        if ': ' not in c[3]: raise Wrong(f'line {i}: write it as "spills: Iron ore"')
                        word, lost = c[3].split(': '); risk = (word, lost)
                    self.add(m[1], m[2], self.level(c[0], i), *amount(c[1], i), [amount(x, i) for x in c[2].split(',')], risk, i)
        self.harvest, self.meals = {}, {}
        for i, (source, name, seconds, *_) in self.sections.get('harvest', []):
            if name not in GAME or name in self.harvest or not 0.5 <= number(seconds, i) <= 60:
                raise Wrong(f'line {i}: invalid harvest')
            self.harvest[name] = source
        for i, (dish, health, *_) in self.sections.get('meals', []):
            hp = number(health, i)
            if dish not in GAME or dish in self.meals or not hp.is_integer() or not 10 <= hp <= 50:
                raise Wrong(f'line {i}: invalid meal')
            self.meals[dish] = int(hp)
        self.check(old)
    def animals(self, old):
        """Health and moves of the animals, and what those leave behind."""
        named, have = {k.lower(): k for k in MOVES}, {}
        def least(text, line, more=False):
            n = number(text, line)
            if n < 0 or more and n == 0: raise Wrong(f'line {line}: {text} is too little' + (', it has to be more than 0' if more else ''))
        def kind(name, line):
            if (k := named.get(name.lower())) not in have: raise Wrong(f'line {line}: {name} is not in [animals]')
            return k
        for i, c in self.sections['animals']:
            if not (k := named.get(c[0].lower())): raise Wrong(f'line {i}: the game has no animal {c[0]}')
            if k in have: raise Wrong(f'line {i}: {c[0]} stands twice')
            for x in c[1:3]: least(x, i, True)
            have[k] = set()
        for i, c in self.sections.get('moves', []):
            k = kind(c[0], i)
            if c[1] not in MOVES[k]: raise Wrong(f'line {i}: a {k} has no move {c[1]}')
            if c[1] in have[k]: raise Wrong(f'line {i}: {c[1]} of a {k} stands twice')
            for x in c[2:5]: least(x, i)
            have[k].add(c[1])
        for i, c in self.sections.get('leaves', []):
            if c[1] not in have[kind(c[0], i)]: raise Wrong(f'line {i}: {c[1]} of {c[0]} is not in [moves]')
            if c[2] not in AILS: raise Wrong(f'line {i}: nobody suffers from {c[2]}')
            least(c[3], i, True); least(c[4], i)
        for i, (animal, name, pieces, percent, *_) in self.sections['drops']:
            k = kind(animal, i)
            count, rate = number(pieces, i), number(percent, i)
            if not 1 <= count <= 60000 or not count.is_integer(): raise Wrong(f'line {i}: invalid count {pieces}')
            if not 0 <= rate <= 100: raise Wrong(f'line {i}: invalid drop rate {percent}')
            if name not in GAME or GAME[name][0] == 'X07' or GAME[name][1] == 'Relic':
                raise Wrong(f'line {i}: invalid drop {name}')
            sources = self.drops.setdefault(name, {})
            if k in sources: raise Wrong(f'line {i}: {k} drops {name} twice')
            sources[k] = Row(gives=count * rate / 100, line=i)
        # An older file may not know all of them yet.
        lost = [] if old else [f'[animals] has no {k}' for k in MOVES if k not in have] + [f'[moves] has no {m} of a {k}' for k, all in have.items() for m in MOVES[k] if m not in all]
        if lost: raise Wrong('\n'.join(lost))
    def level(self, text, line):
        """A number, or a metal with levels on top: `Iron`, `Mithril+4`."""
        m = re.fullmatch(r'([A-Z][a-z]+)(?:\+(\d+))?', text)
        if not m: return int(number(text, line))
        for metal, level, _ in self.metals:
            if metal == m[1]: return level + int(m[2] or 0)
        raise Wrong(f'line {line}: no metal {m[1]}')
    def add(self, skill, at, level, name, count, needs, risk, line):
        name = self.same.get(name, name)
        if name in self.made: raise Wrong(f'line {line}: {name} is made twice, also on line {self.made[name].line}')
        if len(dict(needs)) != len(needs): raise Wrong(f'line {line}: duplicate ingredient')
        self.made[name] = Row(skill=skill, at=at, level=level, name=name, count=count, needs=dict(needs), risk=risk, line=line)
    def anvil(self):
        for i, (piece, up, bars, also, count, names) in self.sections['anvil']:
            up, bars, count = (int(number(x, i)) for x in (up, bars, count))
            names = [n.strip() for n in names.split(',')]; tools = piece == 'Tools'
            if not tools and len(names) != len(self.metals): raise Wrong(f'line {i}: {piece} needs {len(self.metals)} names')
            ids = []
            for k, (metal, level, _) in enumerate(self.metals):
                needs = [(metal + ' bar', int(bars))] + ([amount(also, i)] if also else [])
                own = [f'{metal} {t}' for t in names] if tools else [f'{metal} {piece.lower()}' if names[k] == '*' else names[k]]
                for n in own:
                    if n != '-': self.add('Smithing', 'Anvil', level + int(up), n, int(count), needs, None, i)
                    ids.append(None if n == '-' else GAME.get(n, (None,))[0])
            self.pieces.append(Row(name=f'{piece}, {count}' if int(count) > 1 else piece, up=int(up), bars=int(bars), also=also, ids=[] if tools or not any(ids) else ids, line=i))
    def check(self, old):
        bad = []
        if not old or self.meals or self.harvest:
            waters = ['River', 'River', 'Swamp', 'Sea', 'Ice', 'Cave', 'Lava']
            if {GAME[n][0]: source for n, source in self.harvest.items()} != {**{f'T{i}': w for i, w in enumerate(waters, 18)}, 'Z41': 'Cow'}:
                bad.append('[harvest] needs seven fish and milk from their own sources')
            if {GAME[n][0] for n in self.meals} != {f'T{i}' for i in range(30, 46)}:
                bad.append('[meals] needs all 16 dishes')
            for n in self.meals:
                r = self.made.get(n)
                if not r or r.skill != 'Cooking' or r.at != 'Stove' or r.count != 1 or not r.risk or r.risk[0] != 'burns':
                    bad.append(f'{n} needs a Cooking recipe at Stove that can burn')
            if not any(n in self.meals and r.level == 1 for n, r in self.made.items()):
                bad.append('Cooking needs a dish at level 1')
            for n, skill, station in [('Flour', 'Cooking', 'Millstones'), ('Fishing rod', 'Fletching', 'Workbench')]:
                r = self.made.get(n)
                if not r or (r.skill, r.at, r.level) != (skill, station, 1) or n == 'Flour' and (r.needs != {'Wheat': 1} or r.count != 1):
                    bad.append(f'{n} needs {skill} 1 at {station}')
        for r in self.made.values():
            if r.at == 'Log fire' or r.at == 'Stove' and (r.name not in self.meals or len(r.needs) > 3 or 'Log' in r.needs):
                bad.append(f'line {r.line}: cook a dish at Stove with up to three ingredients, without the log')
            if r.risk and r.risk[0] == 'burns' and r.name not in self.meals:
                bad.append(f'line {r.line}: only a meal burns')
            if not 1 <= r.level <= self.top: bad.append(f'line {r.line}: {r.name} needs level {r.level}, the top is {self.top}')
            if (r.at, r.skill) not in self.stations: bad.append(f'line {r.line}: no station {r.at} for {r.skill}')
            bad += [f'line {r.line}: nothing gives {m} for {r.name}' for m in r.needs if m not in self.made and m not in self.raw and m not in self.drops and m not in self.harvest]
            if r.risk: bad += [f'line {r.line}: {r.name} can lose {m}, but is not made from it' for m in r.risk[1].split(' or ') if m not in r.needs]
        for n, r in self.rocks.items():
            if not 1 <= r.level <= self.top: bad.append(f'line {r.line}: {n} needs level {r.level}, the top is {self.top}')
            if not r.finds: bad.append(f'line {r.line}: {n} holds nothing, see [finds]')
            for ore, (low, high, i) in r.finds.items():
                if not 0 < low <= high <= 100: bad.append(f'line {i}: {ore} in {n} goes from {low:g} to {high:g} percent; it has to grow and stay between 0 and 100')
            full = [l for l in range(r.level, self.top + 1) if sum(self.chances(n, l).values()) > 1 + 1e-9]
            if full: bad.append(f'line {r.line}: the ores of {n} come to more than 100 percent from level {full[0]}')
        bad += [f'line {r.line}: no rock holds {n}, see [finds]' for n, r in self.raw.items() if r.get('rock') and not r.at]
        # An older file may not know every item of the game yet.
        for n in () if old else GAME:
            if GAME[n][0] in RARE:
                if n in self.made or n in self.raw or n in self.goods: bad.append(f'{n} must stay rare')
                continue
            if n in self.harvest: continue
            if n == 'Burnt meal' and self.start > 0 and any(r.risk and r.risk[0] == 'burns' for r in self.made.values()): continue
            if n not in self.made and n not in self.raw and n not in self.drops and n not in self.goods and n not in ('Threefold pendant', 'Soul rune') and GAME[n][1] != 'Relic': bad.append(f'{n} is in the game, but nothing gives it')
        def loop(n, seen):
            if n in seen: raise Wrong('made from itself: ' + ' from '.join([*seen[seen.index(n):], n]))
            for m in self.made[n].needs if n in self.made else (): loop(m, (*seen, n))
        if bad: raise Wrong('\n'.join(bad))
        for n in self.made: loop(n, ())
    # What the numbers come to
    def chances(self, rock, level):
        """Chance of each ore for one piece at a Mining level."""
        out = {}
        for ore, (low, high, _) in self.rocks[rock].finds.items():
            at = self.raw[ore].level
            if level >= at: out[ore] = (low + (high - low) * (level - at) / max(1, self.top - at)) / 100
        return out
    def lesson(self, rock, level):
        """Experience for a second at a rock: an ore pays by its own level, a miss by that of the rock."""
        c = self.chances(rock, level); return sum(p * self.worth(self.raw[o].level) for o, p in c.items()) + (1 - sum(c.values())) * self.worth(self.rocks[rock].level)
    def speed(self, level): return max(s for _, l, s in self.metals if l <= level)
    def spot(self, ore, level):
        """The quickest rock for an ore, and how many of it give one on average."""
        best = [(r.seconds / (r.pieces * p), n, 1 / (r.pieces * p)) for n, r in self.rocks.items() if r.level <= level for p in [self.chances(n, level).get(ore, 1 - sum(self.chances(n, level).values()) if ore == r.miss else 0)] if p]
        return min(best)[1:] if best else (None, 0)
    def dig(self, needs, level):
        """Rocks to break for these ores on average, the ore with the fewest kinds of rock first. What else lies in those rocks comes along."""
        out, left = {}, {m: k for m, k in needs.items() if self.raw.get(m, {}).get('rock')}
        while left:
            m = min(left, key=lambda m: (sum(m in self.chances(n, level) for n, r in self.rocks.items() if r.level <= level), -self.rocks[self.spot(m, level)[0]].seconds * self.spot(m, level)[1] * left[m])); rock, n = self.spot(m, level); n *= left.pop(m); out[rock] = out.get(rock, 0) + n
            found = self.chances(rock, level); left = {o: k for o, v in left.items() if (k := v - n * self.rocks[rock].pieces * found.get(o, 0)) > 1e-9}
        return out
    def fail(self, name, level=None):
        r = self.made[name]
        return max(0, self.start - self.step * ((level or r.level) - r.level)) / 100 if r.risk else 0
    def seconds(self, name):
        r = self.made[name]; return self.stations[r.at, r.skill].seconds * next(iter(r.needs.values()))
    def worth(self, level): return self.pay * self.richer ** (level - 1)
    def gain(self, name):
        return self.worth(self.made[name].level) * self.seconds(name)
    def next(self, level): return self.first * self.pay * self.growth ** (level - 1)
    def parts(self, name, n=1., risky=False):
        if name not in self.made: return {name: n}
        r = self.made[name]; tot = {}; p = self.fail(name) if risky else 0
        for m, k in r.needs.items():
            k = k * n / r.count
            if p and m in (l := r.risk[1].split(' or ')): k += n / r.count * p / (1 - p) / len(l)
            for a, b in self.parts(m, k, risky).items(): tot[a] = tot.get(a, 0) + b
        return tot
    def work(self, name, n=1.):
        """Seconds at stations and at spots, with bronze tools and nothing lost. Hunting and mining are not counted."""
        if name in self.raw: r = self.raw[name]; return 0 if r.get('rock') else n * r.seconds / r.gives
        if name not in self.made: return 0
        r = self.made[name]; return n / r.count * (self.seconds(name) + sum(self.work(m, k) for m, k in r.needs.items()))
    def climb(self, skill):
        """Seconds of work up to each level, always doing what pays best. Tools get better with the metals."""
        t, out = 0, [0]
        things = [(r.level, self.worth(r.level), True) for r in self.raw.values() if r.skill == skill and not r.get('rock')] + [(r.level, self.worth(r.level) * (1 - self.fail(r.name)), False) for r in self.made.values() if r.skill == skill]
        for level in range(1, self.top):
            speed = self.speed(level); pays = [w * (speed if g else 1) for l, w, g in things if l <= level]
            if skill == 'Mining': pays += [self.lesson(n, level) * speed for n, r in self.rocks.items() if r.level <= level]
            t += self.next(level) / max(pays, default=1e-9); out.append(t)
        return out
    def level_of(self, name): return (self.made.get(name) or self.raw.get(name) or Row(level=0)).level

many = lambda m, n: m + 's' if n > 1 and re.search(r'(bar|Log|log|rune|Feather|hide|arrow|Antler|Quickroot)$', m) else m
say = lambda d: ', '.join((f'{n} ' if n > 1 else '') + many(m, n) for m, n in d.items())
num = lambda x: f'{x:g}'

def recipes(b):
    tool = {f'{m} {t}' for m, _, _ in b.metals for t in ('axe', 'pickaxe', 'sickle', 'hammer', 'needle', 'chisel')} | set(b.same.values())
    tools = {n for n in tool if n in b.made}
    o = ['# Recipes', '', 'Written by `balance.py` from `balance.txt`. Do not edit this file.', '',
      f'- **Failing:** {num(b.start)}% at the level a thing needs, {num(b.step)} point less for each level above. A failure leaves a Burnt meal for a dish, nothing otherwise. It takes one of the material named; the rest stays in the pack.',
      f'- **Fuel:** 1 Log heats the furnace for {num(b.fuel)} pieces. Fire cast into it does the same.', '- **Tools:** in the hand or on the belt, not in the pack.', '']
    o += ['## Food', '', 'A log fire takes one Log per dish and burns more than a stove.', '']
    o.extend(f'- {name}: {source}' for name, source in b.harvest.items())
    o.extend(f'- {name}: +{health} health' for name, health in b.meals.items())
    o.append('')
    for skill in MAKING:
        o += ['## ' + skill, '', '| Level | Made | From | At | Can fail | Experience |', '|---:|---|---|---|---|---:|']
        for r in sorted((r for r in b.made.values() if r.skill == skill), key=lambda r: (r.level, r.at)):
            name = r.name
            if name in tools:
                if not name.endswith(' axe'): continue
                name = name.split()[0].replace('Wood', 'Bronze') + ' axe, pickaxe, sickle, hammer, needle or chisel'
            new = '' if r.name in GAME and name == r.name else ' (new)'
            o.append(f"| {r.level} | {f'{r.count} ' if r.count > 1 else ''}{many(name, r.count)}{new} | {say(r.needs)} | {r.at} | {f'{r.risk[0]}, 1 {r.risk[1]} lost' if r.risk else ''} | {b.gain(r.name):.0f} |")
        o.append('')
    o += ['## Gathering', '', '| Level | Material | Skill | Tool | From | Gives | Back after |', '|---:|---|---|---|---|---:|---:|']
    for n, r in sorted(((n, r) for n, r in b.raw.items() if not r.get('rock')), key=lambda x: (GATHERING.index(x[1].skill), x[1].level)):
        o.append(f"| {r.level} | {n}{'' if n in GAME else ' (new)'} | {r.skill} | {r.tool} | {r.at} | {r.gives} | {num(r.back)} min |")
    o += ['', '## Mining', '', 'Luck decides for each piece that breaks off a rock. The chance grows evenly from the level where the ore can first be found to level ' + f'{b.top}. No entry: never in that rock.', '',
      '| Level | Ore | ' + ' | '.join(b.rocks) + ' |', '|---:|---|' + '---:|' * len(b.rocks)]
    for n, r in sorted(((n, r) for n, r in b.raw.items() if r.get('rock')), key=lambda x: x[1].level):
        o.append(f"| {r.level} | {n}{'' if n in GAME else ' (new)'} | " + ' | '.join(f'{num(k.finds[n][0])} to {num(k.finds[n][1])}%' if n in k.finds else 'the rest' if n == k.miss else '' for k in b.rocks.values()) + ' |')
    o += ['', '| Rock | Level | Pieces | Bronze pickaxe | Back after | A miss gives | Looks |', '|---|---:|---:|---:|---:|---|---|'] + [f"| {n} | {r.level} | {r.pieces} | {num(r.seconds)} s | {num(r.back)} min | {r.miss or 'nothing'} | {r.look} |" for n, r in b.rocks.items()]
    o += ['', '## Lies about', '', '| Thing | How many | Back after |', '|---|---:|---:|'] + [f'| {n} | {r.count} | {num(r.back)} min |' for n, r in b.goods.items()]
    o += ['', '## Drops', '', '| Animal | Drops | On average |', '|---|---|---:|']
    o += [f"| {k} | {n} | {num(r.gives)} |" for n, rows in b.drops.items() for k, r in rows.items()]
    return '\n'.join(o) + '\n'

def report(b):
    hours = lambda s: f'{s / 60:.0f} min' if s < 3600 else f'{s / 3600:.1f} h'
    marks = [10, 20, 30, 40, 50]; marks = [m for m in marks if m <= b.top]
    o = ['# What the balance comes to', '', 'Written by `balance.py`. Pure work at spots and stations, always doing what pays best. Walking, hunting and fetching materials are not counted, so real play takes longer.', '',
      '## Time to a level', '', '| Skill | ' + ' | '.join(f'Level {m}' for m in marks) + ' |', '|---|' + '---:|' * len(marks)]
    for s in GATHERING + MAKING: c = b.climb(s); o.append(f'| {s} | ' + ' | '.join(hours(c[m - 1]) for m in marks) + ' |')
    o += ['', '## Where a skill is light', '', '| Skill | Things | Levels with something new | Longest stretch without |', '|---|---:|---:|---|']
    for s in GATHERING + MAKING:
        l = [r.level for r in [*b.raw.values(), *b.made.values()] if r.skill == s]; u = sorted(set(l)) + [b.top + 1]
        a, z = max(zip(u, u[1:]), key=lambda x: x[1] - x[0]); o.append(f'| {s} | {len(l)} | {len(u) - 1} | {a + 1} to {z - 1} |')
    o += ['', '## A full set of each metal', '', 'Sword, helm, cuirass and greaves, plus shield, boots and gloves where that metal has them.', '', f'| Set | Raw materials, nothing lost | Ore if {num(b.start)}% fail | Rocks to break at the level of the metal | At level {b.top} | Work |', '|---|---|---:|---|---|---:|']
    rocks = lambda d: ', '.join(f'{k:.0f} {n}' for n, k in d.items())
    for metal, level, _ in b.metals:
        names = [n for n, r in b.made.items() if r.at == 'Anvil' and next(iter(r.needs)) == metal + ' bar' and r.count == 1 and GAME.get(n, ('', ''))[1] in ('Sword', 'Helm', 'Cuirass', 'Greaves', 'Shield', 'Boots', 'Gloves')]
        t, u = {}, {}
        for n in names:
            for a, k in b.parts(n).items(): t[a] = t.get(a, 0) + k
            for a, k in b.parts(n, 1, True).items(): u[a] = u.get(a, 0) + k
        ore = next(iter(b.made[metal + ' bar'].needs)); o.append(f"| {metal} | {', '.join(f'{num(round(k, 1))} {a}' for a, k in t.items())} | {u[ore]:.1f} {ore} | {rocks(d := b.dig(t, level))} | {rocks(b.dig(t, b.top))} | {hours(sum(b.work(n) for n in names) + sum(b.rocks[r].seconds * k for r, k in d.items()) / b.speed(level))} |")
    if b.rocks:
        o += ['', 'Rocks are an average, and what comes along in the same rock is counted. Where two ores are needed from one rock, luck takes a few more.', '', '## Luck in the rocks', '', 'Rocks to break for one, in the quickest rock for it. Unlucky: one player in ten needs more than this.', '',
          f'| Ore | Rock | At its first level | Unlucky | At level {b.top} |', '|---|---|---:|---:|---:|']
        for n, r in b.raw.items():
            if not r.get('rock') or any(n == k.miss for k in b.rocks.values()): continue
            level = max(r.level, min(k.level for k in b.rocks.values() if n in k.finds)); at, k = b.spot(n, level); p = 1 / k / b.rocks[at].pieces; end, z = b.spot(n, b.top)
            o.append(f"| {n} | {at}{'' if at == end else ', later ' + end} | {k:.1f} | {math.log(.1) / math.log(1 - p) / b.rocks[at].pieces:.0f} | {z:.1f} |")
        o += ['', '| Chance that a piece holds anything | ' + ' | '.join(f'Level {m}' for m in [1, *marks]) + ' |', '|---|' + '---:|' * (len(marks) + 1)]
        for n, r in b.rocks.items(): o.append(f'| {n} | ' + ' | '.join(f'{100 * sum(b.chances(n, m).values()):.0f}%' if m >= r.level else '' for m in [1, *marks]) + ' |')
    used = {m for r in b.made.values() for m in r.needs}
    idle = [n for n in [*b.raw, *b.drops, *b.made] if n not in used and (n not in b.made or GAME.get(n, ('', 'Material'))[1] in ('Bar', 'Gem') or n not in GAME and not any(t in n for t in ('axe', 'sickle', 'hammer', 'needle', 'chisel')))]
    late = [f'{r.name} ({r.skill} {r.level}) needs {m} ({b.level_of(m)})' for r in b.made.values() for m in r.needs if b.level_of(m) > r.level + 3]
    new = [n for n in [*b.raw, *b.drops, *b.made] if n not in GAME]
    o += ['', '## Look at these', '', f"- No use yet: {', '.join(idle + [n for n in ('Dragonhide',) if n not in used]) or 'nothing'}.", f"- Needs a material from more than 3 levels higher: {'; '.join(late) or 'nothing'}.", f'- Items the game does not have yet: {len(new)}.']
    return '\n'.join(o) + '\n'

def moved(a, b):
    o = []
    for n in sorted({*a.made, *b.made}):
        x, y = a.made.get(n), b.made.get(n)
        if not x or not y: o.append(f"{n}: {'new' if y else 'gone'}"); continue
        d = [f'{k} {x[k]} -> {y[k]}' for k in ('level', 'count', 'skill', 'at') if x[k] != y[k]] + ([f'from {say(x.needs)} -> {say(y.needs)}'] if x.needs != y.needs else []) + ([f'risk {x.risk} -> {y.risk}'] if x.risk != y.risk else [])
        if d: o.append(f"{n}: {'; '.join(d)}")
    for n in sorted({*a.raw, *b.raw}):
        x, y = ({k: v for k, v in (s.raw.get(n) or {}).items() if k != 'line'} for s in (a, b))
        if x != y: o.append(f'{n}: ' + ('; '.join(f'{k} {x.get(k)} -> {y.get(k)}' for k in y if k in x and x[k] != y[k]) if x and y else 'new' if y else 'gone'))
    for n in sorted({*a.drops, *b.drops}):
        x, y = (', '.join(f'{num(r.gives)} from a {k}' for k, r in sorted(s.drops.get(n, {}).items())) or 'no animal' for s in (a, b))
        if x != y: o.append(f'{n}: {x} -> {y}')
    for n in sorted({*a.rocks, *b.rocks}):
        x, y = a.rocks.get(n), b.rocks.get(n)
        if not x or not y: o.append(f"{n}: {'new' if y else 'gone'}"); continue
        o += [f'{n}: {k} {x[k]} -> {y[k]}' for k in ('level', 'seconds', 'pieces', 'back', 'miss') if x[k] != y[k]]
        for m in sorted({*x.finds, *y.finds}):
            u, v = (r.finds.get(m, (0, 0))[:2] for r in (x, y))
            if u != v: o.append(f"{n}, {m}: {' to '.join(map(num, u)) + '%' if any(u) else 'never'} -> {' to '.join(map(num, v)) + '%' if any(v) else 'never'}")
    for s in GATHERING + MAKING:
        x, y = a.climb(s)[-1], b.climb(s)[-1]
        if abs(x - y) > 60: o.append(f'{s} to level {b.top}: {x / 3600:.1f} h -> {y / 3600:.1f} h')
    return o

if __name__ == '__main__':
    listed = '--list' in sys.argv; args = [a for a in sys.argv[1:] if a not in ('--dry', '--list')]; old = args.pop(args.index('--against') + 1) if '--against' in args else None
    args = [a for a in args if a != '--against']
    try: b = Balance(args[0] if args else GAME_DIR / 'assets' / 'balance.txt'); o = Balance(old, True) if old else None
    except Wrong as e: sys.exit(f'Nothing written. The balance is not right:\n{e}')
    if listed:
        for r in b.made.values(): print(f'{r.name} | {r.level} | {b.seconds(r.name):.4f} | {b.gain(r.name):.4f}')
        sys.exit()
    if o: m = moved(o, b); print(f'{len(m)} changes'); print('\n'.join(m))
    if '--dry' not in sys.argv:
        OUT.mkdir(parents=True, exist_ok=True)
        (OUT / 'recipes.md').write_text(recipes(b)); (OUT / 'report.md').write_text(report(b))
        print(f'ok: {len(b.made)} recipes, {len(b.raw)} things to gather, {len(b.rocks)} kinds of rock, {sum(map(len, b.drops.values()))} drops, {sum(bool(r.risk) for r in b.made.values())} can fail'); print(report(b))
