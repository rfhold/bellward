"""I31 fishing rod: a peeled hazel stick with its bends, bound grip, line, float and hook. Grip centre at 0."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]/'_groups/tools'))
from isle_tools import *
it = Tool('I31'); g = random.Random(31)
rod = [(5, 3, -982, 27), (3, 1, -964, 31), (1, 0, -900, 29), (-4, 2, -760, 27.5), (0, 3, -520, 26.5), (4, 0, -300, 26), (0, 0, -120, 25.5), (0, 0, 120, 25), (7, 3, 190, 24.5),
       (13, 0, 330, 23), (4, -3, 450, 20.5), (-6, 0, 560, 17.5), (-26, 3, 660, 14), (-62, 0, 742, 10.5), (-108, -2, 793, 8), (-150, -2, 806, 6.5)]
def bark(i, k): return ('Hazel shade' if k in (3, 4) else 'Hazel light' if (i*5+k*2) % 7 == 0 else 'Hazel')
tube(it, 'rod', rod, bark, 7, .7, [1, .95, 1.04, .97, 1.03, .96, 1.02], ('Hazel cut', 'Hazel cut'))
# stubs where side shoots were cut off
for x, y, z, a, r in ((13, -4, 330, -60, 9), (2, 2, -520, 200, 11), (-4, 0, 545, 20, 7), (1, 0, -872, -20, 11)):
    c, s = math.cos(math.radians(a)), math.sin(math.radians(a)); R = 26 if z < 0 else 22 if z < 400 else 17
    tube(it, f'knot {z}', [(x+c*R*.45, y+s*R*.45, z-6, r*1.35), (x+c*R*1.02, y+s*R*1.02, z+4, r), (x+c*R*1.32, y+s*R*1.32, z+9, r*.72)], 'Hazel shade', 5, 0, None, ('Hazel shade', 'Hazel cut'))
it.lathe('grip', wrap(-150, 150, 29, [-122, -92, -61, -31, 0, 32, 60, 91, 121], ('Leather', 'Leather seam', 'Leather edge'), gap=6, cut=3, seed=31), cap='Leather seam')
def ring(name, a, b, t, r):   # cord bound round the rod between two heights
    n = 3; C = []
    for i in range(2*n+1):
        u = i/(2*n); C.append((a[0]+(b[0]-a[0])*u, a[1]+(b[1]-a[1])*u, a[2]+(b[2]-a[2])*u, r - (2.6 if i % 2 else 0) - (1.5 if i in (0, 2*n) else 0)))
    tube(it, name, C, lambda i, k: 'Cord shade' if i % 2 else 'Cord', 7)
ring('binding low', (12.5, 0, 296), (13, 0, 344 - 30), 0, 28)
ring('binding tip', (-116, -2, 797), (-146, -2, 805.5), 0, 13)
line = spline([(-138, -4, 795), (-146, -6, 700), (-149, -4, 560), (-147, -2, 440), (-148, 0, 372)], 62)
tube(it, 'line', [(*p, 3.4) for p in line], 'Line', 4)
tube(it, 'float', [(-148, 0, 392, 0), (-148, 0, 378, 9), (-148, 0, 352, 16), (-148, 0, 332, 15), (-148, 0, 304, 7), (-148, 0, 296, 0)], lambda i, k: 'Hazel cut' if i < 2 else 'Leather', 6)
tube(it, 'line end', [(-148, 0, 302, 3.4), (-151, 0, 262, 3.4), (-149, 0, 222, 3.4)], 'Line', 4)
hook = [(-149, 0, 228, 4.6), (-149, 0, 196, 5), (-145, 0, 178, 5), (-133, 0, 167, 5), (-120, 0, 170, 4.8), (-113, 0, 182, 4.4), (-113, 0, 200, 0)]
tube(it, 'hook', hook, lambda i, k: 'Steel' if k % 2 else 'Steel dark', 5)
it.save()
