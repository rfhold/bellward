"""final.py WHAT: KEEPER, motion or motion-2; draws from fit.json only"""
import sys; sys.path.insert(0, __file__.rsplit('/', 1)[0])
from draw import *
from sets import SETS
w = sys.argv[sys.argv.index('--')+1]; C = []
if w.startswith('motion'):
    for k in ('reed-cutter', 'ferryman', 'hearth-keeper'):
        for s in (('3', '4', 'cloth') if w == 'motion' else ('1', '5', 'linen')):
            for p, az in (('walk 1', 30), ('run 1', 30), ('crouch 2', 30), ('jump 1', 30), ('cast raised', 25), ('sword windup', 25), ('sword follow', 25), ('bow draw', 200)): C.append(dict(k=k, worn=SETS[s], pose=p, az=az, el=6, span=2.15, at=(0, 1.0 if p[:4] != 'jump' else 1.25, 0), label=f'{k[:6]} {s} {p}'))
    sheet(HERE / f'{w}.jpg', C, 8, (250, 320))
else:
    k = keeper(w); hd = k.head['Head'][1] + .06; view = dict(J=(.85, hd), K=(1.05, 1.2), L=(1.15, .5), M=(.75, .3), N=(.95, .95))
    for t in ITEMS:
        for az in (20, 200): sp, y = view[t[0]]; C.append(dict(k=w, worn=[t], az=az, el=6, span=sp, at=(0, y, 0), label=f'{t} ' + ('front' if az == 20 else 'back')))
    for s, x in SETS.items():
        for az in (20, 200): C.append(dict(k=w, worn=x, az=az, el=5, span=2.1, at=(0, 1.0, 0), label=f'set {s}'))
    sheet(HERE / f'sheet-{w}.jpg', C, 10, (250, 280))
