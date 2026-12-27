"""A wreath of wild roses and white campion around a patch of untouched turf."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_kit"))
from shape import *

r = random.Random(103)
t = Thing('meadows-ring', {
    'leaf shade': (50, 77, 52), 'leaf green': (80, 111, 61), 'leaf tip': (132, 150, 73),
    'leaf rose': (205, 66, 102), 'leaf blush': (246, 139, 146), 'leaf cream': (255, 239, 202),
    'leaf wine': (150, 46, 83), 'leaf pollen': (250, 177, 53)})
leaves, flowers = [], []
for i in range(32):
    a = i * math.tau / 32
    root = ring(a, r.uniform(3.43, 3.74))
    height = r.uniform(.33, .65)
    leaves.append(lump(r, (1.17, .98, height + .16), 8)
                  .painted(shade(r, ('leaf shade', 'leaf green', 'leaf tip')))
                  .turned(Matrix.Rotation(a, 3, 'Z')).moved(root + UP * (height - .16) / 2))
    for j in range(5):
        d = ring(r.random()*math.tau)
        leaves.append(blade(root + d*.28 - UP*.06, d + UP*r.uniform(.45, 1.3),
                            UP, r.uniform(.53, .84), .19, r.choice(('leaf tip', 'leaf green'))))
    for j in range(5):
        p = ring(a + (j-2)*.044, root.length + r.uniform(-.34, .34), height + r.uniform(.04, .19))
        color = ('leaf rose', 'leaf blush', 'leaf cream', 'leaf rose', 'leaf wine')[i//2 % 5]
        if r.random() < .28:
            color = 'leaf cream'
        size = r.uniform(.124, .19)
        edges = [ring(a+k*math.tau/8, size*(1 if k%2 else .64),
                      size*(r.uniform(.38, .68) if k%2 else .21)) for k in range(8)]
        flowers.append(Solid.loft([[p-UP*.29], [p+q for q in edges], [p+UP*.014]], color))
        flowers.append(tube([p-UP*.012, p+UP*.069], [.057, 0], 'leaf pollen', 4))

t.add('full/thicket', leaves)
t.add('full/bloom', flowers)
t.save()
