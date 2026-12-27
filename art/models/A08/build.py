"""A08 frost maul: a rough boulder on a pine trunk, old blue ice grown through its crack. Units are mm."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / '_groups/staves'))
from rare_maul import *
PALETTE.update({
    'Rock': ((122, 120, 116), .93), 'Rock light': ((146, 143, 136), .92), 'Rock shade': ((98, 96, 95), .94), 'Rock dark': ((76, 75, 77), .95),
    'Ice': ((130, 148, 156), .7), 'Ice light': ((164, 177, 179), .68), 'Ice shade': ((102, 121, 133), .72), 'Ice deep': ((80, 98, 112), .75),
    'Pine': ((114, 94, 76), .9), 'Pine light': ((134, 112, 91), .9), 'Pine shade': ((90, 73, 60), .92), 'Pine dark': ((66, 53, 45), .95),
    'Hide': ((96, 84, 74), .93), 'Hide dark': ((66, 56, 50), .95), 'Hide light': ((118, 104, 92), .93), 'Hide seam': ((48, 41, 38), .95)})
it = Item('A08', 0, 0, .001); H = -790
C = [(-3, 0, 440, 24), (2, 0, 390, 22), (0, 0, 280, 20), (0, 0, 150, 19), (0, 0, 0, 19), (0, 0, -140, 20), (-4, 0, -300, 22), (-6, 2, -440, 25), (-2, 0, -560, 29), (0, 0, -660, 34), (0, 0, H, 36), (0, 0, H - 150, 38), (3, 0, H - 178, 33)]
R = tube_rings(C, 8, -.4, (1, .95, 1.05, 1, .97, 1.04, .98, 1))
it.loft('Haft', R, [('Pine', 'Pine', 'Pine light', 'Pine', 'Pine shade', 'Pine shade', 'Pine', 'Pine light')] * (len(R) - 1), 'Pine dark', 'Pine light')
it.prism('Wedge', 3, [(H - 160, 25, 6), (H - 202, 27, 9)], 2, ['Pine dark'], 'Pine dark', 'Pine shade')

def rock(name, pts, hues, seed, soft=()):
    """Facets take their shade by the way they face, with a few exceptions."""
    V, F = hull(pts); g = random.Random(seed); lit, mid, dim, dark = hues; out = []
    for f, n in F:
        k = -n.z * .7 - n.y * .25 - n.x * .3 + g.uniform(-.28, .28)
        out.append((f, lit if k > .55 else mid if k > -.1 else dim if k > -.6 else dark))
    it.part(name, V, out); return V, [f for f, m in out]
ROCK, ICE = ('Rock light', 'Rock', 'Rock shade', 'Rock dark'), ('Ice light', 'Ice', 'Ice shade', 'Ice deep')
def block(x0, x1, hy, hz, seed, n=5, lean=0):
    """Corner points of a rough block: faces at both ends, a fuller belly between."""
    g = random.Random(seed); P = []
    for i in range(n):
        u = i / (n - 1); x = x0 + (x1 - x0) * u; f = .80 + .20 * math.sin(math.pi * min(max(u, .06), .94))
        for a, b in ((-1, -.55), (-.55, -1), (.6, -1), (1, -.5), (1, .6), (.5, 1), (-.6, 1), (-1, .5)):
            P.append((x + g.uniform(-14, 14), a * hy * f * g.uniform(.88, 1.04), H + lean * (u - .5) + b * hz * f * g.uniform(.88, 1.04)))
    return P
big = rock('Stone', block(-214, 66, 112, 124, 5, lean=-10), ROCK, 2)
small = rock('Stone end', block(98, 206, 98, 104, 8, 4, lean=16), ROCK, 3)
# the ice fills the crack between both stones and stands out of it
rock('Ice vein', block(18, 138, 106, 118, 21, 4), ICE, 5)
def shard(name, foot, tip, r, seed, sides=5):
    """Blunt crystal: a prism that leans, cut slantwise at its end."""
    a, b = Vector(foot), Vector(tip); d = (b - a).normalized(); u = d.cross(Vector((0, 1, 0))).normalized(); w = d.cross(u); g = random.Random(seed); P = []
    for t, k in ((0, 1), (.66, .84), (1, .46)):
        for i in range(sides):
            q = 2 * math.pi * i / sides + .4; P.append(a.lerp(b, t) + (u * math.cos(q) + w * math.sin(q)) * r * k * g.uniform(.86, 1.08) + d * (g.uniform(-12, 12) if t else 0))
    rock(name, [tuple(p) for p in P], ICE, seed)
shard('Ice top', (92, -8, H - 70), (122, -24, H - 196), 50, 31)
shard('Ice top small', (58, 34, H - 70), (46, 54, H - 148), 36, 32)
shard('Ice front', (84, -64, H + 34), (100, -128, H + 48), 46, 33)
shard('Ice low', (74, 10, H + 74), (80, 12, H + 146), 34, 34)
T = tree(*big)
band(it, 'Strap', T, (0, 0, H), (1, 0, 0), (0, 0, -1), -122, -70, ('Hide', 'Hide light'), n=14, thick=11, slant=14, edge='Hide dark')
it.lathe('Neck binding', [(H + 104, 46, 'Hide'), (H + 134, 46, 'Hide seam', None, 5), (H + 137, 41, 'Hide light', None, 5), (H + 141, 44, 'Hide', None, 5), (H + 166, 41, 'Hide seam', None, -5), (H + 169, 36, 'Hide', None, -5), (H + 173, 39, 'Hide light', None, -5), (H + 198, 34, 'Hide dark'), (H + 202, 28, 'Hide dark')], 8, cap='Hide dark')
it.lathe('Grip', wrap(-118, 256, 25, [-74, -24, 28, 78, 126, 172, 214], ('Hide', 'Hide seam', 'Hide light'), 7, 3, 9), 8, cap='Hide dark')
it.save()
