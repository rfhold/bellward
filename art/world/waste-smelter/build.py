"""A broken blast furnace, tapping arch and channel for casting pigs."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'waste-parts'))
from cinder import *

R = random.Random(65)
t = Thing('waste-smelter', colors)
stack, hearth, tie = [], [], []


def course(z, lo, hi, height, count, offset, broken=False):
    for i in range(count):
        if broken and i in (8, 9, 10):
            continue
        a = (i+offset)*math.tau/count
        r = R.uniform(.98, 1.02)
        top = z+height*(R.uniform(.45, 1) if broken else 1)
        section = [(lo*r, z), (hi*r, top-.045), (hi*r-.054, top), (.61, top), (.61, z)]
        stack.append(Solid.loft([[ring(b, d, h) for d, h in section]
                                 for b in (a, a+math.tau/count)],
                                R.choice(('Brick', 'Brick', 'Mortar', 'Fireclay')), 'Mortar'))


for i in range(11):
    r = 2.15-i*.12
    course(-.12+i*.55, r, r-.12, .55, 12, .5*(i%2))
course(5.93, .95, 1.03, .48, 12, .5, True)
stack.append(band(0, 0, 4.96, .71, .08, 'Pit'))
for i in (1, 4, 7, 10):
    r = 2.27-i*.12
    z = i*.55-.19
    tie.append(tube([(0, 0, z), (0, 0, z+.17)], [r, r-.035], 'Iron', 12, cap='Pit'))
    tie.append(Solid.box((.37, .15, .26), 'Steel', (0, -r+.045, z-.04)))

hearth.append(Solid.box((1.52, .92, 1.02), 'Pit', (0, -1.97, -.1)))
hearth.append(tube([(0, -2.43, .92), (0, -1.43, .92)], [.76, .76], 'Pit', 14))
for side in (-1, 1):
    for i in range(3):
        hearth.append(Solid.box((.54, 1.16, .36), R.choice(('Fireclay', 'Brick')),
                                (side*.96, -1.96, -.14+i*.36)))
    for i in range(3):
        hearth.append(Solid.box((.23, .72, .41-i*.043), 'Mortar' if i else 'Oxide',
                                (side*.43, -2.65-.72*i, -.1)))
for k in range(9):
    block = []
    for a in (math.pi*k/9, math.pi*(k+1)/9):
        block.append([vec(math.cos(a)*r, y, .94+math.sin(a)*r)
                      for r, y in ((.69, -2.59), (1.23, -2.59), (1.23, -1.26), (.69, -1.26))])
    hearth.append(Solid.loft(block, 'Fireclay' if k%2 == 0 else 'Brick'))
hearth.extend([Solid.box((.65, 2.23, .24), 'Soot', (0, -3.44, -.12)),
               Solid.box((1.13, .24, .37), 'Crust', (0, -2.5, -.1))])
for i in range(4):
    hearth.append(spoil(R, R.uniform(-.27, .27), -2.59-i*.33, .28, .09))
for side, heights in [(-1, [5, 4, 4, 2, 1]), (1, [4, 2, 1])]:
    for j, count in enumerate(heights):
        for i in range(count):
            x = side*(1.76+j*.74-i*.06)
            brick = Solid.box((.74, .93, .47), R.choice(('Mortar', 'Brick', 'Scoria')))
            n = vec(side, -1, 1)
            hearth.append(brick.clip(n, brick.reach(n)-R.uniform(.08, .48), 'Fireclay')
                          .moved(x, .82, -.15+.47*i))
        hearth.append(spoil(R, side*(1.92+j*.74), .16, R.uniform(.48, .94)))
t.add('full/shaft', stack)
t.add('full/hoops', tie)
t.add('full/casting', hearth)
t.save()
