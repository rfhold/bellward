"""A stone Warden on its base, twice as tall as a human, beside the gate."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "bell-parts"))
from bell import *

t = Thing('bell-warden', colors)
t.add('full/base', course(-1.05, 1.05, 0, -.17, 2.1, .55, 1.05, m=('Joint', 'Dark')) + course(-.9, .9, 0, .38, 1.8, .42, .9) + [Solid.box((1.5, 1.5, .16), 'Lit', (0, 0, .8))])
def limb(points, radii, m='Stone', n=8): return tube(points, radii, lambda i, k: tone(m, (.88, 1.04, 1.14, 1.)[k % 4]), n)
body = [limb([(s*.3, 0, .96), (s*.29, -.03, 1.75), (s*.25, 0, 2.5)], [.2, .19, .25]) for s in (-1, 1)]
body += [Solid.box((.32, .52, .2), 'Dark', (s*.3, -.08, .95)) for s in (-1, 1)]
body.append(Solid.loft([[vec(math.cos(k*math.tau/10)*a, math.sin(k*math.tau/10)*b, z) for k in range(10)] for a, b, z in ((.56, .42, 2.05), (.46, .34, 2.6), (.6, .42, 3.2), (.66, .4, 3.55), (.24, .22, 3.78))], 'Stone', cap0='Dark', cap1='Lit'))
t.add('full/body', body)
t.add('full/belt', [Solid.loft([[vec(math.cos(k*math.tau/10)*.51, math.sin(k*math.tau/10)*.39, z) for k in range(10)] for z in (2.52, 2.68)], 'Gilt', cap0='Gilt', cap1='Gilt'), Solid.box((.3, .05, .85), 'Gilt', (0, -.42, 1.72))])
arms = [limb([(-.68, 0, 3.45), (-.86, -.12, 2.95), (-.74, -.5, 2.7)], [.2, .17, .14]), limb([(.68, 0, 3.45), (.8, -.2, 3.), (.35, -.5, 2.85)], [.2, .17, .14])]
arms += [lump(R, (.56, .54, .4), 10, 'Gilt').moved(s*.7, 0, 3.52) for s in (-1, 1)]
t.add('full/arms', arms)
t.add('full/head', [lump(R, (.44, .48, .56), 12, 'Dark').moved(0, -.02, 4.06), Solid.loft([[vec(math.cos(k*math.tau/10)*r, math.sin(k*math.tau/10)*r*1.08, z) for k in range(10)] for r, z in ((.31, 4.02), (.32, 4.24), (.2, 4.46), (.04, 4.54))], 'Gilt', cap0='Gilt', cap1='Gilt'), Solid.box((.08, .62, .24), 'Blue', (0, .02, 4.42))])
def fold(u, v):
    w = .6+.38*v; back = .34+.2*v
    return vec((u*2-1)*w, back+.16*math.sin(math.pi*u)+.05*math.sin(u*4*math.tau)*(.3+v), 3.66-2.72*v)
t.add('full/cape', [sheet(fold, 14, 4, lambda i, j: tone('Slate', 1.+.16*math.cos((i+.5)/14*4*math.tau)), .06, (0, 1, 0))])
halberd = [tube([(-.78, -.58, .9), (-.78, -.58, 5.0)], [.055, .055], 'Beam', 6), Solid.loft([[vec(-.78+a*.13, -.58+b*.05, 5.) for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1))], [vec(-.78, -.58, 5.75)]], 'Gilt')]
x, y = -.78, -.58
def blade_of(points, k=.04):
    """Flat steel with a sharp edge: thick in the middle, thin along its outline."""
    P = [vec(x+a, y, z) for a, z in points]; mid = sum(P, Vector())/len(P)
    return Solid.loft([[mid.lerp(p, .82)+vec(0, s*k, 0) if s else p for p in P] for s in (-1, 0, 1)], lambda i, q: tone('Gilt', 1.15 if q % 2 else 1.), cap0='Gilt', cap1='Gilt')
halberd.append(blade_of([(-.03, 4.52), (-.3, 4.3), (-.56, 4.36), (-.66, 4.64), (-.56, 4.94), (-.3, 5.), (-.03, 4.84)]))
halberd.append(blade_of([(.03, 4.56), (.2, 4.6), (.46, 4.5), (.22, 4.78), (.03, 4.8)]))
t.add('full/halberd', halberd)
t.save()
