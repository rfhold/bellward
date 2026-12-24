import sys; sys.path.insert(0, __file__.rsplit('/', 1)[0])
from draw import *
import copy
OUT = sys.argv[sys.argv.index('--')+1]; T0 = rows.load(); r = rows.parts; C = []
_p = Placed.__init__
def init(self, it, k, parts):
    parts = copy.deepcopy(parts); m = init.m
    for q in parts:
        if 'mix' in q: q['mix'] = m
    _p(self, it, k, parts)
Placed.__init__ = init
import draw
_f = draw.figure
def fig(c, tune=None): init.m = c['mix']; return _f(c, tune)
draw.figure = fig
for kn, w in (('ferryman', 'K03'), ('reed-cutter', 'K04'), ('hearth-keeper', 'K01')):
    for m in (.5, .75, 1.):
        for p in ('cast raised', 'sword windup', 'bow draw'):
            for az in (20, 200): C.append(dict(k=kn, worn=[w], pose=p, az=az, el=8, span=.95, at=(0, 1.45, 0), mix=m, label=f'{kn[:5]} {w} {m} {p}'))
sheet(OUT, C, 6, (330, 260), T0)
