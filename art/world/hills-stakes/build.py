"""Short screens at the camp perimeter."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'hills-parts'))
from woods import *

t = Thing('hills-stakes', colors)
wood = [log((-1.64, -.18, .72), (1.62, -.18, .89), .123)]
for i in range(8):
    x = (i-3.5)*.39
    h = R.uniform(1.25, 2.38)
    wood.append(tube([(x, 0, -.15), (x, 0, h-.41), (x+.07, -.035, h)],
                     [.2, .154, .024], lambda j, k: 'Sap' if j else ('Bark' if k%3 else 'Knot'), 7))
    if i in (0, 4, 7):
        wood += lash(x, -.058, .76+.022*i, .253)
t.add('full/palisade', wood)
t.save()
