"""Q06 moon pendant: faceted grey crescent on a long link and a red cord."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_groups/jewelry"))
from neck import *

I = Neck('Q06', 'Q06 Moon pendant', TILT.get('Q06', 28))
s = [I.mat('Moon '+n, c) for n, c in (('light', (166, 162, 161)), ('face', (148, 144, 144)), ('edge', (130, 126, 127)), ('back', (120, 116, 117)))]
I.cord((158, 74, 60), (158, 74, 60)); c = I.at(0)[0]
I.link(c, 18, (s[0], s[1], s[2]), 40, 19, 8)
P = I.part('Moon', 'Bail', c); O, RO, RI, off = Vector((0, 0, -14-62)), 62, 37, 22; n = 13; rings = []
for i in range(n):
    u = i/(n-1); a, b = rad(30+300*u), rad(43+274*u)
    p = O+Vector((RO*math.cos(a), 0, RO*math.sin(a))); q = O+Vector((off+RI*math.cos(b), 0, RI*math.sin(b)))
    if i in (0, n-1): q = p+(q-p).normalized()*1.6
    k = min(1, .16+(p-q).length/30); m = p.lerp(q, .42); y = lambda v, d: v+Vector((0, d, 0))
    rings.append([y(p, -5*k), y(m, -11*k), y(q, -7*k), y(q, 7*k), y(m, 11*k), y(p, 5*k)])
P.loft(rings, [s[0], s[1], s[2], s[3], s[3], s[2]], (s[2], s[2]))
I.save()
