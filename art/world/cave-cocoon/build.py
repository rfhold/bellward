"""What the spiders keep for later: a rope of silk between two fangs of rock, and on it a stag, a man and something small, head down and clear of the floor."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'cave-parts'))
from cave import *

colors = dict(colors, Dim1=(74, 64, 80), Dim2=(60, 52, 68), Fang1=(74, 64, 90), Fang2=(94, 84, 112), Fang3=(116, 106, 132), Silk1=(108, 96, 106), Silk2=(140, 126, 134), Silk3=(172, 158, 160), Silk4=(204, 192, 190), Silk5=(224, 214, 208), Antler=(176, 146, 108), Hoof=(66, 52, 48), Boot=(96, 66, 48), Skin=(188, 150, 128), Gone=(46, 38, 46), **{'glow egg': (212, 122, 42), 'glow egg pale': (250, 194, 108), 'glow egg deep': (150, 70, 26)})
t = Thing('cave-cocoon', colors); pale = shade(R, ('Silk2', 'Silk3', 'Silk4')); grey = shade(R, ('Silk1', 'Silk2', 'Silk3')); fang = shade(R, ('Fang1', 'Fang2', 'Fang3'))
TIP = {-1: vec(-1.75, .15, 3.5), 1: vec(1.8, .1, 3.15)}
for s, tip in TIP.items():
    t.add('full/fangs', [tube([(s*2.35, .3, -.1), (s*2.42, .25, 1.0), (s*2.25, .2, 2.2), tip, tip+vec(-s*.2, 0, .35)], [.72, .52, .38, .24, .05], 'rock', 7, ragged=lambda i, k: R.uniform(.88, 1.12)).painted(fang), rock(1.1, .9, .7, ('Fang1', 'Fang2', 'Fang3'), 9).moved(s*2.75, -.35, .1), rock(.7, .7, .5, ('Fang1', 'Fang2', 'Fang3'), 9).moved(s*1.95, .75, .05)])
    # Silk is wound round the tips and runs down behind.
    t.add('full/wound', [tube([tip+vec(s*.06, 0, -.55+q*.17), tip+vec(s*.05, 0, -.46+q*.17)], [.40-.03*q]*2, 'Silk4' if q % 2 else 'Silk3', 9) for q in range(4)])
    t.add('full/stays', [tube([tip+vec(0, 0, -.15), vec(s*(2.9+q*.5), 1.5-q*.9, 1.2), vec(s*(3.35+q*.4), 2.0-q*1.6, -.02)], [.07, .055, .09], 'rock', 5).painted(pale) for q in (0, 1)])
rope = lambda u: TIP[-1].lerp(TIP[1], u)-vec(0, 0, 4*u*(1-u)*.42)
t.add('full/rope', [tube([rope(q/8) for q in range(9)], [.13, .10, .11, .09, .11, .09, .11, .10, .13], 'rock', 7).painted(pale)])


def hung(u, long, r, low, turn=0):
    """A wrapped body on the rope; its foot stays `low` metres over the floor."""
    p = rope(u); row = ((0, .10), (.10, .28), (.22, .52), (.36, .82), (.52, 1.), (.68, .98), (.82, .78), (.93, .50), (1, .16))
    top = low+long; at = lambda k: vec(p.x+math.sin(k*3)*.03, p.y-.02, top-long*k)
    s = [tube([p, at(0)], [.06, .07], 'Silk4', 6), tube([at(k) for k, _ in row], [r*w for _, w in row], 'rock', 10, ragged=lambda i, k: R.uniform(.93, 1.07)).painted(pale)]
    for k, w in ((.25, .60), (.38, .88), (.52, 1.02), (.66, 1.0), (.80, .82)):
        q = tube([(0, 0, -.04), (0, 0, .04)], [r*w*1.05]*2, 'Silk1', 10, turn=.3)
        s.append(q.turned(Matrix.Translation(at(k)) @ Matrix.Rotation(rad(R.uniform(-18, 18)), 4, 'X') @ Matrix.Rotation(rad(R.uniform(-14, 14)), 4, 'Y')))
    return s, at


s, at = hung(.24, 1.75, .46, .72); t.add('full/stag', s)
# Its antlers and two hooves stick out of the silk.
h = at(1)
t.add('full/antlers', [tube([h+vec(q*.10, -.05, .1), h+vec(q*.38, -.16, -.12), h+vec(q*.66, -.2, -.02), h+vec(q*.78, -.2, .28)], [.06, .055, .045, .015], 'Antler', 5) for q in (-1, 1)]+[tube([h+vec(q*.42, -.17, -.10), h+vec(q*.44, -.35, -.42)], [.045, .012], 'Antler', 5) for q in (-1, 1)]+[tube([h+vec(q*.66, -.2, -.02), h+vec(q*.95, -.3, -.12)], [.04, .012], 'Antler', 5) for q in (-1, 1)])
t.add('full/hooves', [tube([at(.12)+vec(q*.08, -.05, 0), at(.02)+vec(q*.30, -.18, .10), at(0)+vec(q*.36, -.2, .38)], [.07, .06, .075], 'Hoof', 6) for q in (-1, 1)])
s, at = hung(.56, 1.95, .40, .48); t.add('full/man', s)
t.add('full/arm', [tube([at(.62)+vec(.30, -.22, 0), at(.80)+vec(.46, -.34, 0), at(.99)+vec(.44, -.36, 0)], [.10, .08, .07], 'Skin', 6), lump(R, (.17, .14, .2), 8, 'Skin').moved(*(at(1.04)+vec(.44, -.36, 0)))])
t.add('full/boots', [lump(R, (.2, .42, .22), 9, 'Boot').moved(*(at(-.02)+vec(q*.13, -.14, .02))) for q in (-1, 1)])
s, at = hung(.84, 1.0, .29, 1.05); t.add('full/small', s)
# Torn silk hangs from the rope between them.
F = []
for a, b, d in ((.05, .16, .8), (.36, .46, 1.0), (.68, .76, .7), (.92, .98, .6)):
    p, q = rope(a), rope(b); m = p.lerp(q, .5)-vec(0, .1, d)
    for P in ([p, q, m],): F += [(P, 'Silk3'), ([x+vec(0, .02, 0) for x in reversed(P)], 'Silk1')]
cloth(t, 'full/torn', F)
# Nothing touches the floor under them but their shade.
# Two soft steps close to the color of the floor, for a black disc looks like a hole.
t.add('full/shade', [Solid.loft([ring(rope(u).x, 0, z, r*k, 14), ring(rope(u).x, 0, z+.008, r*k*.97, 14)], m, cap1=m) for u, r in ((.24, .42), (.56, .40), (.84, .26)) for k, z, m in ((1.25, .010, 'Dim1'), (.8, .020, 'Dim2'))])
t.add('full/eggs', [lump(R, (r*1.7, r*1.7, r*2.2), 16).painted(glowing(R)).moved(x, y, r*.8) for x, y, r in ((-2.15, -.75, .30), (-1.65, -.6, .20), (-2.65, -.95, .19), (2.2, -.7, .27), (1.75, -.85, .17), (-1.55, .7, .24), (1.6, .75, .21))])
t.save()
