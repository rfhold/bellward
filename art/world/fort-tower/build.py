"""A watchtower of a wooden fort: four legs in a log base, a floor with a rail, and a roof of hides."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'fort-parts'))
from fort import *

t = Thing('fort-tower', colors)
base = [stake(-1.3+.433*i, s*1.34, R.uniform(2.3, 2.75), .21) for s in (-1, 1) for i in range(7)]+[stake(s*1.34, -.88+.44*i, R.uniform(2.3, 2.75), .21) for s in (-1, 1) for i in range(5)]
t.add('full/base', base)
t.add('full/legs', [tube([(a*1.12, b*1.12, 0), (a*.98, b*.98, 5.35)], [.17, .13], bark, 7, cap='Sap') for a in (-1, 1) for b in (-1, 1)])
t.add('full/floor', [Solid.box((.45, 3.1, .12), ('Plank', 'Board')[i % 2], (-1.38+.46*i, 0, 3.3)) for i in range(7)]+[beam((s*1.05, -1.5, 3.22), (s*1.05, 1.5, 3.22), .16, .16, 'Knot') for s in (-1, 1)])
rails = [rail((-1.5, s*1.42, z), (1.5, s*1.42, z), .06) for s in (-1, 1) for z in (3.75, 4.1)]+[rail((s*1.42, -1.5, z), (s*1.42, 1.5, z), .06) for s in (-1, 1) for z in (3.75, 4.1)]
rails += [Solid.box((.36, .07, .74), ('Board', 'Plank')[i % 2], (-1.2+.48*i, -1.5, 3.4)) for i in range(6)]
t.add('full/rails', rails)
def eave(k, z, s=0): return [vec(a*k, b*k, z+(s if i % 2 else 0)) for i, (a, b) in enumerate(((-1, -1), (0, -1.06), (1, -1), (1.06, 0), (1, 1), (0, 1.06), (-1, 1), (-1.06, 0)))]
t.add('full/roof', [Solid.loft([eave(1.72, 5.12, .1), eave(1.0, 5.72, -.04), [vec(0, 0, 6.35)]], lambda i, k: ('Hide', 'Pelt', 'Hide', 'Binding', 'Pelt', 'Hide', 'Pelt', 'Hide')[(k+3*i) % 8], cap0='Smoke'), tube([(0, 0, 6.2), (0, 0, 6.85)], [.05, .035], 'Knot', 5)])
t.add('full/ladder', [rail((s*.24, 2.2, -.1), (s*.24, 1.5, 3.5), .05) for s in (-1, 1)]+[rail((-.24, 2.2-.7*(z+.1)/3.6, z), (.24, 2.2-.7*(z+.1)/3.6, z), .035) for z in (.4, .85, 1.3, 1.75, 2.2, 2.65, 3.1)])
t.add('full/cloth', cloth(0, -1.6, 3.42, .9, 1.5, 'Red', False)); t.add('full/torch', torch(-1.05, -1.62, 3.95, .9))
t.save()
