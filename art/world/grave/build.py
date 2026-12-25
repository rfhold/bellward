"""Grave: heaped soil edged with fieldstones, a hewn blank slab at the head."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_kit"))
from shape import *
t = Thing('grave', {'Soil': (98, 77, 56), 'Soil light': (117, 94, 69), 'Soil dark': (74, 58, 45), 'Fieldstone': (122, 118, 112), 'Fieldstone light': (144, 139, 131), 'Fieldstone dark': (92, 88, 88),
                    'Headstone': (160, 151, 137), 'Headstone light': (182, 172, 155), 'Headstone dark': (124, 116, 108), 'leaf grass': (92, 110, 62), 'leaf grass light': (112, 128, 74)})
spin = lambda a, axis='Z': Matrix.Rotation(rad(a), 4, axis)
soil = lambda s, n: s.painted(shade(random.Random(n), ('Soil dark', 'Soil', 'Soil light'), .4))
stone = lambda s, n: s.painted(shade(random.Random(n), ('Fieldstone dark', 'Fieldstone', 'Fieldstone light')))


def mound():
    rnd = random.Random(7); s = Solid.box((.78, 1.54, .40), 'rock', (0, -.12, -.10)); c = vec(0, -.12, 0)
    for count, tilt, inset, z, off in ((12, .8, 1, 0, .5), (9, 2.1, .72, .15, .5)):   # sides, then shoulders
        for i in range(count):
            a = (i + off) * math.tau / count + rnd.uniform(-.13, .13); n = ring(a, 1, tilt * rnd.uniform(.85, 1.15))
            e = (abs(math.cos(a) * .385) ** 1.3 + abs(math.sin(a) * .76) ** 1.3) ** (1 / 1.3)
            s = s.clip(n, n.dot(c) + e * inset * rnd.uniform(.96, 1.04) + z * n.z, 'rock')
    return s.clip(vec(.07, .12, 1), .262, 'rock').clip(vec(-.10, -.12, 1), .262, 'rock')


clods = (((.34, -.66, 0), (.26, .22, .12)), ((-.38, -.14, 0), (.20, .32, .12)), ((-.16, -.88, 0), (.30, .16, .10)), ((.05, .57, .06), (.42, .16, .15)))
t.add('full/mound', [soil(mound(), 3)] + [soil(lump(random.Random(20 + i), s, 8).moved(p), i) for i, (p, s) in enumerate(clods)])

rnd = random.Random(31); edge = []
for i, (x, y, w, d, h, a) in enumerate(((.40, .38, .27, .19, .17, 78), (.43, .10, .21, .16, .12, 100), (.41, -.24, .31, .18, .15, 86), (-.41, .30, .33, .20, .17, 97), (-.42, -.46, .24, .17, .13, 80), (.13, -.90, .27, .17, .13, 12))):
    edge.append(stone(lump(rnd, (w, d, h), 8).turned(spin(a)).moved(x, y, .015), i))
t.add('full/stones', edge)

s = Solid.box((.52, .17, .98), 'rock', (0, 0, -.12))
for n, d in (((1, 0, .06), .245), ((-1, 0, .09), .252), ((.95, 0, 1), .925), ((-.70, 0, 1), .905), ((.10, 0, 1), .84), ((0, 1, .10), .085),
             ((.13, -1, .10), .094), ((-.16, -1, .06), .093), ((.03, -1, .30), .315)): s = s.clip(n, d, 'rock')
for n, d in (((1, -1, .1), .287), ((-1, -1, -.1), .286), ((.6, -1.1, 1), .955), ((-.35, -1, 1), .90), ((-.2, 1, 1), .90)): s = s.clip(n, d, 'Headstone light')
s = s.painted(shade(random.Random(5), ('Headstone dark', 'Headstone', 'Headstone light'), .6))
t.add('full/marker', [s.turned(spin(-3, 'X') @ spin(2, 'Y')).moved(0, .68, 0)])

grass = []
for i, (x, y) in enumerate(((.33, .60), (-.47, .02), (.38, -.86))):
    r = random.Random(50 + i)
    for k in range(3):
        a = k * 2.1 + i; m = ('leaf grass', 'leaf grass light')[k % 2]
        grass.append(blade(ring(a, .025, -.05) + vec(x, y, 0), ring(a + r.uniform(-.3, .3), .4, 1), ring(a + math.pi, .5, .4), r.uniform(.17, .28), .065, m))
t.add('full/grass', grass, .001)
t.empty('Stand', (0, -1.25, 0))
t.save()
