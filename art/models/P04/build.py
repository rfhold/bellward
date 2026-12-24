"""P04 braided ring: a real three-strand plait closed around the finger."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_groups/jewelry"))
from rings import *

I = Item('P04', 'P04 Braided ring')
cols = [I.mat('Straw gold', (196, 152, 96)), I.mat('Straw gold light', (208, 166, 108)), I.mat('Straw gold deep', (184, 139, 86))]
R, A, B, M, N = 12.3, 2.35, .65, 5, 60
def path(t, k):
    p = M*t + k*math.tau/3
    return Vector(wrap(math.degrees(t), A*math.sin(p), R + B*math.sin(2*p)))
W, H = 3.75, 2.2     # half width and half thickness of the finished band
def press(q, soft=.72):
    """Press a point into the band's oval outline. The squeeze keeps depth order, so upper strands stay on top."""
    r = math.hypot(q.x, q.z); y, d = q.y/W, (r-R)/H; g = (abs(y)**2.4+abs(d)**2.4)**(1/2.4)
    if g <= soft: return q
    k = (soft+(1-soft)*math.tanh((g-soft)/(1-soft)))/g; n = R+d*k*H
    return Vector((q.x*n/r, q.y*k, q.z*n/r))
# lens section: the broad face looks out on the crossings and turns sideways where a strand rounds the edge
sec = [(-1, 0), (-.5, .9), (.5, .9), (1, 0), (.5, -.9), (-.5, -.9)]
for k in range(3):
    P = I.part('Strand '+'ABC'[k]); rings = []
    for i in range(N):
        t = i/N*math.tau; p = M*t + k*math.tau/3; c = path(t, k); d = (path(t+.01, k)-path(t-.01, k)).normalized()
        al = rad(78*math.cos(p)); out = Vector(wrap(math.degrees(t), 0, 1))
        up = Vector((0, 1, 0))*math.cos(al) + out*math.sin(al); s = d.cross(up).normalized(); u = s.cross(d)
        rings.append([press(c + s*a*1.75 + u*b*1.65) for a, b in sec])
    P.loft(rings, cols[k], torus=True, smooth=range(6))
I.save()
