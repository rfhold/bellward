"""C04 marrow bow: long bones set end to end and lashed with sinew, a claw at each tip. Units are mm."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_groups/bows"))
from lib import *

I = Item('C04', .001, (0, 0, 0))
bone, light, shade, knob = I.mat('Bone', (186, 170, 136)), I.mat('Bone light', (208, 194, 162)), I.mat('Bone shade', (156, 137, 104)), I.mat('Bone knuckle', (168, 150, 116))
sinew, groove, claw, clawl = I.mat('Sinew', (150, 116, 82)), I.mat('Sinew shadow', (98, 72, 52)), I.mat('Claw', (96, 80, 64)), I.mat('Claw light', (124, 104, 82))
wrap, dark, string = I.mat('Wrap leather', (84, 56, 42)), I.mat('Wrap leather shadow', (56, 38, 31)), I.mat('Bowstring', (176, 146, 108))
SIDE = dict(enumerate((bone, light, bone, bone, shade, shade, bone, bone)))

def bones(part, S, mats, tip=None, cols=True):
    """S = (x, z, half width in the bow's plane, half depth) along the bone."""
    R = []
    for i, (x, z, w, d) in enumerate(S):
        a, b = S[max(i-1, 0)], S[min(i+1, len(S)-1)]; tx, tz = b[0]-a[0], b[1]-a[1]; l = math.hypot(tx, tz); nx, nz = -tz/l, tx/l
        if nx < 0: nx, nz = -nx, -nz
        R.append([(x + nx*w*p, d*q, z + nz*w*p) for p, q in OCT])
    V = [[part.v(p) for p in r] for r in R]
    for i in range(len(R)-1):
        for j in range(8):
            m = mats[i]; part.f([V[i][j], V[i][(j+1) % 8], V[i+1][(j+1) % 8], V[i+1][j]], (SIDE[j] if m is None else m))
    part.f(V[0][::-1], mats[0] or knob)
    if tip:
        t = part.v(tip)
        for j in range(8): part.f([V[-1][j], V[-1][(j+1) % 8], t], mats[-1])
    else: part.f(V[-1], mats[-1] or knob)

def long_bone(part, a, b, w, bow=0, e0=1.75, e1=1.6):
    """Shaft between two swollen ends, bent a little by `bow`."""
    S = []; l = math.dist(a, b); ux, uz = (b[0]-a[0])/l, (b[1]-a[1])/l
    for t, k in ((0, e0*.62), (.035, e0), (.10, e0*.97), (.20, 1.08), (.5, .92), (.80, 1.06), (.90, e1*.95), (.965, e1), (1, e1*.60)):
        c = bow*4*t*(1-t); S.append((a[0]+(b[0]-a[0])*t - uz*c, a[1]+(b[1]-a[1])*t + ux*c, w*k, w*(.80 if .15 < t < .85 else .66)*k))
    bones(part, S, [knob, light, None, None, None, None, light, knob])

def lash(name, parent, a, b, w, d, n):
    """Sinew turns over a joint."""
    l = math.dist(a, b); nx, nz = -(b[1]-a[1])/l, (b[0]-a[0])/l
    st = [(p[0]-nx*w, p[1]-nz*w, p[0]+nx*w, p[1]+nz*w, d) for p in (a, ((a[0]+b[0])/2, (a[1]+b[1])/2), b)]
    R, M = coils(st, n, sinew, groove, 2.4, 1.6); I.part(name, parent=parent).loft(R, M)

g = I.part('Grip', (0, 0, 0))
R, M = coils([(-23, -66, 21, -66, 18), (-24, 0, 22, 0, 19), (-23, 66, 21, 66, 18)], 6, wrap, dark, 2.6, 2.5); g.loft(R, M)
for name, s, k in (('Upper', -1, 0), ('Lower', 1, 1)):
    limb = f'{name} limb'; jx = (0, 5)[k]
    p = I.part(limb, (0, 0, s*66))
    long_bone(p, (-2, s*46), (98+jx, s*338), 23, 13*s, 1.5, 1.7)
    fore = I.part(f'{name} fore bone', parent=limb); long_bone(fore, (92+jx, s*308), (316, s*532), 18, 9*s, 1.65, 1.5)
    tip = I.part(f'{name} claw', parent=limb)
    bones(tip, [(296, s*500, 12, 9), (318, s*530, 19, 14), (345, s*566, 18, 13), (366, s*606, 15, 11), (371, s*646, 11.5, 8.5), (362, s*682, 7.5, 5.5)], [claw, clawl, claw, clawl, claw, claw], (343, 0, s*708))
    lash(f'{name} root sinew', limb, (1, s*58), (14, s*96), 33, 25, 3)
    lash(f'{name} joint sinew', limb, (78, s*290), (124, s*348), 34, 27, 4)
    lash(f'{name} tip sinew', limb, (294, s*508), (326, s*542), 27, 20, 3)
cord(I.part('String', (371, 0, 0)), 371, -618, 0, 618, 3.6, string)
I.save('C04 Marrow Bow')
