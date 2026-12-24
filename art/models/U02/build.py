import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]/'_groups/materials'))
from rope import *
I = Item('U02'); body, dark, tie, seam = I.mat('Hide cord', (128,90,69)), I.mat('Hide cord groove', (82,53,39)), I.mat('Hide binding', (156,111,83)), I.mat('Hide binding seam', (88,58,43))
R, r = .855, .145
for i, (n, dr) in enumerate((('Bottom coil', -.004), ('Middle coil', .012), ('Top coil', -.012))):
    slit = lambda k, a: .12*min(1, max(0, 1.6*math.cos(a - 2.2 - 1.7*k - i)))*(k % 3 != 1)
    coil(I.part(n), lambda p: (R + dr, r + 1.8*r*i, 1), r, 6, 2, 8, 2, body, dark, slit, .15 + .3*i, .9, .5)
prof = [(-.15, -.02, tie), (-.15, .04, tie), (-.135, .06, tie), (-.014, .06, tie), (-.005, .04, seam), (.005, .04, tie), (.014, .06, tie), (.135, .06, tie), (.15, .04, tie), (.15, -.02, tie)]
binding(I.part('Binding'), 0, R - .008, stack(r*.95, r, 4.6*r), prof)
I.save('Hide rope', .32, 0)
