"""Page symbols in picture pixels. Shared by the models and the corrected pictures. No Blender here."""
import math

def spline(K, steps=3):
    """Catmull-Rom through (x, z, half width)."""
    K = [tuple(2*a-b for a, b in zip(K[0], K[1])), *K, tuple(2*a-b for a, b in zip(K[-1], K[-2]))]; out = []
    for i in range(1, len(K)-2):
        for s in range(steps):
            t = s/steps; a, b, c, d = K[i-1:i+3]
            out.append(tuple(.5*(2*q+(r-p)*t+(2*p-5*q+4*r-w)*t*t+(3*q-p-3*r+w)*t**3) for p, q, r, w in zip(a, b, c, d)))
    return out+[K[-2]]

def stroke(C, caps=(0, 0)):
    """Outline of a line with changing width. caps push the ends out as a blunt point."""
    L, R = [], []; n = len(C)
    for i, (x, z, w) in enumerate(C):
        a, b = C[max(i-1, 0)], C[min(i+1, n-1)]; d = math.hypot(b[0]-a[0], b[1]-a[1]); nx, nz = -(b[1]-a[1])/d, (b[0]-a[0])/d
        L.append((x+nx*w, z+nz*w)); R.append((x-nx*w, z-nz*w))
    def tip(p, q, c):
        d = math.dist(p[:2], q[:2]); return [(p[0]+(p[0]-q[0])/d*c, p[1]+(p[1]-q[1])/d*c)] if c else []
    return L+tip(C[-1], C[-2], caps[1])+R[::-1]+tip(C[0], C[1], caps[0])

arc = lambda cx, cz, rx, rz, a, b, w, n: [(cx+rx*math.cos(math.radians(a+(b-a)*i/n)), cz-rz*math.sin(math.radians(a+(b-a)*i/n)), w(i/n)) for i in range(n+1)]

def dome():
    """See-through half sphere standing on its ring, seen from 23 degrees above.
    Arch and front of the ring are one frame of equal width; the back of the ring and two meridians lie inside it."""
    cx, cz, R, e = 187, 222, 94, math.radians(23); rz = R*math.sin(e)
    def loop(d, low):   # d widens the outline; the front of the ring is firmer than the arch
        top = arc(cx, cz, R+d, R+d, 180, 0, lambda t: 0, 12); front = arc(cx, cz, R+d, rz+d*low, 0, -180, lambda t: 0, 9)
        return [p[:2] for p in top+front[1:-1]]
    def rib(az):
        a = math.radians(az); q = [math.radians(90-k*90/5) for k in range(6)]
        return stroke([(cx+R*math.cos(t)*math.sin(a), cz-R*(math.sin(t)*math.cos(e)-math.cos(t)*math.cos(a)*math.sin(e)), 2.9) for t in q])
    return {
        'Dome wall': (loop(0, 1), 'Dome glass', 6, 2),
        'Ring back': (stroke(arc(cx, cz, R, rz, 176, 4, lambda t: 3, 9)), 'Ink gold pale', 8, 1),
        'Dome rib left': (rib(-36), 'Ink gold', 9.5, 1),
        'Dome rib right': (rib(36), 'Ink gold', 9.5, 1),
        'Dome frame': (loop(6.5, 1.3), 'Ink gold', 13, 2.6, [loop(-6, 1.3)])}

CURL = [(171,150,1.6),(160,130,4),(158,108,6),(167,86,7.4),(187,71,8),(210,72,7.8),(224,88,7.2),(219,107,6.4),(202,111,5.6),(194,99,4.6)]

def SYMBOL(tag, T):
    if tag == 'X03': return dome()
    if tag == 'X01': return {n: (P, 'Ink fire', 9, 5) for n, P in zip(('Symbol flame', 'Symbol spark left', 'Symbol spark right', 'Symbol ember'), T)}
    if tag == 'X02': return {'Symbol bolt': (T[0], 'Ink storm', 9, 5.5)}
    if tag == 'X04': return {'Symbol sprout': (T[1], 'Ink life', 9, 5), 'Symbol curl': (stroke(spline(CURL, 3), (3, 4)), 'Ink life', 9, 3.4)}
    if tag == 'X05': return {f'Symbol arm {i+1}': (P, 'Ink wind', 9, 6) for i, P in enumerate(T)}
