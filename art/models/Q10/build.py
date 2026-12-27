"""Q10 troll heart necklace: a split lump of grey stone, warm red inside, tied to a thick cord."""
import sys, pathlib, random
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_groups/jewelry"))
from rare_kit import *

I = necklace('Q10', 'Q10 Troll heart necklace', 'Q06', 26, 9.6, 1.8)
cord, cordd = (112, 82, 62), (84, 60, 46); I.cord(cord, cordd); c = I.at(0)[0]
tie, tied = I.mat('Tie', (128, 96, 72), .92), I.mat('Tie shade', (92, 67, 51), .94)
st = [I.mat('Stone '+n, q, .93) for n, q in (('light', (146, 142, 134)), ('face', (122, 119, 114)), ('shade', (98, 95, 93)), ('dark', (76, 74, 74)))]
red = [I.mat('Core '+n, q, .85) for n, q in (('light', (178, 78, 56)), ('mid', (148, 54, 44)), ('deep', (112, 38, 35)))]
g = random.Random(12)
def grey(n, q): k = n.z*.6-n.y*.35-n.x*.35+g.uniform(-.25, .25); return st[0] if k > .5 else st[1] if k > 0 else st[2] if k > -.5 else st[3]
def warm(n, q): k = n.z*.5-n.y*.5+g.uniform(-.3, .3); return red[0] if k > .55 else red[1] if k > .05 else red[2]
Z = -62
def lump(O, front, back, seed):
    """O is an outline in the front plane; the block bulges between a front and a back plane."""
    r = random.Random(seed); cx, cz = (sum(p[k] for p in O)/len(O) for k in (0, 1)); P = []
    for x, z in O: P += [(x, 1.5+r.uniform(-2, 2), z+Z)] + [(cx+(x-cx)*k+r.uniform(-1.5, 1.5), y, cz+(z-cz)*k+Z+r.uniform(-1.5, 1.5)) for k, y in ((.80, front*.72), (.46, front), (.82, back))]
    return P
A = I.part('Stone left', None, c, 26); hull(A, lump([(-10, 38), (-29, 33), (-38, 14), (-33, -10), (-19, -31), (-3, -42), (2, -24), (-9, -2), (-3, 18)], -21, 10, 1), grey)
B = I.part('Stone right', None, c, 26); hull(B, lump([(8, 35), (25, 31), (37, 15), (35, -6), (24, -25), (10, -37), (13, -18), (5, 0), (10, 16)], -19, 10, 2), grey)
R = I.part('Core', None, c, 26); hull(R, lump([(-9, 31), (7, 31), (17, 10), (15, -12), (7, -33), (-6, -33), (-15, -6), (-13, 12)], -16.5, 8, 3), warm)
# the tie goes over the cord and twice round the stone
def loop(name, path, w, t):
    P = I.part(name, None, c, 26); n = len(path); rings = []
    for i, p in enumerate(path):
        a, b = Vector(path[i-1]), Vector(path[(i+1) % n]); d = (b-a).normalized(); o = Vector((1, 0, 0)); q = d.cross(o).normalized(); p = Vector(p)
        rings.append([p+o*x*w+q*y*t for x, y in ((-1, -.4), (-1, .4), (-.45, 1), (.45, 1), (1, .4), (1, -.4), (0, -.8))])
    P.loft(rings, [tied, tie, tie, tie, tied, tied, tied], torus=True)
loop('Tie over cord', [(0, 13.5*math.cos(k*math.tau/8), 13.5*math.sin(k*math.tau/8)) if k < 5 else (0, 13.5*math.cos(k*math.tau/8)*1.0, 13.5*math.sin(k*math.tau/8)-13) for k in range(8)], 8, 3)
def girth(name, z0, tilt, rx, y0, y1, w):
    P = I.part(name, None, c, 26); rings = []
    for k in range(12):
        a = k*math.tau/12; x, y = rx*math.copysign(abs(math.cos(a))**.8, math.cos(a)), (y1 if math.sin(a) > 0 else -y0)*abs(math.sin(a))**.62*(1 if math.sin(a) >= 0 else 1)
        o = Vector((math.cos(a), math.sin(a), 0)); z = z0+Z+x*tilt; m = Vector((x, y, z)); rings.append([m-o*3+Vector((0, 0, -w)), m+o*1.6+Vector((0, 0, -w*.8)), m+o*2.6, m+o*1.6+Vector((0, 0, w*.8)), m-o*3+Vector((0, 0, w))])
    P.loft(rings, [tied, tie, tie, tied, tied], torus=True)
girth('Tie round stone', 20, .10, 36.5, 19.5, 11, 4.2)
I.save()
