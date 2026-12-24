import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]/'_groups/materials'))
"""Two thick coils that spread at the sides, where a third coil shows between them."""
from rope import *
I = Item('U01'); body, dark, tie, seam = I.mat('Hemp', (206,167,115)), I.mat('Hemp groove', (150,112,72)), I.mat('Hemp binding', (200,158,106)), I.mat('Hemp binding seam', (150,112,72))
R, r = .825, .175
ease = lambda p: math.sin(p - .05)**4
top = lambda p: 2.94*r + .42*r*ease(p)
cut = lambda k, a: .07
C = [I.part(n) for n in ('Bottom coil', 'Middle coil', 'Top coil')]
for c in C: c.round = 75
coil(C[0], lambda p: (R + .004, r, 1), r, 9, 2, 9, 2, body, dark, cut, .1, .93)
coil(C[1], lambda p: (R + .085*ease(p), (r + top(p))/2, .3 + .3*ease(p)), r, 9, 2, 6, 1, body, dark, cut, .3, .93)
coil(C[2], lambda p: (R - .012, top(p), 1), r, 9, 2, 9, 2, body, dark, cut, .62, .93)
phi = math.radians(41)
prof = [(-.14, -.02, tie), (-.14, .035, tie), (-.055, .05, seam), (-.045, .04, tie), (-.03, .06, tie), (.045, .06, seam), (.056, .042, tie), (.075, .05, tie), (.14, .035, tie), (.14, -.02, tie)]
B = I.part('Binding'); B.round = 42
binding(B, phi, R, stack(r*1.0, r, top(phi), 6), prof)
I.save('Hemp rope', .32, 0)
