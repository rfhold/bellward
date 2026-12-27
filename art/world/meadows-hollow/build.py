"""A split in mossy limestone under a flowering thorn."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_kit"))
from shape import *

r = random.Random(717)
t = Thing('meadows-hollow', {
    'Chalk': (189, 179, 154), 'Stone': (137, 132, 125), 'Shale': (97, 92, 98),
    'Lichen': (150, 154, 91), 'Moss': (105, 123, 66), 'Bark': (79, 55, 47),
    'Shade': (69, 63, 70), 'Deep': (39, 37, 48), 'Dark': (19, 19, 29),
    'leaf green': (78, 106, 55), 'leaf light': (129, 150, 78),
    'leaf blush': (222, 132, 145), 'leaf white': (250, 206, 186)})
stone, roots, sprays = [], [], []


def crag(x, y, z, w, d, h, moss=True):
    b = Solid.box((w, d, h), 'Stone')
    for side in (-1, 1):
        for back in (-1, 1):
            n = vec(side, back, r.uniform(-.21, .21))
            b = b.clip(n, b.reach(n)-r.uniform(.19, .48)*min(w, d), 'Stone')
        n = vec(side, -.28, 1.5)
        b = b.clip(n, b.reach(n)-r.uniform(.33, .75)*min(w, h), 'Stone')
    b = b.painted(lambda p, m: shade(r, ('Shale', 'Stone', 'Chalk'))(p, 'rock'))
    if moss:
        b = b.score(vec(.08, -.13, 1), h*.79, lambda m: r.choice(('Lichen', 'Moss')))
    stone.append(b.moved(x, y, z))


for s in (-1, 1):
    crag(s*3.07, .61, -.16, 2.55, 4.24, 3.87, False)
    crag(s*3.26, -.93, -.16, 2.03, 2.2, 1.45)
    crag(s*4.96, 1.13, -.16, 2.74, 4.46, 2.94+s*.44)
    crag(s*6.24, .53, -.15, 2.21, 2.78, 1.5-s*.39)
    crag(s*5.14, -1.22, -.16, 2.43, 1.56, 1.05+s*.28)
    crag(s*3.48, .86, 2.64, 2.55, 3.47, 1.76+s*.35)
    for i, m in enumerate(('Shade', 'Deep', 'Dark')):
        stone.append(Solid.box((.62, 1.14, 3.56), m, (s*2.03, -.32+i*1.14, -.15)))
crag(0, 3.68, -.16, 8.08, 2.37, 3.76)
crag(.12, 1.03, 3.16, 6.69, 3.45, 1.52)
crag(-.78, 1.35, 4.27, 4.33, 2.65, .96)
for x, y, z, w, d, h in [(-1.2,-.5,3.72,2.23,1.58,1.14),
                         (.55,-.42,3.88,1.94,1.34,.91),(2.1,-.66,3.69,2.19,1.37,1.21),
                         (3.2,-1.43,1.72,2.51,1.76,2.15),(-3.49,-1.62,1.6,2.72,1.51,2.62)]:
    stone.append(lump(r,(w,d,h),13).painted(shade(r,('Shale','Stone','Moss'))).moved(x,y,z))
stone.append(Solid.box((3.54, .35, 3.57), 'Dark', (0, 2.46, -.16)))
for i, m in enumerate(('Shade', 'Deep', 'Dark')):
    stone.append(Solid.box((3.48, 1.15, .21), m, (0, -.51+i*1.15, -.16)))

roots.append(tube([(-3.66,-1.94,1.08), (-3.42,-2.16,2.46), (-3.69,-1.73,3.67),
                   (-3.04,-.71,4.58), (-2.1,-.77,5.3), (-1.1,-.83,5.67)],
                  [.34,.29,.29,.22,.14,.05], 'Bark', 7))
for i, x in enumerate((-4.65,-3.81,-3.39,-2.37)):
    roots.append(tube([(-3.5,-2.17,2.25), (-3.95+i*.32,-2.38,1.23),
                       (x,-2.13,.48), (x+r.uniform(-.42,.42),-1.78,-.1)],
                      [.181,.146,.096,.027], 'Bark', 5))
for i, tip in enumerate([(-5.82,-.21,4.71), (-4.51,-1,5.58), (-3.3,.05,6.42),
                         (-2.68,-1.44,5.86), (-1.28,-.46,6.33), (.28,-1.28,5.73)]):
    p = Vector(tip)
    start = vec(-3.66,-1.74,3.54) if i < 3 else vec(-2.81,-.74,4.7)
    roots.append(tube([start, start.lerp(p,.61)-UP*.29, p], [.18,.112,.036], 'Bark', 5))
    for j in range(4):
        q = p + ring(j*2.4,.52,r.uniform(-.23,.28))
        sprays.append(lump(r,(1.71,1.38,1.03),11)
                      .painted(shade(r, ('leaf green','leaf light','leaf blush'))).moved(q))
        for k in range(2):
            sprays.append(lump(r,(.46,.39,.35),7,r.choice(('leaf blush','leaf white')))
                          .moved(q+ring(k*2.73,.56,.36)))

t.add('full/hollow', stone)
t.add('full/thorn', roots)
t.add('full/blossom', sprays)
t.save()
