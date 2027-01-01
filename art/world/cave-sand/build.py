"""Sand of the desert runs through the roof on a heap that has half buried a broken obelisk."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'cave-parts'))
from cave import *

colors = dict(colors, D0=(112, 82, 50), D1=(142, 108, 66), D2=(168, 132, 84), D3=(196, 160, 108), S0=(120, 92, 66), S1=(158, 122, 84), S2=(196, 158, 110), Gold=(236, 186, 84), Blue=(44, 88, 138), Red=(160, 64, 48))
t = Thing('cave-sand', colors); dune = lit('D0', 'D1', 'D2', 'D3', rough=.1); st = lit('S0', 'S1', 'S2')
rim = lambda a, r, z=0.: vec(math.cos(a)*r, math.sin(a)*r, z)
t.add('full/heap', [Solid.loft([[rim(math.tau*k/16+j*.12, r*(1+.09*math.sin(k*2.1+j)+R.uniform(-.03, .03)), z) for k in range(16)] for j, (r, z) in enumerate(((3.2, -.08), (2.8, .12), (2.1, .55), (1.3, 1.2), (.6, 1.75), (.2, 1.95)))], 'rock', cap1='D3').painted(dune)])
# The stream from above is drawn by the game, for it moves. Here it only strikes a mound.
t.add('full/mound', [Solid.loft([ring(0, 0, 1.55, .95, 14), ring(0, 0, 1.95, .62, 14), ring(0, 0, 2.12, .25, 14)], 'rock', cap1='D3').painted(shade(R, ('D2', 'D3', 'D3')))])
# The obelisk: its foot stands, its top lies before it with the golden point.
sq = lambda c, w, m: [m @ vec(c[0]+x*w, c[1]+y*w, c[2]) for x, y in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
foot = Matrix.Translation((1.75, .55, -.1)) @ Matrix.Rotation(rad(11), 4, 'Y'); top = Matrix.Translation((-.6, -2.3, .50)) @ Matrix.Rotation(rad(28), 4, 'Z') @ Matrix.Rotation(rad(84), 4, 'Y')
t.add('full/foot', [Solid.loft([sq((0, 0, 0), .62, foot), sq((0, 0, 2.6), .52, foot), [foot @ vec(x*.50, y*.50, z) for x, y, z in ((-1, -1, 3.1), (1, -1, 2.75), (1, 1, 3.3), (-1, 1, 3.6))]], 'rock', cap0='rock', cap1='rock').painted(st)])
t.add('full/top', [Solid.loft([sq((0, 0, -1.5), .50, top), sq((0, 0, 1.2), .40, top)], 'rock', cap0='rock', cap1='rock').painted(st), Solid.loft([sq((0, 0, 1.2), .41, top), sq((0, 0, 1.95), .03, top)], 'Gold', cap0='Gold', cap1='Gold')])
for m, zs, w in ((foot, (.7, 1.15, 1.6, 2.05, 2.5), .57), (top, (-1.1, -.65, -.2, .25, .7), .465)):
    for k, z in enumerate(zs):
        for q in range(4):
            r = m @ Matrix.Rotation(q*math.pi/2, 4, 'Z'); t.add('full/signs', [Solid.box(((.34, .16, .26)[k % 3], .06, (.20, .28, .12)[k % 3]), ('Blue', 'Red', 'S0')[(k+q) % 3], ((-.1, .12, 0)[k % 3], -(w-.02*k), z)).turned(r)])
t.save()
