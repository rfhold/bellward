"""J06 wizard hat: hollow cloth cone whose tip curls right and back, waved brim, belt and buckle.
Asymmetric, so x is signed here (wearer's left is +x, the right side of the front view)."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / '_groups/helmets'))
from forge import *
S = Scene('J06', .00056, 520, 560)
PU = S.mat('Hat cloth', (130, 89, 114), .85); LT = S.mat('Hat fold', (154, 111, 136), .82); DK = S.mat('Hat shade', (92, 59, 82), .88)
UN = S.mat('Hat underside', (66, 40, 58), .9); BE = S.mat('Hat belt', (124, 58, 50), .78); BL = S.mat('Hat belt edge', (156, 86, 72), .74)
GO = S.mat('Hat brass', (226, 176, 76), .5); GS = S.mat('Hat brass shade', (176, 124, 48), .58)
N = 16; TAU = math.tau; d = math.sqrt(.5)
def flat(cx, rx, cy, ry, z):
    """Level ring starting at the front and running toward +x."""
    z = z if isinstance(z, (list, tuple)) else [z] * N
    return [(cx - 512 + rx * math.sin(TAU * i / N), cy - ry * math.cos(TAU * i / N), z[i]) for i in range(N)]
def bend(cx, cy, cz, r, tilt, k=1, fold=1):
    """Ring square to the curling spine. Index 6 faces the inside of the curl."""
    t = math.radians(tilt); out = []
    for i in range(N):
        a = TAU * (i - 6) / N; c, s = math.cos(a) * r, math.sin(a) * r * k
        if i == 6: c *= fold
        out.append((cx - 512 + d * c * math.cos(t) - d * s, cy + d * c * math.cos(t) + d * s, cz + c * math.sin(t)))
    return out
wave = [812, 836, 842, 816, 788, 814, 846, 848, 830, 848, 852, 830, 806, 832, 836, 804]
def brim(rx, ry, f, base, dz=0): return flat(512, rx, 510, ry, [base + (w - base) * f + dz for w in wave])
cone = [flat(524,244,523,225,574), flat(524,214,523,198,480), flat(525,181,524,167,392), bend(539,545,332,146,16,1,.9), bend(576,578,274,123,42,1,.8),
        bend(640,632,224,87,66,1,.86), bend(712,700,200,65,88), bend(785,760,209,51,112), bend(842,797,238,31,134), bend(872,814,262,13,146)]
low = [flat(525,258,523,239,582), flat(525,277,525,257,660), flat(525,266,522,246,672), flat(522,330,518,312,[716 + (w - 826) * .35 for w in wave]),
       brim(462, 437, 1, 826), brim(456, 431, 1, 826, 17), brim(400, 378, .8, 826, 6), flat(524,250,522,232,700)]
lin = [flat(524,216,523,198,570), flat(525,158,524,146,410), bend(545,550,330,98,20)]
rings = [cone[-1], *reversed(cone[:-1])] + low + lin
h = S.part('Wizard hat', False)
mats = [PU]*9 + [BL, BE, DK, PU, PU, LT, UN, UN, UN] + [UN]*2
h.loop(rings, mats, ribs=range(0, N, 2), rows=(6, 7, 9, 11, 12, 14, 15, 16, 17), lit=(10,))
tipc = (884 - 512, 820, 270); r = rings[0]
for i in range(N): h.face([r[i], r[(i+1) % N], tipc], PU, {0, 1, 2})
c = tuple(sum(p[k] for p in rings[-1]) / N for k in range(3)); r = rings[-1]
for i in range(N): h.face([r[i], r[(i+1) % N], c], UN, {0, 1, 2})
h.done(LT, 2.4, dull=(UN, DK, BE))
b = S.part('Hat buckle', False); b.frame(16, 618, 83, 76, 44, 40, 22, 250, 44, .2, GO, GS); b.done()
S.finish()
