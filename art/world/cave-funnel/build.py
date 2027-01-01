"""The queen of the spiders lives here: a great funnel of silk at the back wall of her hall, pulled open by ropes, with her eggs in its mouth."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'cave-parts'))
from cave import *

colors = dict(colors, Silk1=(92, 80, 92), Silk2=(128, 114, 124), Silk3=(164, 150, 156), Silk4=(198, 186, 186), Silk5=(222, 212, 206), Throat=(30, 22, 30), Skin=(116, 98, 100),
              **{'glow egg': (212, 122, 42), 'glow egg pale': (250, 194, 108), 'glow egg deep': (150, 70, 26)})
t = Thing('cave-funnel', colors)
# Where ropes pull the mouth out into points: degrees from the right over the top, and how far.
PULL = [(8, .30), (38, .22), (66, .34), (98, .26), (126, .36), (152, .22), (178, .32), (212, .30), (236, .46), (264, .34), (292, .52), (328, .34)]
#        middle y, z   half wide, high   lean back
ROWS = [(5.0, 1.10, .75, .70, .10), (4.2, 1.20, 1.0, .95, .2), (3.3, 1.35, 1.45, 1.3, .35), (2.3, 1.60, 2.1, 1.75, .5), (1.3, 1.85, 3.0, 2.3, .65), (.4, 2.05, 4.0, 2.8, .8), (-.3, 2.2, 4.9, 3.15, .9)]
N = 48


def pull(a):
    """1 between ropes, more at a rope: an edge that hangs in bows."""
    best = 0
    for b, k in PULL:
        d = abs((a-b+180) % 360-180)
        best = max(best, k*max(0, 1-d/17)**1.7)
    return best


def at(i, row, out=0.):
    a = 360*i/N; s = math.sin(rad(a)); c = math.cos(rad(a))
    y, z, w, h, lean = ROWS[row]
    k = 1+pull(a)*(max(0, row-2)/4)**2.2
    fold = 1+(.035 if i % 2 else -.03)*min(1, row/3)
    w, h = (w*k*fold+out), (h*k*fold+out)
    up = h*s
    q = vec(c*w, y+up*lean, z+up)
    if q.z < .05+.03*(6-row):
        q.z = .05+.03*(6-row)-out*.4
    return q


tone = {0: ('Throat', 'Throat'), 1: ('Throat', 'Silk1'), 2: ('Silk1', 'Silk1'), 3: ('Silk1', 'Silk2'), 4: ('Silk2', 'Silk3'), 5: ('Silk3', 'Silk4')}
inner, outer, lip = [], [], []
TORN = {(6, 5), (6, 4), (7, 5), (15, 5), (19, 4), (19, 5), (20, 5), (22, 3), (1, 5), (45, 5), (46, 5), (46, 4), (27, 5)}
for r in range(6):
    for i in range(N):
        # Broad dusty lengths of silk, and holes where it tore.
        dust = math.sin(i*.9+r*.7)+math.sin(i*2.3-r*1.1)*.7+R.uniform(-.7, .7); m = tone[r][dust > .1]
        if dust > 1.15 and r > 1: m = {'Silk1': 'Silk2', 'Silk2': 'Silk3', 'Silk3': 'Silk4', 'Silk4': 'Silk5'}.get(m, m)
        if (i, r) in TORN: continue
        inner.append(([at(i, r), at(i, r+1), at(i+1, r+1), at(i+1, r)], m))
        # Dust lies on its back.
        outer.append(([at(i, r, .12), at(i+1, r, .12), at(i+1, r+1, .12), at(i, r+1, .12)], ('Silk2', 'Silk1')[dust > 0] if r < 4 else ('Silk3', 'Silk2')[dust > 0]))
for i in range(N): lip.append(([at(i, 6), at(i, 6, .12), at(i+1, 6, .12), at(i+1, 6)], 'Silk5'))
cloth(t, 'full/inside', inner); cloth(t, 'full/back', outer); cloth(t, 'full/lip', lip)
# The ropes go on from the points of the mouth into the rock, or lie on the floor.
END = {8: (10.4, .8, .7), 38: (9.6, 4.6, .8), 66: (6.8, 8.6, .9), 98: (-1.2, 10.2, .9), 126: (-6.6, 9.0, .9), 152: (-9.6, 5.4, .8), 178: (-10.4, 1.2, .7)}
pale = shade(R, ('Silk3', 'Silk4', 'Silk5')); grey = shade(R, ('Silk1', 'Silk2', 'Silk3'))
for a, k in PULL:
    p = at(round(a*N/360), 6, .05)
    if a in END:
        q = vec(*END[a]); sag = .45
        path = [p.lerp(q, u)-UP*sag*4*u*(1-u) for u in (0, .15, .35, .55, .78, 1)]
        t.add('full/ropes', [tube([p.lerp(vec(0, 1, 2), .12)]+path, [.10, .22, .17, .13, .12, .12, .16], 'rock', 6).painted(pale)])
        for n in range(3):
            q2 = q+vec(R.uniform(-1.3, 1.3), R.uniform(-.9, .9), R.uniform(-.1, .1)); f = .10+.12*n
            t.add('full/ropes', [tube([path[1].lerp(path[3], f*2), path[3].lerp(q2, .5)-UP*.35, q2], [.07, .05, .07], 'rock', 5).painted(grey)])
# Thick cords inside, from the rim down the throat.
for a in (50, 84, 112, 140, 200, 250, 278, 340):
    i = round(a*N/360); t.add('full/cords', [tube([at(i, r).lerp(vec(0, ROWS[r][0], ROWS[r][1]), .04) for r in (6, 5, 4, 3, 2)], [.09, .08, .07, .06, .05], 'rock', 5).painted(pale)])


def egg(x, y, r, z=0., glow=True):
    return lump(R, (r*1.7, r*1.7, r*2.25), 18).painted(glowing(R) if glow else shade(R, ('Silk3', 'Silk4', 'Silk5'))).moved(x, y, z+r*.72)


# Eggs of several sizes: a great heap in the mouth, a smaller one beside it, and single ones.
heap = [(-1.0, 1.9, .78, .1), (.45, 2.2, .86, .1), (1.75, 1.6, .62, .1), (-2.2, 1.35, .56, .1), (-.35, 1.05, .60, .1), (.95, .85, .50, .1), (-1.35, .55, .42, .05), (2.45, .65, .40, .05), (-.25, 2.3, .55, 1.15), (.15, .15, .34, 0),
        (-2.95, .4, .34, 0), (1.75, .05, .30, 0), (-2.05, -.35, .26, 0), (.85, -.55, .24, 0), (-.75, -.45, .28, 0)]
t.add('full/eggs', [egg(x, y, r, z) for x, y, r, z in heap])
t.add('full/bed', [lump(R, (6.6, 3.4, .7), 17).painted(shade(R, ('Silk2', 'Silk2', 'Silk3'))).moved(-.2, 1.9, .05)])
t.add('full/shells', [egg(x, y, r, z, False) for x, y, r, z in ((3.35, .55, .42, 0), (3.75, -.15, .28, 0), (-3.7, .35, .36, 0), (3.0, -.35, .22, 0))])


def cocoon(x, y, z, h, r, lie=None):
    s = tube([(x, y, z), (x+.05, y, z+h*.22), (x-.03, y, z+h*.62), (x, y, z+h*.88), (x, y, z+h)], [r*.35, r*.95, r, r*.6, r*.25], 'rock', 8).painted(pale)
    bands = [tube([(x-.02, y, z+h*f-.05), (x+.02, y, z+h*f+.05)], [r*1.08, r*1.08], 'Silk2', 8) for f in (.3, .52, .72)]
    return [s]+bands


# What she caught hangs from the upper lip, dark before the light.
for x, y, z, h, r, top in ((-2.35, 1.15, 1.75, 1.7, .40, 4.15), (2.55, 1.3, 1.45, 2.0, .46, 4.0), (1.25, 1.75, 2.75, 1.35, .32, 4.7)):
    t.add('full/caught', cocoon(x, y, z, h, r)+[tube([(x, y, z+h-.08), (x, y+.1, top)], [.07, .09], 'Silk4', 5)])
t.save()
