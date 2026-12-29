"""A goblin hut of hides and scrap iron on bent ribs."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'ember-parts'))
from ember import *

t = Thing('ember-hut', colors)
def rib(x): return [vec(x, math.cos(a)*1.5, math.sin(a)*2.1*(1-.06*abs(x))) for a in [math.pi*i/8 for i in range(9)]]
skin = []
for i in range(5):
    a, b = -1.7+.68*i, -1.7+.68*(i+1)
    A, B_ = rib(a), rib(b)
    for k in range(8):
        n = vec(0, (A[k].y+A[k+1].y)/2, (A[k].z+A[k+1].z)/2).normalized()*.07
        skin.append(Solid.loft([[A[k], A[k+1], A[k+1]-n, A[k]-n], [B_[k], B_[k+1], B_[k+1]-n, B_[k]-n]], R.choice(('Hide', 'Hide', 'Tan', 'Rust', 'Dull'))))
t.add('full/skin', skin)
t.add('full/ribs', [tube([tuple(p*1.03) if False else (p.x, p.y*1.04, p.z*1.03) for p in rib(x)], [.06]*9, 'Bone', 5) for x in (-1.7, -.34, 1.02, 1.7)])
def end(x, m): P = rib(x); return Solid.loft([P, [p+vec(.08, 0, 0) for p in P]], m)
t.add('full/ends', [end(-1.68, 'Hide'), end(1.6, 'Scoria')])
t.add('full/door', [Solid.box((.08, .9, 1.35), 'Pit', (1.7, 0, -.05)), Solid.box((.06, .7, 1.1), 'glow window', (1.72, .02, .05)), Solid.box((.08, .42, 1.25), 'Tan', (1.77, -.32, .05)), beam((1.75, -.6, 1.36), (1.75, .6, 1.42), .12, .12, 'Bone')])
t.add('full/chimney', [tube([(-.6, .3, 1.8), (-.6, .3, 2.55), (-.45, .3, 2.85)], [.16, .15, .15], 'Iron', 7, cap='Pit')])
t.add('full/clutter', [spoil(R, 1.9, 1.2, .4), Solid.box((.5, .4, .4), 'Wood', (1.95, -1.15, -.05))])
t.save()
