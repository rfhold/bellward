"""Shared pieces of the Trappers' Post: logs, hides and furs under snow. The front looks toward -Y."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'keep-parts'))
from keep import *

colors = dict(colors, Fox=(196, 104, 52), Wolf=(128, 130, 142), Bear=(92, 62, 46), Hare=(214, 206, 194), Hide=(182, 138, 96), Flesh=(206, 164, 124), Blue=(58, 92, 128))


def pelt(w, h, m, belly='Flesh', bend=.0):
    """A skin with four legs and a tail, flat in X and Z, its middle at 0."""
    P = [(-.18, .5), (.18, .5), (.3, .4), (.56, .47), (.6, .33), (.4, .2), (.36, -.16), (.58, -.34), (.5, -.48), (.24, -.4), (.07, -.42), (.05, -.66), (-.05, -.66),
         (-.07, -.42), (-.24, -.4), (-.5, -.48), (-.58, -.34), (-.36, -.16), (-.4, .2), (-.6, .33), (-.56, .47), (-.3, .4)]
    F = [vec(x*w, -.03-bend*x*x, z*h) for x, z in P]; k = len(F)
    V = F+[p+vec(0, .06, 0) for p in F]
    skin = Solid.mesh(V, [tuple(range(k-1, -1, -1)), tuple(range(k, 2*k))]+[(i, (i+1) % k, k+(i+1) % k, k+i) for i in range(k)], m)
    I = [vec(p.x*.62, -.05-bend*x*x, p.z*.66) for p, (x, _) in zip(F, P)]
    J = [p+vec(0, .03, 0) for p in I]
    return [skin, Solid.mesh(I+J, [tuple(range(k-1, -1, -1)), tuple(range(k, 2*k))]+[(i, (i+1) % k, k+(i+1) % k, k+i) for i in range(k)], belly)]


def moved(parts, x, y, z, turn=None):
    return [(p.turned(turn) if turn is not None else p).moved(x, y, z) for p in parts]


def frame(w, h, m, belly='Flesh', lean=12):
    """A hide laced into a frame of poles that leans back."""
    out = [rail((-w/2, 0, 0), (-w/2, 0, h), .06), rail((w/2, 0, 0), (w/2, 0, h), .06), rail((-w/2-.2, -.05, h-.16), (w/2+.2, -.05, h-.16), .055), rail((-w/2-.2, -.05, .36), (w/2+.2, -.05, .36), .055)]
    out += moved(pelt(w*.74, h*.6, m, belly), 0, -.06, h*.56)
    for a, b, c, d in ((.43, .82, .5, .86), (-.43, .82, -.5, .86), (.43, .37, .5, .3), (-.43, .37, -.5, .3)):
        out.append(tube([(a*w, -.07, b*h), (c*w, -.05, d*h)], [.018, .018], 'Straw', 4))
    out = moved(out, 0, 0, 0, Matrix.Rotation(rad(-lean), 4, 'X'))
    y = math.sin(rad(lean))*h*.8
    return out+[rail((0, y+.02, h*.8), (0, y+.75, -.1), .05), snow(0, math.sin(rad(lean))*(h-.16)-.03, h-.12, w+.3, .16, .08)]


def roll(x, y, z, m, long=.7, r=.13, turn=0):
    return [tube([(-long/2, 0, 0), (long/2, 0, 0)], [r, r], m, 8, cap='Flesh').turned(Matrix.Rotation(rad(turn), 4, 'Z')).moved(x, y, z+r), Solid.box((.05, r*2.1, r*2.1), 'Straw', (0, 0, -r*1.05)).turned(Matrix.Rotation(rad(turn), 4, 'Z')).moved(x, y, z+r)]
