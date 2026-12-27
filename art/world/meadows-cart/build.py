"""An orchard handcart filled with windfalls."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_kit"))
from shape import *

t = Thing('meadows-cart', {
    'Oak': (127, 83, 54), 'Split': (172, 119, 72), 'End': (198, 155, 94),
    'Heart': (101, 62, 44), 'Hoop': (64, 62, 61), 'Russet': (162, 54, 36),
    'Sun': (209, 79, 38), 'Gold': (216, 147, 57), 'Pear': (153, 158, 62)})
r = random.Random(33)
wood, wheels, fruit = [], [], []
wood.append(Solid.box((1.04,1.54,.09), 'Heart', (0,.34,.48)))
wood.append(tube([(-.86,.43,.45),(.86,.43,.45)], [.075,.075], 'Heart'))
for s in (-1, 1):
    wood.append(beam((s*.46,1.13,.46), (s*.36,-1.59,.55), .086,.093,'Oak', end='End'))
    wood.append(tube([(s*.42,-.32,.53),(s*.45,-.39,-.06)], [.065,.054], 'Heart', 5))
    for i in range(3):
        z = .56+i*.147
        wood.append(Solid.box((.055,1.59,.13), ('Oak','Split','Oak')[i], (s*.507,.34,z)))
        wood.append(Solid.box((.958,.056,.13), ('Split','Oak','Split')[i], (0,.34+s*.751,z)))
    for a in (-1,1):
        wood.append(Solid.box((.068,.093,.64), 'Heart', (s*.558,.34+a*.68,.44)))
    hub = vec(s*.695,.43,.45)
    for i in range(6):
        d = vec(0,math.sin(i*math.pi/6),math.cos(i*math.pi/6))
        wheels.append(beam(hub+.455*d,hub-.455*d,.04,.045,'Split',up=vec(1,0,0)))
    for i in range(16):
        wheels.append(Solid.loft([[hub+vec(x,math.sin(a)*rad,math.cos(a)*rad)
                                   for x,rad in ((-.04,.36),(.04,.36),(.04,.486),(-.04,.486))]
                                  for a in (i*math.tau/16,(i+1)*math.tau/16)],
                                 lambda row,k: 'Hoop' if k==2 else 'Oak'))
    wheels.append(tube([hub-vec(.09,0,0),hub+vec(.09,0,0)], [.124,.124], 'Hoop', 9, cap='End'))

wood.append(Solid.box((.95,1.435,.367), 'Russet', (0,.34,.57)))
for i in range(8):
    for j in range(12):
        h = .938 + .12*math.sin(i*.44)*math.sin(j*.29) + r.uniform(-.017,.018)
        x, y = .115*(i-3.5)+r.uniform(-.02,.02), .119*j-.31+r.uniform(-.02,.02)
        fruit.append(tube([(x,y,h+dz) for dz in (-.12,.019,.064)],
                          [0,.078,.035], r.choice(('Russet','Sun','Russet','Gold','Pear')), 5))
t.add('full/bed', wood)
t.add('full/wheel', wheels)
t.add('full/apples', fruit)
t.save()
