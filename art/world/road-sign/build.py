"""A signpost at a fork: three arms that point their ways."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "town-parts"))
from town import *

t = Thing('road-sign', colors)
S = shade(R, ('Dark', 'Stone', 'Lit'))
t.add('full/foot', [lump(R, (.5, .45, .42), 10).painted(S).moved(x, y, .1) for x, y in ((-.2, .05), (.24, .1), (.02, -.22))])
t.add('full/pole', [post(0, 0, 2.95, .1), Solid.loft([[vec(a*.15, b*.15, 2.95) for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1))], [vec(0, 0, 3.18)]], 'Red', cap0='Red')])


def arm(z, turn, long, m, side=1):
    """A board with a point, in front of the pole, to the right or to the left. Two strokes stand for the name."""
    outline = [(-.28, -.15), (long-.24, -.15), (long, 0), (long-.24, .15), (-.28, .15)]
    front, back = [vec(side*x, -.17, z+h) for x, h in outline], [vec(side*x, -.1, z+h) for x, h in outline]
    n = len(outline)
    faces = [tuple(range(n)), tuple(range(2*n-1, n-1, -1))] + [(k+n, (k+1) % n+n, (k+1) % n, k) for k in range(n)]
    ink = [Solid.box((w, .02, .05), 'Ink', (side*x, -.18, z-.02)) for x, w in ((.12, .3), (.48, .26))]
    board = Solid.mesh(front+back, faces if side > 0 else [f[::-1] for f in faces], m)
    return [s.turned(Matrix.Rotation(math.radians(turn), 4, 'Z')) for s in [board]+ink]


t.add('full/arms', arm(2.6, 46, 1.35, 'Plank')+arm(2.22, 36, 1.3, 'Cream', -1)+arm(1.84, -20, 1.25, 'Plank'))
t.save()
