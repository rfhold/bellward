"""Brown boletes among curled fallen leaves."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_kit"))
from shape import *

R = random.Random(42)
t = Thing('mushrooms', {'Cap': (140, 78, 48), 'Chestnut': (112, 59, 41), 'Rim': (172, 105, 65),
                        'Stem': (213, 186, 137), 'Pores': (191, 151, 89), 'Litter': (127, 97, 61)})
stems, caps, bases = [], [], []
for i, (x, y, h) in enumerate(((-.09, .07, .31), (.19, .13, .23), (.06, -.16, .18),
                                (-.28, -.16, .13), (.31, -.09, .12))):
    b = vec(x, y, -.065)
    p = b + ring(i*2.4, .045, h)
    r = .065 + h*.35
    stems.append(tube([b, b.lerp(p, .53), p], [.52*r, .49*r, .32*r], 'Stem', 7))
    bases.append(tube([b, b.lerp(p, .11/h)], [.52*r, .45*r], 'Stem', 7))
    cap = tube([UP*r*z for z in (-.13, .02, .46, .68)], [.36*r, r, .76*r, .32*r],
               lambda j, k: ('Pores', 'Rim', 'Chestnut' if i%2 else 'Cap')[j], 9,
               ragged=lambda j, k: R.uniform(.94, 1.07))
    caps.append(cap.turned(Quaternion(ring(i), .19)).moved(p))
litter = [blade(ring(i, .12, -.015), ring(i+.37, 1, .2), UP, R.uniform(.2,.34), .12, 'Litter')
          for i in range(10)]
for state in ('full', 'picked'):
    t.add(state+'/litter', litter)
t.add('full/stems', stems)
t.add('full/caps', caps)
t.add('picked/bases', bases)
t.save()
