"""A leaning palm with long split fronds and two clusters of ripe nuts."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_kit"))
from shape import *

R = random.Random(43)
t = Thing('coconut-palm', {
    'Husk': (131, 105, 85), 'Ring': (171, 139, 103), 'Bark': (112, 85, 67),
    'leaf rib': (161, 152, 84), 'leaf shade': (52, 91, 67), 'leaf jade': (66, 121, 79),
    'leaf sun': (113, 151, 77), 'leaf nut': (122, 75, 47), 'leaf gold': (175, 114, 57)})
rows = []
for i in range(17):
    u = i / 16
    p = vec(.82*u*u, .12*u, -.14 + 4.66*u)
    r = .17 + .18*(1-u)**9 + .055*u**6
    for dz, dr in ((0, .013), (.04, 0)):
        rows.append([p + ring(k*math.tau/8 + .09*i, r+dr, dz+.023*math.sin(k+i)) for k in range(8)])
stem = Solid.loft(rows, lambda i, k: 'Ring' if i % 2 == 0 else R.choice(('Husk', 'Husk', 'Bark')))
fronds, fruit = [], []
for i in range(12):
    a = i*2.4
    length = R.uniform(2.26, 2.55) if i < 8 else R.uniform(1.58, 2.12)
    path = [p + ring(a-.17*u, length*u, (1.03+.23*i)*u-2.45*u*u) for u in (0, .22, .5, .76, 1)]
    fronds.append(tube(path, [.09, .076, .052, .034, 0], 'leaf rib', 3))
    for j in range(8):
        k, q = divmod(.55+.43*j, 1)
        v, w = path[int(k):int(k)+2]
        for s in (-1, 1):
            base = v.lerp(w, q+.055*s)
            d = (w-v).normalized()*.62 + ring(a+s*math.pi/2, .7, -.36)
            shade = R.choice(('leaf shade', 'leaf jade') if i < 7 else ('leaf jade', 'leaf sun'))
            fronds.append(blade(base, d, UP, .92-.044*j, .29-.012*j, shade, .45, .17))
for a in (-1.36, 1.78):
    for i in range(4):
        mid = p + ring(a, .36, -.21) + ring(2.1*i, .17 if i < 3 else 0, -.24 if i == 3 else 0)
        fruit.append(tube([p, mid], [.041, .024], 'leaf rib', 4))
        fruit.append(lump(R, (.32, .32, .38), 11, 'leaf nut' if i % 2 else 'leaf gold').moved(mid))
for state in ('full', 'picked'):
    t.add(state + '/stem', [stem])
    t.add(state + '/fronds', fronds, .001)
t.add('full/coconuts', fruit)
t.add('full/fallen nuts', [
    lump(R, (.32, .34, .38), 11, 'Husk' if i%2 else 'Ring').moved(ring(a, r, .148))
    for i, (a, r) in enumerate(((-1.83, .62), (-1.22, .73), (.84, .71), (2.3, .58)))])
t.save()
