"""An old well where the ways rest: two courses of worn stone, still water that shines a little, a bucket somebody left, and mushrooms at its foot."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'cave-parts'))
from cave import *

colors = dict(colors, Stone1=(92, 92, 112), Stone2=(112, 112, 130), Stone3=(134, 132, 146), Worn=(158, 154, 160), Wet=(52, 58, 78), Rope=(150, 128, 98),
              **{'glow deep': (16, 58, 74), 'glow mid': (30, 96, 112), 'glow water': (74, 168, 180)})
t = Thing('cave-well', colors); mid = shade(R, ('Stone1', 'Stone2', 'Stone3')); top = shade(R, ('Stone2', 'Stone3', 'Worn'))


def course(n, r, w, d, z, h, turn, paint, gaps=(), lean=0.):
    out = []
    for k in range(n):
        if k in gaps: continue
        s = lump(R, (w*R.uniform(.92, 1.06), d*R.uniform(.9, 1.08), h*R.uniform(.94, 1.1)), 9, 'rock').painted(paint)
        out.append(s.turned(Matrix.Rotation(math.tau*(k+turn)/n+R.uniform(-.03, .03), 4, 'Z') @ Matrix.Translation((0, r, z+h/2)) @ Matrix.Rotation(rad(lean+R.uniform(-4, 4)), 4, 'X')))
    return out


# The lower course is whole, one stone of the upper one has fallen out toward the way.
t.add('full/foot', course(11, 1.22, .80, .62, -.10, .46, 0, mid))
t.add('full/rim', course(9, 1.17, .92, .60, .30, .38, .3, top, gaps=(5,)))
t.add('full/fallen', [lump(R, (.86, .56, .36), 9, 'rock').painted(top).turned(Matrix.Translation((1.15, -1.72, .13)) @ Matrix.Rotation(rad(28), 4, 'Z') @ Matrix.Rotation(rad(9), 4, 'X'))])
# The shaft, dark and wet above the water.
def edge(r, z, n=16): return ring(0, 0, z, r, n)
cloth(t, 'full/shaft', [([edge(1.0, .34)[k], edge(.98, .12)[k], edge(.98, .12)[(k+1) % 16], edge(1.0, .34)[(k+1) % 16]], 'Wet') for k in range(16)])
water = []
for k in range(16):
    j = (k+1) % 16
    for (r0, r1, m) in ((.99, .72, 'glow deep'), (.72, .36, 'glow mid')):
        a, b = edge(r0, .13), edge(r1, .13); water.append(([a[k], a[j], b[j], b[k]], m))
    a = edge(.36, .13); water.append(([a[k], a[j], vec(0, 0, .13)], 'glow mid'))
# Two bows of light on it.
for r, a0, a1 in ((.62, 200, 262), (.40, 30, 96), (.80, 40, 70)):
    P = [rad(a0+(a1-a0)*i/6) for i in range(7)]
    for i in range(6):
        w = [.035*math.sin(math.pi*x/6)+.004 for x in (i, i+1)]
        water.append(([vec(math.cos(P[i])*(r-w[0]), math.sin(P[i])*(r-w[0]), .136), vec(math.cos(P[i])*(r+w[0]), math.sin(P[i])*(r+w[0]), .136), vec(math.cos(P[i+1])*(r+w[1]), math.sin(P[i+1])*(r+w[1]), .136), vec(math.cos(P[i+1])*(r-w[1]), math.sin(P[i+1])*(r-w[1]), .136)], 'glow water'))
cloth(t, 'full/water', water)


# A bucket on the rim, with its rope.
m = Matrix.Translation((-1.12, -.46, .70)) @ Matrix.Rotation(rad(-14), 4, 'Y')
wood = shade(R, ('Board', 'Plank'))
t.add('full/bucket', [tube([(0, 0, 0), (0, 0, .36)], [.17, .23], 'rock', 9).painted(wood).turned(m), tube([(0, 0, .07), (0, 0, .11)], [.195, .20], 'Iron', 9).turned(m), tube([(0, 0, .26), (0, 0, .30)], [.225, .23], 'Iron', 9).turned(m)])
t.add('full/rope', [tube([(-1.1, -.46, 1.06), (-1.45, -.55, .72), (-1.62, -.62, .30), (-1.66, -.75, .04), (-1.95, -.72, .035), (-1.98, -1.05, .035), (-1.66, -1.10, .035)], [.028]*7, 'Rope', 5)])
for x, y, r, h in ((1.62, .62, .26, .42), (1.86, .28, .17, .26), (1.50, 1.0, .15, .22), (-1.0, 1.55, .20, .30), (-1.32, 1.38, .13, .20)): t.add('full/mushrooms', mushroom(x, y, r, h, 9))
t.save()
