"""Spiderling. blender -b -t 1 --factory-startup --python-exit-code 1 -P build.py
Drawn at the size of the spider and made SMALL times as large at the end: a round rust abdomen with two dark bands, on thin legs. All eyes."""
import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent
sys.dont_write_bytecode = True; sys.path.insert(0, str(HERE.parent / '_kit'))
import numpy as np

import claws
import many
import shape
from shape import color, ring, tube

SMALL = .182
# the young of the queen: her rust and wine below, but a pale back and pale shins, for something so small is lost on a dark floor, and it bites
HOAR = color(206, 190, 162)
BAND, COPPER, RUST, UMBER, EYE = color(190, 170, 142), color(168, 98, 72), color(134, 70, 54), color(50, 35, 39), color(254, 172, 52)


class Model(shape.Model):
    def join(self, *a, **k):
        out = super().join(*a, **k)
        for p in out.values(): p['v'] = p['v'] * SMALL
        return out


J = {'Hips': (None, (0, .37, .12)), 'Abdomen': ('Hips', (0, .40, .04)), 'Head': ('Hips', (0, .41, .25)), 'Palps': ('Head', (0, .37, .34))}
TOES = ((.58, .86), (.95, .40), (.93, -.20), (.64, -.84))
LEGS = many.legs(J, [((.085, .345, .250), TOES[0], (.34, .700), (.77, .29)), ((.095, .345, .190), TOES[1], (.34, .670), (.77, .27)), ((.095, .345, .130), TOES[2], (.34, .640), (.77, .26)), ((.085, .345, .070), TOES[3], (.32, .700), (.78, .30))])

Model.tones = (.95, .98, 1., 1.03)
m = Model(5)
SIX = ((0, 0), (.16, .86), (.62, 1), (1, 0))
m.shell('Body', [ring(a, b, w, SIX) for a, b, w in (((.030, .430), (.035, .335), .050), ((.120, .490), (.125, .275), .138), ((.230, .500), (.230, .280), .128), ((.345, .470), (.345, .320), .074))], {'Hips': 1}, lambda c, n, i: (UMBER if n[1] < -.2 else HOAR if n[1] > .7 else RUST, 1), rough=.004)
m.shell('Head', tube([(.050, .380, .310), (.054, .355, .385), (.040, .285, .410)], (.052, .058, .030), 4, False, (0, 1, .3)), {'Head': 1}, lambda c, n, i: (UMBER, 1), mirror=True, caps=(0, .02))
for x, y, z, r in ((.042, .462, .372, .044), (.092, .492, .318, .030)): m.shell('Eyes', tube([(x, y, z - r), (x * 1.1, y + r * .2, z + r)], (r,), 4), {'Head': 1}, lambda c, n, i: (EYE, 0), mirror=True)
m.shell('Palps', tube([(.070, .360, .330), (.110, .400, .430), (.115, .230, .520)], (.022, .024), 3), {'Palps': 1}, lambda c, n, i: (RUST, 1), mirror=True)
EGG = ((0, 0), (.06, .52), (.30, .92), (.62, .96), (.92, .50), (1, 0))


def pelt(c, n, i):
    if n[1] < -.4: return RUST, 1
    if n[1] < .2: return RUST * .86, 1
    return (HOAR, HOAR, UMBER, HOAR * .9, RUST)[min(i, 4)], 1


m.shell('Abdomen', [ring(a, b, w, EGG) for a, b, w in (((.050, .440), (.045, .360), .040), ((-.040, .570), (-.020, .265), .180), ((-.160, .635), (-.140, .205), .262), ((-.290, .610), (-.270, .215), .250), ((-.400, .510), (-.380, .285), .150))], {'Abdomen': 1}, pelt, rough=.004, caps=(0, .05))
femur, shin, foot = (lambda c, n, i: (RUST, 1)), (lambda c, n, i: (BAND, 1)), (lambda c, n, i: (UMBER, 1))
ROWS = (('Femora', ((-.05, .032, 0), (.45, .050, 0), (1., .036, 0)), 0, .016), ('Tibiae', ((-.04, .036, 0), (1., .030, 0)), 0, 0), ('Feet', ((-.04, .027, 0), (.40, .025, 0)), 0, 0))
for i, toe in enumerate(TOES, 1):
    pts = [np.array(J[f'{b}{i}.L'][1]) for b in ('Coxa', 'Knee', 'Foot')] + [np.array([toe[0], 0, toe[1]])]
    for j, (part, row, _, bow) in enumerate(ROWS):
        a, b = pts[j], pts[j + 1]; path = [a + (b - a) * q[0] + np.array([0, bow * np.sin(np.pi * min(1, max(0, q[0]))), 0]) for q in row]
        m.shell(part + (' 2' if i % 2 and not j else ''), tube(path + ([b] if j == 2 else []), [q[1] * (1.08 if i in (1, 4) else 1) for q in row], 3 if j else 4, j == 2, (0, 1, 0)), {f'{("Coxa", "Knee", "Foot")[j]}{i}.L': 1}, (femur, shin, foot)[j], mirror=True)

J = {k: (up, tuple(np.array(at) * SMALL)) for k, (up, at) in J.items()}
for leg in LEGS.values(): leg.toe = leg.toe * SMALL
at = lambda *p: tuple(round(q * SMALL, 5) for q in p); T0 = TOES[0]
rig = many.Rig(J, LEGS)
anchors = {'Cast.L': ('Foot1.L', at(T0[0], .02, T0[1])), 'Cast.R': ('Foot1.R', at(-T0[0], .02, T0[1])), 'Mouth': ('Head', at(0, .28, .43)), 'Spinner': ('Abdomen', at(0, .40, -.44)), 'Back': ('Hips', at(0, .50, .16)), 'HeadTop': ('Head', at(0, .51, .30)), 'Belly': ('Hips', at(0, .27, .16))}
style = many.Style(.55 * SMALL, walk=(1.7455, 10, .58, .22, (.10, .10, -.06, .04)), run=(2.9091, 6, .36, .28, (.18, .19, -.16, .10)), lift=1.6, rise=1.5, fall=.35)


def clips(s):
    out = many.clips(s); del out['Web']; fall, *more = out['Drop']
    def light(s, t, T): p = fall(s, t, T); p.move[1] = max(p.move[1], -.34 * s.size); return p
    return out | {'Drop': (light, *more)}


claws.build(HERE, 'spiderling', m, rig, clips, style, anchors, dict(height=.13, shoulder=.10, radius=.12, mass=.4))
