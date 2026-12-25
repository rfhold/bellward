"""Mussels: dark blue shells crowded on a wet stone, some open."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_kit"))
from shape import *
R = random.Random(52)
t = Thing('mussels', {'Mussel': (50, 56, 78), 'Mussel light': (84, 92, 116), 'Mussel dark': (34, 36, 52), 'Mussel inside': (196, 196, 208), 'Mussel flesh': (216, 146, 88), 'Wet stone': (82, 84, 88), 'Wet stone light': (102, 104, 106), 'Wet stone dark': (60, 62, 68), 'Mussel beard': (72, 60, 46)})
gray = shade(random.Random(3), ('Wet stone dark', 'Wet stone', 'Wet stone light'), .5)
stone = [lump(random.Random(4), (.86, .66, .36), 14).moved(0, 0, .02), lump(random.Random(6), (.40, .34, .22), 9).moved(.36, -.22, 0)]
stone = [s.painted(gray).clip(-UP, .08, 'Wet stone dark') for s in stone]
t.add('full/stone', stone); t.add('picked/stone', stone)
SHAPE = [(0, 0), (.34, .22), (.74, .29), (.98, .14), (.96, -.08), (.70, -.20), (.30, -.15)]


def valve(at, along, up, long, inside='Mussel dark', domed=.17):
    along = along.normalized(); side = up.cross(along).normalized(); up = along.cross(side)
    P = [at + (along * x + side * y) * long for x, y in SHAPE]; top = at + (along * .52 + side * .03 + up * domed) * long; low = at + (along * .5 - up * (-.03 if inside != 'Mussel dark' else domed)) * long; n = len(P)
    return Solid([f for k in range(n) for f in (([P[k], P[(k + 1) % n], top], ('Mussel dark', 'Mussel', 'Mussel light', 'Mussel light', 'Mussel', 'Mussel', 'Mussel dark')[k]), ([P[(k + 1) % n], P[k], low], inside))])


def ground(x, y):
    """Height of the stone and its slope."""
    best, up = -1, UP
    for s in stone:
        z, m = 9, UP
        for P, _ in s.faces:
            n = (P[1] - P[0]).cross(P[2] - P[0]).normalized()
            if n.z > .05: h = P[0].z - (n.x * (x - P[0].x) + n.y * (y - P[0].y)) / n.z; z, m = (h, n) if h < z else (z, m)
        if z > best: best, up = z, m
    return max(best, 0), up


shells, flesh = [], []
SPOTS = [(i * 2.39996, .30 * math.sqrt((i + .4) / 16)) for i in range(16)]
for i, (a, q) in enumerate(SPOTS):   # crowded every way, the middle ones on top of the others
    x, y = math.cos(a) * q * 1.25 - .02, math.sin(a) * q; z, n = ground(x, y); n = (n + UP * .6).normalized(); b = R.uniform(0, 6.3)
    flat = ring(b); flat = (flat - n * flat.dot(n)).normalized(); d = (flat + n * R.uniform(.05, .55)).normalized(); long = R.uniform(.23, .29)
    at = vec(x, y, z + .025 + .055 * (1 - q / .30)) - flat * long * .5
    side = d.cross(n).normalized(); up = Quaternion(d, R.uniform(-.8, .8)) @ side.cross(d); up = up if up.z > 0 else -up
    if i not in (4, 9, 13): shells.append(valve(at, d, up, long)); continue
    lid = d.cross(up)   # open: the upper half stands up from the lower one
    for s in (-1, 1): shells.append(valve(at + up * s * .004, Quaternion(lid, rad(20) * s) @ d, up * s, long * 1.05, 'Mussel inside', .15))
    flesh.append(blade(at + d * .06, d, up, long * .72, long * .30, 'Mussel flesh'))
t.add('full/shells', shells, .001); t.add('full/flesh', flesh, .001)
left = []
for x, y, b in ((-.12, .04, 1), (.14, -.10, 3.4), (.04, .14, 5), (.34, -.2, 2)): z, n = ground(x, y); left += [blade(vec(x, y, z - .004), ring(b + k) + n * .2, n, .06, .02, 'Mussel beard') for k in (0, 1.4)]
t.add('picked/beards', left, .0005)
z, n = ground(-.44, -.28); t.add('picked/empty shell', [valve(vec(-.52, -.30, .05), vec(1, .3, .05), -UP, .16, 'Mussel inside', .15)], .001)
t.save()
