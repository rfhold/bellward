"""L07 leather trousers: heavier leather legs with flat gathered fronts, wide rolled belt, plain square buckle and a fly strip."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / '_groups/cloth'))
from trousers import *
S = Scene('L07', (.0008, .0009, .000815), 555, 212, [
    ('Dark leather', (92, 58, 45), .84), ('Dark leather edge', (112, 72, 55), .82), ('Dark leather hem', (82, 51, 40), .86), ('Leather lining', (52, 34, 26), .92),
    ('Leather belt', (102, 62, 47), .82), ('Leather belt edge', (66, 40, 32), .86), ('Leather belt light', (122, 77, 59), .8), ('Brass', (190, 140, 74), .66), ('Brass light', (208, 160, 94), .62)])
Z = lambda z, P: [(x, y, z) for x, y in P]
rim = [(0,350,96), (84,346,94), (160,352,90), (208,392,83), (229,460,74), (229,622,64), (190,668,60), (98,682,57), (0,682,56)]
low = Z(200, [(0,336), (86,332), (170,336), (222,372), (254,440), (254,622), (210,688), (106,706), (0,706)])
top = [(x * .97, 535 + (y - 535) * .97, 118 - 34 * (y - 332) / 362) for x, y, z in low]
hips = [rim, top, low,
        Z(290, [(0,332), (82,326), (178,328), (244,360), (288,426), (290,610), (236,700), (110,722), (0,708)]),
        Z(372, [(0,338), (60,330), (184,328), (262,356), (314,414), (316,600), (252,680), (116,692), (0,680)])]
legs = [Z(520, [(8,520), (34,420), (98,342), (200,330), (284,352), (344,402), (344,580), (276,670), (126,682), (36,625)]),
        Z(655, [(32,520), (62,415), (128,346), (212,332), (304,358), (360,410), (359,575), (290,662), (140,676), (56,615)]),
        [(52,520,762), (72,420,742), (176,352,768), (226,346,770), (276,356,768), (348,420,752), (346,560,748), (282,650,752), (152,670,762), (66,612,752)],
        [(72,512,818), (92,430,812), (160,380,826), (226,370,822), (288,392,818), (326,440,820), (324,540,814), (266,620,820), (158,642,824), (88,592,814)],
        ell(207, 500, 101, 112, 866, 2)]
cuff = [ell(207, 500, 116, 126, 876), ell(207, 500, 116, 126, 886), ell(207, 500, 107, 116, 950), ell(207, 500, 98, 106, 970)]
hang = lambda p: lean(p, 580, 866, 112, -36, 440)
b = body(S, 'Trousers', hips, ((0,380,440), (0,520,482), (0,645,446)), legs, cuff, ('Dark leather', ('Dark leather edge', 'Dark leather edge', 'Leather belt', 'Dark leather hem'), 'Leather lining'), hang); T = tree(b)
belt(S, 'Belt', low, (106, 80), (200, 188), 11, ('Leather belt light', 'Leather belt light', 'Leather belt', 'Leather belt edge', 'Leather belt edge', 'Leather belt edge'))

def octo(w, h, c, y): return [(x, y, 150 + z) for x, z in ((c-w,-h), (w-c,-h), (w,c-h), (w,h-c), (w-c,h), (c-w,h), (-w,h-c), (-w,c-h))]
k = S.part('Square buckle'); k.loft([octo(57,55,9,332), octo(58,56,10,310), octo(47,45,6,300)], lambda j, i: 'Brass light' if j and i in (0, 1, 7) else 'Brass', 'Brass light'); k.done()
def P(x, z, off): return S.hit(T, x, z, off, miss=345)
k = S.part('Fly strip'); st = []
for z, w in ((190, 36), (270, 36), (336, 33), (384, 7)):
    a, m, c = P(-w, z, 7), P(0, z, 8), P(w, z, 7); st.append([a, m, c, add(c, 0, 12), add(m, 0, 12), add(a, 0, 12)])
k.loft(st, lambda j, i: 'Leather belt' if i < 2 else 'Leather belt edge', 'Leather belt edge'); k.done()
S.finish()
