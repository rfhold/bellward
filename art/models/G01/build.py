"""G01 quill book. Icon coordinates are the 90x90 icon enlarged 5.44 times, offset (500, 500)."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / '_groups/shields'))
from books import *
b = Book('G01', .35, 747, 507, 478, 515, 624, 987, 276, 73, 40,
         {'Cover': (112, 71, 64), 'Cover edge': (138, 90, 81), 'Cover groove': (72, 43, 40), 'Spine': (105, 63, 59)})
b.bands([(591, 620, 650), (805, 837, 870)], 636, 15)
for front in (True, False):
    Y, name, piv = b.side(front); F = b.I.part(name.split()[0] + ' frame', name, piv)
    x0, x1, z0, z1, k = b.fx(655), b.fx(948), b.fz(543), b.fz(946), 24*b.K
    q = [(x0+k, z0), (x1-k, z0), (x1, z0+k), (x1, z1-k), (x1-k, z1), (x0+k, z1), (x0, z1-k), (x0, z0+k)]
    F.sweep(q, [(0, Y(5)), (0, Y(-2)), (7, Y(-8)), (13, Y(-8)), (20, Y(-2)), (20, Y(5))],
            ['Cover groove', 'Cover groove', 'Cover edge', 'Cover', 'Cover groove', 'Cover'])

# feather: the vane halves are flat tilted planes that meet on the straight shaft
view = lambda x, z: b.p((712 + (x-414)*168/284, 608 + (z-216)*275/504))
A, Z = view(690, 216), view(429, 714)
left = [(600, 262), (525, 322), (490, 375), (485, 425), (472, 365), (440, 420), (423, 505), (430, 565), (458, 617)]
right = [(480, 642), (530, 638), (585, 610), (622, 572), (655, 520), (680, 466), (605, 483), (662, 447), (698, 365), (670, 380), (688, 345)]
Q = b.I.part('Quill', 'Front cover', b.fp)
ux, uz = Z[0]-A[0], Z[1]-A[1]; l = math.hypot(ux, uz); ux, uz = ux/l, uz/l
def depth(p): return -22 + 9*min(abs((p[0]-A[0])*uz - (p[1]-A[1])*ux)/110, 1.4)
def shaft(t): return (A[0]+ux*l*t, A[1]+uz*l*t)
end = shaft(.83)
top = lambda p: Q.v((p[0], depth(p), p[1])); low = lambda p: Q.v((p[0], 4, p[1]))
Ls, Rs = [view(*p) for p in left], [view(*p) for p in right]
ta, te, ba, be = top(A), top(end), low(A), low(end)
tl, tr, bl, br = [top(p) for p in Ls], [top(p) for p in Rs], [low(p) for p in Ls], [low(p) for p in Rs]
for loop, m in (([ta] + tl + [te], 'Brass edge'), ([te] + tr + [ta], 'Brass')): Q.f(loop, m)
rim, rb = [ta] + tl + [te] + tr, [ba] + bl + [be] + br
for i in range(len(rim)): Q.f([rim[i-1], rim[i], rb[i], rb[i-1]], 'Brass deep')
Q.f(rb[::-1], 'Brass')
H = b.I.part('Quill shaft', 'Front cover', b.fp)
rings = []
for t, w in ((.03, 1.5), (.45, 5), (.83, 9), (1, 12)):
    c = shaft(t); e = lambda s, y: (c[0]-uz*s*w, y, c[1]+ux*s*w)
    rings.append([e(-1, 3), e(-1, -21), e(-.4, -28), e(.4, -28), e(1, -21), e(1, 3)])
H.loft(rings, 'Brass edge', ('Brass edge', 'Brass'), colmat=['Brass deep', 'Brass', 'Brass edge', 'Brass deep', 'Brass deep', None])
b.I.save('G01 Quill Book')
