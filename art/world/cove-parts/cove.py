"""Shared pieces of the smugglers' cove: tarred boats, dark cloth, crates and shaded lamps. The front looks toward -Y."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'town-parts'))
from town import *

R = random.Random(909)
colors = dict(colors, Tar=(58, 52, 54), Pitch=(42, 40, 46), Hull=(86, 66, 56), Night=(52, 50, 72), Plum=(92, 54, 82), Grey=(112, 104, 100), Sand=(178, 158, 126), Slab=(128, 128, 138), Cliff=(104, 106, 120), Wet=(74, 80, 98), Weed=(76, 98, 72),
              **{'glow ember': (255, 128, 66)})


def ring(x, y, z, r, n=8): return [vec(x+math.cos(q*math.tau/n)*r, y+math.sin(q*math.tau/n)*r, z) for q in range(n)]


def cask(x, y, z, k=1., m='Hull'):
    return [Solid.loft([ring(x, y, z+a*k, r*k, 9) for a, r in ((0, .27), (.4, .35), (.8, .27))], m, cap0='Tar', cap1='Oak')]+[Solid.loft([ring(x, y, z+a*k, r*k, 9), ring(x, y, z+(a+.07)*k, r*k, 9)], 'Iron') for a, r in ((.14, .33), (.58, .335))]


def shaded(x, y, z, k=1.):
    """A lantern with shutters: only its front shines."""
    return [Solid.box((.3*k, .3*k, .4*k), 'Tar', (x, y, z)), Solid.box((.18*k, .06*k, .28*k), 'glow ember', (x, y-.15*k, z+.06*k)), Solid.box((.38*k, .38*k, .06*k), 'Iron', (x, y, z-.06*k)),
            Solid.loft([[vec(x+a*.22*k, y+b*.22*k, z+.4*k) for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1))], [vec(x, y, z+.64*k)]], 'Iron'), Solid.box((.05*k, .16*k, .34*k), 'Tar', (x-.14*k, y-.2*k, z+.03*k)), Solid.box((.05*k, .16*k, .34*k), 'Tar', (x+.14*k, y-.2*k, z+.03*k))]


def hull(long, wide, high, m='Tar', inner='Hull', n=9):
    """A boat along X, its keel on z = 0, open at the top."""
    out = []
    def section(i, grow, floor, close=1.):
        a = -1+2*i/n
        b = wide/2*max(.14, (1-abs(a)**2.6))*grow
        z = high*(1+.35*a*a)
        x = a*long/2*close
        return [vec(x, -b, z), vec(x, -b*.82, z*.45), vec(x, -b*.2, floor), vec(x, b*.2, floor), vec(x, b*.82, z*.45), vec(x, b, z)]
    S = [section(i, 1, 0) for i in range(n+1)]; I = [section(i, .84, .16, .97) for i in range(n+1)]
    for i in range(n):
        for k in range(5):
            V = [S[i][k], S[i+1][k], S[i+1][k+1], S[i][k+1], I[i][k], I[i+1][k], I[i+1][k+1], I[i][k+1]]
            c = tone('Plum', (.95, 1.05)[i % 2]) if k in (0, 4) else tone(m, (.92, 1.08, 1.)[(i+k) % 3])
            out.append(Solid([([V[j] for j in f], q) for f, q in (((0, 3, 2, 1), c), ((4, 5, 6, 7), inner), ((0, 1, 5, 4), c), ((1, 2, 6, 5), c), ((2, 3, 7, 6), c), ((3, 0, 4, 7), c))]))
        for k in (0, 5): out.append(beam(S[i][k]*.5+I[i][k]*.5, S[i+1][k]*.5+I[i+1][k]*.5, .16, .1, 'Grey'))
    return out
