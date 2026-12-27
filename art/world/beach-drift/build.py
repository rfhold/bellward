"""A stripped branch with a broken fork."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_kit"))
from shape import *

R = random.Random(30)
t = Thing('beach-drift', {
    'Grain': (142, 110, 83), 'Wood': (167, 135, 104), 'Pith': (199, 170, 129),
    'Shadow': (110, 87, 69)})
wood = []


def limb(path, radii):
    grain = R.choices(('Grain', 'Wood', 'Pith', 'Shadow'), (3, 5, 2, 1), k=7)
    wood.append(tube(path, radii, lambda i, k: grain[k], 7, cap='Pith',
                     ragged=lambda i, k: R.uniform(.82, 1.15)))


limb([(-1.57, .22, .06), (-.99, .04, .12), (-.45, .1, .14), (.4, -.14, .07),
      (1.03, .08, .14), (1.55, .05, .26)], [.14, .22, .18, .138, .11, .058])
limb([(-1.15, .08, .14), (-1.29, -.3, .27), (-1.67, -.48, .36)], [.156, .109, .042])
limb([(-1.31, -.3, .27), (-1.28, -.68, .1)], [.078, .03])
limb([(-.49, .07, .1), (-.19, .5, .25), (-.12, .84, .19)], [.116, .072, .033])
limb([(.55, -.03, .11), (.88, -.33, .09), (1.06, -.51, .01)], [.082, .065, .041])
limb([(1.11, .09, .15), (1.56, .33, .08), (1.73, .5, .042)], [.075, .048, .026])
t.add('full/bole', wood)
t.save()
