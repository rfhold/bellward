"""A watchtower of a wooden fort: four legs in a log base, a floor with a rail, and a roof of hides."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'fort-parts'))
from fort import *

t = Thing('fort-tower', colors)
base = [stake(-1.3+.433*i, s*1.34, R.uniform(2.3, 2.75), .21) for s in (-1, 1) for i in range(7)]+[stake(s*1.34, -.88+.44*i, R.uniform(2.3, 2.75), .21) for s in (-1, 1) for i in range(5)]
t.add('full/base', base)
t.add('full/legs', [tube([(a*1.12, b*1.12, 0), (a*.98, b*.98, 5.35)], [.17, .13], bark, 7, cap='Sap') for a in (-1, 1) for b in (-1, 1)])
t.add('full/floor', [Solid.box((.45, 3.1, .12), ('Plank', 'Board')[i % 2], (-1.38+.46*i, R.uniform(-.05, .05), 3.3)) for i in range(7)]+[beam((s*1.05, -1.62, 3.22), (s*1.05, 1.62, 3.22), .17, .17, 'Knot') for s in (-1, 1)])
# Braces under the floor and rope where they cross the legs.
t.add('full/braces', [rail((s*1.08, -1.0, 2.5), (s*1.02, 1.0, 3.2), .07) for s in (-1, 1)]+[rail((-1.02, s*1.06, 2.5), (1.02, s*1.06, 3.2), .07) for s in (-1, 1)])
rails = [rail((-1.55, s*1.42, z), (1.55, s*1.42, z), .06) for s in (-1, 1) for z in (3.75, 4.1)]+[rail((s*1.42, -1.55, z), (s*1.42, 1.55, z), .06) for s in (-1, 1) for z in (3.75, 4.1)]
for i in range(7):   # Shields and split boards guard the front.
    h = R.uniform(.62, .92)
    rails.append(Solid.loft([[vec(-1.32+.44*i+a, -1.5+d, z) for a, z in ((-.18, 3.36), (.18, 3.36), (.18, 3.36+h-.1), (.02, 3.36+h), (-.18, 3.36+h-.14))] for d in (.03, -.05)], lambda a, b: tone(('Board', 'Plank')[i % 2], (.8, 1.1, 1.25, 1.25, .95)[b]), cap1=tone(('Board', 'Plank')[i % 2], R.uniform(.88, 1.1))))
t.add('full/rails', rails)
def disc(x, y, z, r, m):
    P = [(r, 0, m), (r, -.06, 'Iron'), (r*.86, -.085, m), (r*.3, -.13, m), (r*.27, -.19, 'Iron'), (r*.1, -.23, 'Iron')]
    return Solid.loft([[vec(x+math.cos(q*math.tau/10)*a, y+b, z+math.sin(q*math.tau/10)*a) for q in range(10)] for a, b, _ in P], lambda i, k: tone(P[i][2], (1.1, .92)[k//2 % 2]*(1.3 if P[i][2] == 'Iron' else 1)))
t.add('full/shields', [disc(-.95, -1.6, 3.8, .37, 'Wine'), disc(.98, -1.6, 3.86, .37, 'Ochre')])
# Skins over eight poles. The ends of the poles stand out.
rim = [vec(a*1.74, b*1.74, 5.0+(.16 if i % 2 else 0)) for i, (a, b) in enumerate(((-1, -1), (0, -1.1), (1, -1), (1.1, 0), (1, 1), (0, 1.1), (-1, 1), (-1.1, 0)))]
peak = vec(0, 0, 6.42)
t.add('full/roof', hides(R, rim, peak, sag=.26))
t.add('full/poles', [rail(peak+(p-peak)*.1+UP*-.1, p+(p-peak)*.12-UP*.09, .05) for p in rim]+[rail((s*1.0, -1.05, 5.2), (s*1.0, 1.05, 5.2), .07) for s in (-1, 1)]+[tube([(a*.03, b*.03, 6.2), (a*.12, b*.12, 6.55), (a*.26, b*.22, 6.86)], [.045, .04, .02], 'Knot', 5) for a, b in ((-1, -.3), (.8, -.7), (.2, 1))])
t.add('full/top', wound((0, 0, 6.28), (0, 0, 6.46), .13, turns=3, thin=.07))
t.add('full/ladder', [rail((s*.24, 2.2, -.1), (s*.24, 1.5, 3.5), .05) for s in (-1, 1)]+[rail((-.26, 2.2-.7*(z+.1)/3.6, z), (.26, 2.2-.7*(z+.1)/3.6, z), .035) for z in (.4, .85, 1.3, 1.75, 2.2, 2.65, 3.1)])
t.add('full/cloth', cloth(0, -1.7, 3.4, .95, 1.55, 'Red', False)); t.add('full/torch', torch(-1.45, -1.62, 4.0, .9))
t.add('full/foot', foot(-1.6, 1.6, -.95)+tufts(R, [(s*1.62, y) for s in (-1, 1) for y in (-.9, .1, 1.)]))
t.save()
