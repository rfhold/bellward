"""The log hall of a wooden fort, 6.4 by 4.6 m. The door looks toward -Y."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'fort-parts'))
from fort import *

t = Thing('fort-hall', colors)
W, D, H = 3.1, 2.2, 2.3
walls = [Solid.box((W*2-.1, D*2-.1, H), 'Gloom', (0, 0, -.1))]
for i in range(7):
    z, j = .16+.33*i, .28 if i % 2 else .05
    walls += [tube([(-W-j, s*D, z), (W+j, s*D, z)], [.185, .172], lambda i, k, q=R.uniform(.86, 1.12): tone(bark(i, k), q), 7, cap=tone('Sap', R.uniform(.82, 1.1))) for s in (-1, 1)]+[tube([(s*W, -D-.33+j, z), (s*W, D+.33-j, z)], [.185, .172], lambda i, k, q=R.uniform(.86, 1.12): tone(bark(i, k), q), 7, cap=tone('Sap', R.uniform(.82, 1.1))) for s in (-1, 1)]
t.add('full/walls', walls)
# Stones under the lowest logs, moss between them.
t.add('full/sill', [lump(R, (R.uniform(.5, .8), .42, .4), 9, R.choice(('Slate', 'Shale', 'Ash'))).moved(-W+.25+.78*i, s*(D+.02), .04) for i in range(8) for s in (-1, 1)]+[lump(R, (.42, R.uniform(.5, .8), .4), 9, R.choice(('Slate', 'Shale'))).moved(s*(W+.02), -D+.5+.8*i, .04) for i in range(5) for s in (-1, 1)])
gable = []
for s in (-1, 1):   # Upright boards of uneven width, a beam and a hole for smoke.
    y = -D+.02
    while y < D-.05:
        w = min(R.uniform(.26, .44), D-y); top = lambda q: 2.24+1.74*(1-abs(q)/D)
        P = [(y+.01, 2.2), (y+w-.01, 2.2), (y+w-.01, top(y+w-.01))]+([(0, top(0))] if y < 0 < y+w else [])+[(y+.01, top(y+.01))]
        d = R.uniform(.1, .15); q = R.uniform(.84, 1.14)
        gable.append(Solid.loft([[vec(s*W+e, a, b) for a, b in P] for e in ((-d, d) if s > 0 else (d, -d))], lambda i, k, q=q: tone('Board', q*.8), tone('Board', q)))
        y += w
    gable += [beam((s*(W+.16), -D-.1, 2.24), (s*(W+.16), D+.1, 2.24), .16, .2, 'Knot'), Solid.cube((.06, .5, .4), 'Gloom', (s*(W+.15), 0, 3.05)), beam((s*(W+.2), -.36, 3.0), (s*(W+.2), .36, 3.0), .1, .1, 'Sap')]
t.add('full/gables', gable)
E, L = W+.56, D+.66   # Half length and half depth of the roof.
low, high = 1.94, 4.3
roof = []
for s in (-1, 1): roof += thatch(R, ((-E, s*L, low), (E, s*L, low), (-E, 0, high), (E, 0, high)), 6)
t.add('full/roof', roof)
# A roll of straw on the ridge, held by crossed poles.
def over(x, r): return [vec(x, math.cos(a)*r*1.25, high-.02+math.sin(a)*r) for a in (k*math.tau/8 for k in range(8))]
n = 10
t.add('full/ridge', [Solid.loft([over(-E-.08+(2*E+.16)*i/n, .30*R.uniform(.9, 1.1)*(.82 if i in (0, n) else 1)) for i in range(n+1)], lambda i, k: tone('Straw', (.86, 1.0, 1.1, .94)[(i*3+k) % 4]), tone('Thatch', .7))])
cross = []
for i in range(6):
    x = -E+.3+(2*E-.6)*i/5
    for s in (-1, 1): cross.append(tube([(x-.09*s, -s*.42, high+.40), (x, s*.34, high+.27), (x+.08*s, s*1.02, high-.44)], [.05, .052, .04], bark, 5, cap='Sap'))
t.add('full/cross', cross)
# Skins thrown over the straw where it leaks, tied down with rope.
def skin(x, s, u, w, h, m):
    N = vec(0, s*(high-low), L).normalized(); down = vec(0, s*L, low-high).normalized(); c = vec(x, 0, high)+down*u+N*.3
    ring_ = [(math.cos(a)*w*(1 if k % 2 else .8), math.sin(a)*h*(.84 if k % 3 else 1.06)) for k, a in enumerate(i*math.tau/10 for i in range(10))]
    f = lambda k, z: [c+vec(1, 0, 0)*a*k+down*b*k+N*z for a, b in ring_]
    return [Solid.loft([f(1, -.1), f(1.02, -.03), f(.9, .03), f(.4, .05)], lambda i, k: tone(m, (.7, 1.18, (.94, 1.05)[k % 2])[i]), m)]+[rope([c+vec(a*w*.8, 0, 0)-down*h*.8-N*.05, c+N*.1, c-vec(a*w*.8, 0, 0)+down*h*.8-N*.05], .026) for a in (-1, 1)]
t.add('full/skins', skin(1.75, -1, 1.55, .72, .62, 'Hide')+skin(-1.9, 1, 1.3, .74, .6, 'Pelt'))
# Crossed boards at the gables.
t.add('full/verge', [beam((x*(E+.06), s*(L+.06), low+.02), (x*(E+.06), -s*.42, high+.62), .09, .26, 'Board', up=(0, 0, 1)) for x in (-1, 1) for s in (-1, 1)])
# A porch of two posts carries a strip of hide over the door.
door = -.8
t.add('full/door', [Solid.box((.18, .24, 2.1), 'Knot', (door+s*.72, -D-.2, 0)) for s in (-1, 1)]+[beam((door-.98, -D-.24, 2.14), (door+.98, -D-.24, 2.14), .24, .22, 'Bark')]+planks(R, ((door-.62, -D-.18, .06), (door+.62, -D-.18, .06), (door-.62, -D-.18, 2.02), (door+.62, -D-.18, 2.02)), 'Plank', .31, .1)
      +[Solid.box((1.1, .07, .11), 'Iron', (door-.04, -D-.31, z)) for z in (.45, 1.5)]+[lump(R, (.13, .1, .16), 7, 'Brass').moved(door+.44, -D-.33, 1.02), lump(R, (1.7, .85, .3), 11, 'Ash').moved(door, -D-.62, .02)])
t.add('full/window', [Solid.box((.98, .16, .12), 'Knot', (1.5, -D-.2, z)) for z in (.96, 1.66)]+[Solid.box((.12, .16, .82), 'Knot', (1.5+s*.43, -D-.21, .92)) for s in (-1, 1)]+[Solid.box((.78, .1, .6), 'glow window', (1.5, -D-.17, 1.07)), Solid.box((.07, .1, .6), 'Knot', (1.5, -D-.24, 1.07)), Solid.box((1.1, .24, .08), 'Plank', (1.5, -D-.26, .88))])
t.add('full/signs', skull(door, -D-.46, 2.3, 1.15)+torch(.22, -D-.62, 1.74, .85)+cloth(2.62, -D-.3, 2.0, .62, 1.3, 'Red', False))
t.add('full/foot', tufts(R, [(R.uniform(-W, W), s*(D+.36)) for s in (-1, 1) for _ in range(7)]))
t.save()
