"""A spiny crab carapace among tide-worn pebbles."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_kit"))
from shape import *

R = random.Random(31)
t = Thing('shell', {'Rust': (171, 80, 48), 'Back': (195, 101, 63), 'Edge': (229, 151, 92),
                    'Inside': (243, 204, 161), 'Sand': (169, 143, 113), 'Flint': (118, 106, 99)})
bed = [lump(R, (.38, .3, .14), 10, 'Sand')]
for i in range(8):
    bed.append(lump(R, (.15, .11, .12), 8, 'Sand' if i%3 else 'Flint').moved(ring(i*2.4, .23+.023*i)))
for state in ('full', 'picked'):
    t.add(state+'/pebbles', bed)
rows = [[vec(.243*r*math.cos(a), .185*r*math.sin(a), z+.017*math.sin(a))
         for a in (math.tau*k/12 for k in range(12))]
        for r, z in ((.84, .043), (1, .078), (.78, .142), (.4, .184))]
cap = Solid.loft(rows, lambda i, k: ('Edge', 'Rust', 'Back')[i], 'Inside', 'Back')
spines = [blade(ring(a, .18, .105), ring(a, 1, -.23), UP, .14, .09, 'Edge')
          for side in (0, math.pi) for a in (side-.4, side, side+.4)]
t.add('full/carapace', [cap] + spines)
t.save()
