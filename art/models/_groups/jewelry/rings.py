"""Ring parts. The finger runs along Y; angle a is degrees from the top, positive toward +X."""
from lib import *

HOLE = 10.0
wrap = lambda a, y, r: (r*math.sin(rad(a)), y, r*math.cos(rad(a)))

def band(I, body, side, inner, half, outer, name='Band', n=16, cham=.9, ichm=.5, phase=0, lit=None):
    """Closed band with n broad outer facets and a rounder bore. half(a) and outer(a) take |angle| tables."""
    P = I.part(name); st = 360/n; rings = []
    for k in range(2*n):
        a = phase + k*st/2; u = abs((a+180) % 360 - 180)
        w, ro = interp(half, u), interp(outer, u)
        if k % 2:                      # mid-facet points lie on the chord, so each outer facet stays one plane
            e = [abs((a+s*st/2+180) % 360 - 180) for s in (-1, 1)]
            ro = sum(interp(outer, x) for x in e)/2*math.cos(rad(st/2)); w = sum(interp(half, x) for x in e)/2
        r1 = HOLE+ichm
        rings.append([wrap(a, y, r) for y, r in ((-w+ichm, HOLE), (-w, r1), (-w, ro-cham), (-w+cham, ro), (w-cham, ro), (w, ro-cham), (w, r1), (w-ichm, HOLE))])
    P.loft(rings, [side, side, lit or body, body, lit or body, side, side, inner], torus=True, smooth=(7,))
    return P

def leaf(P, cols, r0, h, top, rim, shade, vein, rw=.5, vw=.32, wall=None, near=0):
    """Leaf wrapped on the band. cols: angle at front edge, y front, angle at midrib, y mid, angle rear, y rear, height scale."""
    rings = []
    for (af, yf, am, ym, ab, yb, k) in cols:
        t = r0+h*k; f = min(.45, rw/max(.01, abs(ym-yf))); g = min(.45, rw/max(.01, abs(yb-ym)))
        v = min(vw, abs(ym-yf)*.3, abs(yb-ym)*.3)
        L = lambda a, b, s: a+(b-a)*s
        rings.append([wrap(af, yf, r0-.7), wrap(af, yf, t-.35), wrap(L(af, am, f), L(yf, ym, f), t), wrap(am, ym-v, t+.32), wrap(am, ym+v, t+.32),
                      wrap(L(ab, am, g), L(yb, ym, g), t), wrap(ab, yb, t-.35), wrap(ab, yb, r0-.7), wrap(am, ym, r0-.7)])
    row = [shade, rim, top, vein, top, rim, shade, shade, shade]
    P.loft(rings, lambda i, j: wall if wall and (j == 6 or j == 0 and i < near) else row[j], (shade, shade))
