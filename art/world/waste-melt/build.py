"""A stand of basalt that dragon fire has run over: columns behind, and before them the stone that
flowed down, set in fat lobes and still hot at the toe."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'waste-parts'))
from cinder import *
import random

R = random.Random(23)
colors = dict(colors, Glass=(74, 48, 50), Sheen=(118, 78, 70), Skin=(52, 34, 38), Baked=(134, 62, 40), **{'glow toe': (255, 108, 32)})
t = Thing('waste-melt', colors)


def pillar(x, y, r, h, cut):
    n = 6; a = R.random()
    edge = [ring(a+math.tau*k/n, r*R.uniform(.92, 1.08)) for k in range(n)]
    tip = lambda p, z: vec(x+p.x, y+p.y, z+p.y*cut)
    return Solid.loft([[vec(x+p.x*1.04, y+p.y*1.04, -.2) for p in edge], [vec(x+p.x, y+p.y, .5) for p in edge], [tip(p, h-.14) for p in edge], [tip(p*.84, h) for p in edge]], lambda j, k: ('Baked', 'Glass', 'Sheen')[j], cap1='Glass')


t.add('full/pillars', [pillar(-.75, .55, .82, 2.5, .28), pillar(.55, .75, .86, 3.1, .34), pillar(1.7, .4, .68, 1.7, .3), pillar(-1.85, .25, .62, 1.35, .25)])


def flow(x, w, top, y0, y1):
    """One lobe: from the broken heads down the front, fat at the foot."""
    rows = []
    for y, z, s in ((y0, top, .55), (y0-.45, top-.12, .75), (y0-.8, top*.62, .8), (y0-1.0, top*.3, .95), (y1, .36, 1.12), (y1-.35, -.1, .9)):
        rows.append([vec(x-w*s, y+.45, z-.45), vec(x-w*s*.75, y, z-.05), vec(x-w*s*.2, y-.22, z+.12), vec(x+w*s*.35, y-.2, z+.1), vec(x+w*s*.85, y+.05, z-.08), vec(x+w*s, y+.5, z-.5)])
    return Solid.loft(rows, lambda i, k: ('Sheen', 'Glass', 'Sheen' if k == 2 else 'Glass', 'Glass', 'Baked')[i] if k < 5 else 'Skin', cap0='Glass', cap1='Baked')


t.add('full/flow', [flow(-1.0, .85, 2.2, .1, -1.55)]); t.add('full/flow b', [flow(.5, 1.0, 2.75, .2, -1.9)]); t.add('full/flow c', [flow(1.8, .7, 1.5, -.1, -1.25)])
t.add('full/toe', [lump(R, (1.5, .5, .22), 10, 'glow toe').moved(.45, -2.05, .02), lump(R, (.9, .4, .18), 9, 'glow toe').moved(-1.1, -1.78, .02)])
t.save()
