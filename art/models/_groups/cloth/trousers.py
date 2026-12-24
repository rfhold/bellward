"""Shared assembly for the two trousers. Contours come from each build file; points are (x, y, z) concept pixels.
Hip rows run front centre -> side -> rear centre (9 points). Leg rings have 10: inner, inner-front, 7 round the outside, inner-rear."""
from cloth import *
def lean(p, z0=660, z1=884, dy=90, dx=-36, front=480):
    """Carry the lower leg back and in, to where the resting shins are."""
    if p[1] < front: z0 += (z1 - z0) * .45  # the front blouses over the cuff
    t = min(max((p[2] - z0) / (z1 - z0), 0), 1); t = t * t * (3 - 2 * t); return (p[0] + dx * t, p[1] + dy * t, p[2])
def ell(cx, cy, rx, ry, z, wave=0):
    a = [180, 225, 262, 292, 322, 350, 28, 62, 98, 137]
    return [(cx + rx * math.cos(math.radians(q)), cy + ry * math.sin(math.radians(q)), z + (wave if k % 2 else -wave)) for k, q in enumerate(a)]
def body(S, name, hips, crotch, legs, cuff, mats, hang=lean):
    main, cuffm, inner = mats; t = S.part(name, True); Cf, X, Cr = crotch
    t.grid(hips, main, run=lambda j, i: ('leg', i) if j == 3 and i in (1, 2, 3, 4, 5) else None); h = hips[-1]; L = [[hang(p) for p in r] for r in legs]; a = L[0]
    t.f([Cf, h[0], a[1]], main); t.f([h[8], Cr, a[9]], main); t.f([X, Cf, a[1], a[0]], main); t.f([Cr, X, a[0], a[9]], main)
    up = [h[0]] + h[1:8] + [h[8]]; dn = a[1:10]
    t.grid([up, dn], main, run=lambda j, i: ('leg', i) if i else None)
    t.grid(L, main, True, run=lambda j, i: ('leg', i - 1) if j < 2 and 1 < i < 9 else None); C = [[hang(p) for p in r] for r in cuff]; t.grid([L[-1], C[0]], cuffm[0], True); t.grid(C, lambda j, i: cuffm[min(j + 1, len(cuffm) - 1)], True)
    t.out = (170, 535, 450); t.shell(.007, inner, main, rims=lambda p: cuffm[-1] if p[2] > 800 else main)
    return t.done()
def belt(S, name, row, z0, z1, out, mats):
    """Closed band round the waist row; z0 and z1 give (front, rear) heights of its top and bottom edge."""
    loop = [(p, 1) for p in row] + [(p, -1) for p in row[-2:0:-1]]; rings = []
    ys = [p[1] for p in row]; lo, hi = min(ys), max(ys)
    for p, s in loop:
        q = (p[1] - lo) / (hi - lo); a, b = z0[0] + (z0[1] - z0[0]) * q, z1[0] + (z1[1] - z1[0]) * q; d = math.hypot(p[0], p[1] - 535)
        rings.append([(s * p[0] * (1 + o / d), 535 + (p[1] - 535) * (1 + o / d), a + (b - a) * f) for o, f in ((-3, .02), (out - 5, 0), (out, .10), (out, .88), (out - 6, 1), (-3, .98))])
    k = S.part(name); k.loft(rings, lambda j, i: mats[i]); return k.done()
