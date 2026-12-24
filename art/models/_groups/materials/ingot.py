"""One bar for V01-V08. Pixels from views 0 and 1: base 485 x 910, top 325 x 765, height 278."""
from forge import *

def bar(tag, name, top, side, edge, rim, size=.22):
    I = Item(tag); f, s, e, r = [I.mat(f'{name} {n}', c, .8) for n, c in (('top', top), ('side', side), ('top edge', edge), ('side edge', rim))]
    P = I.part(f'{name} bar')
    def ring(hx, hy, z, c, n=2):
        """Rectangle with rounded corners of size c."""
        out = []
        for sx, sy, a0 in ((1, 1, 0), (-1, 1, 90), (-1, -1, 180), (1, -1, 270)):
            for t in range(n+1):
                a = math.radians(a0 + 90*t/n); out.append((sx*(hx-c) + c*math.cos(a), sy*(hy-c) + c*math.sin(a), z))
        return out
    H = 278; b, t = (242, 455), (168, 388)
    at = lambda z: [p + (q-p)*z/H for p, q in zip(b, t)]
    c = 26
    rings = [ring(b[0]-20, b[1]-20, 0, c*.6), ring(*at(20), 20, c), ring(*at(H-14), H-14, c), ring(t[0]-13, t[1]-13, H, c*.6)]
    P.loft(rings, lambda i, j: e if i == 2 else r if i == 1 and j % 3 != 2 else s, (s, f))
    I.save(f'{name} bar', size, 1)
