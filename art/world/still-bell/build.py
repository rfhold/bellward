"""Stilltown: the leaning bell tower in the middle of the round deck."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'still-parts'))
from still import *

t = Thing('still-bell', colors)
TOP, LEAN = 5.3, (.62, .12)
def at(sx, sy, z):
    k = z/TOP
    w = 1.62*(1-k)+.86*k
    return vec(sx*w+LEAN[0]*k, sy*w+LEAN[1]*k, z)
frame, roof = [], []
corners = [(-1, -1), (1, -1), (1, 1), (-1, 1)]
for c in corners:
    frame.append(tube([at(*c, -.3), at(*c, TOP)], [.2, .16], 'Oak', 7, cap='Sap'))
    foot = at(*c, 0)
    frame.append(Solid.box((.62, .62, .26), 'Peat', (foot.x, foot.y, 0)))
    frame += bind(at(*c, 2.35).x, at(*c, 2.35).y, 2.2, .235)
for i, a in enumerate(corners):
    b = corners[(i+1) % 4]
    for z in (.62, 2.35, 3.55, 5.1):
        if z == .62 and i == 0: continue
        frame.append(beam(at(*a, z), at(*b, z), .17, .2, 'Ash'))
    frame.append(beam(at(*a, .7), at(*b, 2.25), .13, .15, 'Cedar') if i else beam(at(*a, 2.45), at(*b, 3.45), .12, .14, 'Cedar'))
    if i in (1, 3): frame.append(beam(at(*b, 2.45), at(*a, 3.45), .12, .14, 'Cedar'))
frame.append(beam(at(-1, 0, 4.98), at(1, 0, 4.98), .24, .26, 'Peat'))
M = at(0, 0, TOP)
for side in range(4):
    turn = Matrix.Translation((M.x, M.y, 0)) @ Matrix.Rotation(side*math.pi/2, 4, 'Z')
    for i in range(5):
        lo, hi = i/5, min(1, (i+1)/5+.05)
        ring_ = lambda k: (1.5*(1-k)+.02, TOP-.1+2.15*k)
        (w0, z0), (w1, z1) = ring_(lo), ring_(hi)
        n = max(1, round(w0/.42))
        for j in range(n):
            u0, u1 = -1+2*j/n, -1+2*(j+1)/n
            drop = R.uniform(0, .07)
            P = [vec(u0*w0, -w0-.02, z0-drop), vec(u1*w0-.015, -w0-.02, z0-drop), vec(u1*w1-.015, -w1, z1), vec(u0*w1, -w1, z1)]
            V = P+[p+vec(0, -.07, .09) for p in P]
            F = [(3, 2, 1, 0), (4, 5, 6, 7), (0, 1, 5, 4), (1, 2, 6, 5), (2, 3, 7, 6), (3, 0, 4, 7)]
            roof.append(Solid.mesh(V, F, 'Damp' if i == 0 else R.choice(('Moss', 'Moss', 'Slime'))).turned(turn))
roof.append(tube([(M.x, M.y, 7.2), (M.x+.05, M.y, 7.75)], [.09, .03], 'Peat', 6))
prof = ((.5, 3.62), (.53, 3.7), (.43, 3.86), (.34, 4.2), (.27, 4.5), (.1, 4.62))
B = at(0, 0, 4.2)
bell = [Solid.loft([[vec(B.x+math.cos(k*math.tau/12)*r, B.y+math.sin(k*math.tau/12)*r, z) for k in range(12)] for r, z in prof], lambda i, k: 'Shine' if i == 0 else 'Brass', cap0='Deep', cap1='Brass'),
        tube([(B.x, B.y, 4.58), (B.x+.08, B.y, 4.98)], [.07, .07], 'Iron', 6), tube([(B.x, B.y, 3.8), (B.x, B.y, 3.4)], [.04, .1], 'Iron', 6),
        tube([(B.x, B.y, 3.42), (B.x-.1, B.y-.2, 2.2), (B.x-.1, B.y-.35, 1.2)], [.025]*3, 'Rope', 5)]
moss = []
for c in corners: moss += beard(at(*c, 3.5).x, at(*c, 3.5).y-.12, 3.5, 3, .7)
for x in (-1.1, -.4, .5, 1.2): moss += beard(M.x+x, M.y-1.5, TOP-.12, 3, .5)
for k in range(9):
    a = k*math.tau/9+.2
    moss.append(lump(R, (R.uniform(.3, .55), R.uniform(.3, .5), .24), 8, R.choice(('Moss', 'Fern', 'Damp'))).moved(math.cos(a)*R.uniform(1.2, 1.9), math.sin(a)*R.uniform(1.2, 1.9), .04))
p = at(1, -1, 2.9)
arm = [beam((p.x, p.y, 2.95), (p.x+.75, p.y-.35, 3.05), .1, .12, 'Oak')]+lamp(p.x+.7, p.y-.33, 3.02)
for n, parts in (('frame', frame), ('roof', roof), ('bell', bell), ('moss', moss), ('lamp', arm)): t.add('full/'+n, parts)
t.save()
