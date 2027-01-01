"""A stump of rock with turf on its ledges. Nobody has to climb it."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'isle-parts'))
from isle import *

t = Thing('isle-crag', colors); S, G = [], []
for x, y, r, h, lx, ly in ((-.2, .55, 1.2, 2.3, .10, -.12), (.95, .25, .95, 1.5, .16, -.05), (-1.25, .1, .85, 1.1, -.14, -.06), (.2, -.65, .95, .72, .02, -.14), (1.55, -.5, .55, .42, .1, -.1)):
    n = 9; q = R.random(); wild = [[R.uniform(.84, 1.10) for _ in range(n)] for _ in range(5)]
    def row(j, z, s, tilt=0.):
        out = []
        for i in range(n):
            a = (i+q)*math.tau/n; u, v = math.cos(a)*r*wild[j][i]*s, math.sin(a)*r*wild[j][i]*s*.86
            out.append(vec(x+u+lx*z*.5, y+v+ly*z*.3, z+tilt*(u*lx+v*ly)*min(1.6, h*.6)))
        return out
    top = row(4, h, .82, 1.)
    S.append(Solid.loft([row(0, -.3, 1.14), row(1, h*.28, 1.05), row(2, h*.52, .98), row(3, h*.76, .92), top], 'rock', cap0='rock', cap1='rock').painted(pale))
    c = sum(top, Vector())/n
    G.append(lump(R, (r*1.78, r*1.52, .42), 16).painted(turf).moved(c.x, c.y, h-.02)); G += tuft(c.x+r*.35, c.y-r*.3, h+.12, .8, 5)
t.add('full/rock', S+[lump(R, (w, w*.8, w*.6), 9).painted(pale).moved(x, y, .05) for x, y, w in ((-1.5, -.9, .6), (1.0, -1.35, .5), (2.2, .1, .42), (-.6, -1.2, .3))]); t.add('full/turf', G); t.save()
