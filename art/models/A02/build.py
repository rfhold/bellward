"""A02 iron sword. Pixel coordinates from views/0.png and views/1.png."""
import math, pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / '_groups/blades'))
from blades import *

C = 510
TABLE = [(664, 34.5, 10.5), (540, 33.5, 10.5), (400, 29.5, 10), (270, 23.5, 9.5), (190, 19, 8.5), (130, 14, 7), (90, 8.5, 4.2)]
rows = [section(z, C - w, C, C + w, h, ql=3, qr=3, rib=7) for z, w, h in TABLE]
# the crest splits into a small chevron above the boss
base = lambda z, k: [(C - 35.5, z, 0), (C - 31, z, 3), (C - 15 * k, z, 8.5), (C, z, 7.5), (C + 15 * k, z, 8.5), (C + 35.5, z, 0)]
rows = [[(C + (x - C) * .7, 732, h * .8) for x, z, h in base(0, 1)], base(713, 1.15)] + rows
sword = blade('Blade', rows, ['Iron edge', 'Iron', 'Iron edge', 'Iron shade', 'Iron'], 'Iron', (C, 55))

# quillons: distance from centre, centreline row, half height, half depth
ARM = [(154, 698, 1, 1), (146, 693.5, 3.3, 3), (130, 689, 5.2, 4.5), (110, 690, 7, 6), (90, 696, 9, 7.5), (70, 706, 11, 9), (48, 719, 12.5, 11), (28, 733, 20, 16), (0, 734, 22, 18)]
def arm(u, z, h, d, s=1):
    return [(C + s * u, y * d, z + k * h) for y, k in ((-.45, -1), (.45, -1), (1, -.15), (.6, .8), (-.6, .8), (-1, -.15))]
guard = Part('Guard').loft([arm(*a, s=-1) for a in ARM] + [arm(*a) for a in ARM[-2::-1]], 'Iron')
hexa = lambda a: math.cos(math.pi / 6) / math.cos((a - math.pi / 6) % (math.pi / 3) - math.pi / 6)
def hx(r, y): return lens(C, 727, r, r * 1.02, y, 12, hexa, math.pi / 6)
def rd(r, y): return lens(C, 728, r, r, y, 12, None, math.pi / 6)
front = [(rd, 7, 26), (rd, 13, 22), (rd, 15.5, 17), (rd, 19, 17), (hx, 24, 21), (hx, 30, 15)]
boss = Part('Guard boss').loft([f(r, -y) for f, r, y in front] + [f(r, y) for f, r, y in front[::-1]],
                               ['Iron', 'Iron', 'Iron shade', 'Iron edge', 'Iron', 'Iron', 'Iron', 'Iron edge', 'Iron shade', 'Iron', 'Iron'], ('Iron edge', 'Iron edge'))
hold = grip([(750, C)], [747.5, 771, 788, 806, 824, 842, 860, 877, 897], [(750, 26, 17), (800, 24.5, 17.5), (897, 24, 15.5)],
            'Leather red', [0, 3.5, -2.5, 3, -2, 2, .5, .5, 0], n=8, power=2.2)
oct_ = lambda z, w, d, dz: [(C + w * x, d * y, z + dz * k) for x, y, k in ((1, 0, 1), (.52, .74, 0), (0, 1, -.4), (-.52, .74, 0), (-1, 0, 1), (-.52, -.74, 0), (0, -1, -.4), (.52, -.74, 0))]
pommel = Part('Pommel').loft([oct_(894, 25, 18, 0), oct_(923, 39, 23, 3), oct_(970, 1.5, 1.5, 0)], 'Iron').cut(1.4, 'Iron edge', 15, 80)
finish('A02', [sword, guard, boss, hold, pommel], 1.02, 917, (C, 825))
