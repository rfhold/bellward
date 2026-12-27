"""Q09 magpie charm: a worn coin, a small key, a bead and a button on a cord, with one black feather."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_groups/jewelry"))
from rare_kit import *
import neck as N

TILT, K_ = 24, 1.35; I = necklace('Q09', 'Q09 Magpie charm', 'Q01', TILT)
I.cord((104, 78, 62), (80, 60, 48), 5)
ink = [I.mat('Feather '+n, c, .88) for n, c in (('edge', (74, 73, 84)), ('light', (88, 90, 106)), ('dark', (54, 52, 60)), ('quill', (150, 134, 112)), ('back', (48, 46, 53)))]
brass, brassl, brassd = I.mat('Old brass', (170, 130, 78), .7), I.mat('Old brass worn', (196, 156, 100), .66), I.mat('Old brass dirt', (118, 86, 52), .8)
iron, irond = I.mat('Tin', (150, 146, 140), .7), I.mat('Tin shade', (112, 108, 104), .75)
glass, glassl = I.mat('Blue bead', (84, 112, 126), .65), I.mat('Blue bead light', (118, 144, 152), .62)
bone, boned = I.mat('Button bone', (196, 178, 144), .85), I.mat('Button bone shade', (156, 134, 102), .88)
thr, thrd = I.mat('Thread', (138, 104, 78), .92), I.mat('Thread shade', (98, 72, 55), .94)

def hang(name, x, drop, r=11.2, w=2.6):
    """Thread loop round the cord down to a small eye; returns the hanging point."""
    drop *= K_; c, _ = I.at(x); P = I.part(name, None, c, TILT); path = [(r*math.cos(rad(a)), r*math.sin(rad(a))) for a in (0, 45, 90, 135, 180)]+[(-r*.55, -drop*.55), (0, -drop), (r*.55, -drop*.55)]; rings = []; n = len(path)
    for i, (y, z) in enumerate(path):
        (a, b), (d, e) = path[i-1], path[(i+1) % n]; l = math.hypot(d-a, e-b); ny, nz = (e-b)/l, -(d-a)/l
        rings.append([(sx*w, y+ny*s*1.5, z+nz*s*1.5) for sx, s in ((-1, -1), (-1, 1), (1, 1), (1, -1))])
    P.loft(rings, [thrd, thr, thrd, thrd], torus=True); return c

# feather: broad black vane with two tears, quill bound at the top
c = hang('Thread feather', 4, 20); F = I.part('Feather', None, c, TILT); BIG = Matrix.Scale(K_, 4); M = BIG @ Matrix.Translation((0, -1.5, -18)) @ Matrix.Rotation(rad(-7), 4, 'Y')
N.blade(F, [(0, 1.7, 1.7, 0), (13, 1.8, 1.8, .5), (17, 6, 5, .8), (30, 11.5, 9, 1.6), (54, 10.5, 11.2, 3), (56.5, 14.5, 11.2, 3.2), (74, 13.5, 10.5, 4), (83, 12.4, 10, 4.3), (98, 7.5, 7, 4.6), (108, 1.2, 1.2, 4.6)], [ink[0], ink[1], ink[2], ink[3], ink[4]], 2.0, 1.4, M, rw=3, vw=1.4)
B = I.part('Quill binding', None, c, TILT); B.M = M
B.loft([ellipse(a, a*1.15, z, 7) for a, z in ((2.4, 0), (3.6, -2), (3.6, -5), (2.9, -6.2), (3.6, -7.4), (3.5, -11), (2.3, -12.6))], lambda i, j: [thrd, thr, thrd, thrd, thr, thrd][i], (thrd, thrd))
# coin with a square hole, bent a little
c = hang('Thread coin', -30, 21); C = I.part('Coin', None, c, TILT); C.M = BIG; Z = -35; n = 9; rings = []
for k in range(n):
    a = k*math.tau/n+.13; s, q = math.sin(a), math.cos(a); h = 4.6/max(abs(math.cos(a+.5)), abs(math.sin(a+.5))); b = lambda r: -1.5-.012*(r*s)**2
    rings.append([(r*s, b(r)+y, Z+r*q) for r, y in ((h, -1.6), (13.6, -1.6), (14.2, -2.7), (16.8, -2.7), (17.6, 0), (16.8, 2.3), (h, 2.3))])
C.loft(rings, lambda i, j: [brass, brassd, brassl, brassl, brassd, brassd, brassd][j], torus=True)
# key: bow, shank and two teeth
c = hang('Thread key', 35, 19); K = I.part('Key bow', None, c, TILT); K.M = BIG; Z = -27; n = 8
K.loft([[((9.2+r)*math.sin(a), y-1, Z+(9.2+r)*math.cos(a)*1.05) for r, y in ((-2.4, 0), (0, -2.4), (2.4, 0), (0, 2.4))] for a in (k*math.tau/n for k in range(n))], [iron, iron, irond, irond], torus=True)
S = I.part('Key shank', None, c, TILT); S.M = BIG; S.loft([ellipse(r, r, z, 6, 0, 0, -1) for r, z in ((2.2, Z-8), (3.6, Z-10), (3.6, Z-13), (2.4, Z-14.5), (2.3, Z-44), (1.6, Z-46))], lambda i, j: iron if j in (3, 4, 5) else irond, (irond, irond))
for k, (z, l) in enumerate(((Z-34, 11), (Z-41.5, 8.5))):
    W = I.part(f'Key tooth {k+1}', None, c, TILT); W.M = BIG; W.loft([[(x, y-1, z+h) for y, h in ((-1.5, -2.2), (1.5, -2.2), (1.5, 2.2), (-1.5, 2.2))] for x in (-.5, -l)], [irond, irond, iron, iron], (irond, iron))
I.collar('Blue bead', -50, 15, 15, (glass, glassl, thrd), n=7); I.collar('Bone button', 56, 7, 16.5, (bone, boned, boned), n=7)
I.save()
