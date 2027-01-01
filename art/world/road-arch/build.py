"""What is left of an old gate across a road that led somewhere else."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "road-parts"))
from road import *

t = Thing('road-arch', colors)
t.add('full/left', course(-2.35, -1.45, 0, lambda x: 3.2, .85, .46))
t.add('full/right', course(1.45, 2.35, 0, lambda x: 2.1 if x < 1.9 else 1.5, .85, .46))
arch = []
for i in range(5):
    a, b = math.pi-math.pi*i/9-.012, math.pi-math.pi*(i+1)/9+.012
    P = [vec(math.cos(q)*r, y, 2.75+math.sin(q)*r*.75) for y in (-.4, .4) for r, q in ((1.5, b), (2., b), (2., a), (1.5, a))]
    q = ('Lit', 'Stone', 'Dark')[i % 3]
    arch.append(Solid.mesh(P, [((0, 1, 2, 3), q), ((7, 6, 5, 4), q), ((1, 0, 4, 5), q), ((2, 1, 5, 6), tone(q, 1.15)), ((3, 2, 6, 7), q), ((0, 3, 7, 4), tone(q, .8))]))
t.add('full/arch', arch)
t.add('full/fallen', [Solid.box((.62, .7, .42), R.choice(('Stone', 'Lit', 'Dark')), (0, 0, -.1)).turned(Matrix.Rotation(a, 4, 'Z') @ Matrix.Rotation(.16, 4, 'X')).moved(x, y, 0) for x, y, a in ((.9, -.75, .5), (.2, .35, 1.3), (1.5, -1.05, 2.2), (-.75, -.6, .2))])
t.add('full/ivy', ivy(R, -1.95, -.45, .05, .85, 3., n=60)+ivy(R, 1.95, -.45, .05, .8, 1.5, n=30)+moss(R, [(-1.9, 0, 3.16, .5), (1.65, .1, 2.1, .4), (2.15, 0, 1.5, .36), (.2, .3, .3, .3)])+tufts(R, [(-2.4, .3), (1.5, .5), (.6, -.9), (2.4, .2), (-1.6, .5)])+tuft(-1.3, -.75, .4)+tuft(2.5, -.4, .36))
t.save()
