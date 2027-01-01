"""The idol of the goblins: three carved faces on a trunk, with horns, teeth and paint, and torches before it."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'cave-parts'))
from cave import *

colors = dict(colors, T0=(74, 50, 36), T1=(108, 74, 48), T2=(146, 104, 66), T3=(180, 136, 88), Bone=(222, 208, 176), Bone2=(184, 164, 130), Paint=(178, 58, 44), Lime=(150, 178, 70), Dark=(34, 26, 28), Rope=(170, 140, 96), Hide=(126, 88, 60))
t = Thing('goblin-totem', colors); wood = lit('T0', 'T1', 'T2', 'T3')
trunk = lambda z, r, n=10: [vec(math.cos(a)*r, math.sin(a)*r*.94, z) for a in [(q+.5)*math.tau/n for q in range(n)]]
t.add('full/trunk', [Solid.loft([trunk(z, r) for z, r in ((-.1, .88), (.3, .74), (1.35, .72), (1.45, .82), (2.6, .80), (2.72, .92), (4.0, .84), (4.3, .60), (4.55, .25))], 'rock', cap0='rock', cap1='rock').painted(wood)])
# Faces look to both sides, so that it is known from anywhere.
def face(z, k, paint, m):
    P = lambda v: m @ vec(*v)
    out = []
    for s in (-1, 1):
        out += [Solid.box((.34*k, .22, .30*k), 'Dark', (s*.30*k, -.80, z+.62*k)), Solid.box((.13*k, .1, .14*k), 'glow fire', (s*.27*k, -.94, z+.68*k)), beam((s*.08*k, -.86, z+.92*k), (s*.62*k, -.80, z+1.10*k), .20, .22, paint), beam((s*.62*k, -.62, z+.35*k), (s*.88*k, -.42, z+.80*k), .10, .30, 'T3')]
    out += [beam((0, -.84, z+.85*k), (0, -1.08, z+.40*k), .24*k, .24, 'T3'), Solid.box((.98*k, .22, .30*k), 'Dark', (0, -.78, z+.03*k))]
    out += [Solid.loft([[vec(x*k+w*.09*k, -.92+y*.05, z+.31*k) for w, y in ((-1, -1), (1, -1), (1, 1), (-1, 1))], [vec(x*k+w*.01, -.92+y*.01, z+.31*k-h*k) for w, y in ((-1, -1), (1, -1), (1, 1), (-1, 1))]], 'Bone', cap0='Bone', cap1='Bone') for x, h in ((-.38, .20), (-.13, .15), (.13, .15), (.38, .20))]+[beam((s*.34*k, -.93, z+.05*k), (s*.40*k, -1.02, z+.42*k), .10*k, .10, 'Bone') for s in (-1, 1)]
    return [o.turned(m) for o in out]
for i in range(2):
    turn = Matrix.Rotation(math.pi*i, 4, 'Z')
    t.add('full/faces', face(.28, .95, 'Lime', turn @ Matrix.Rotation(rad(90), 4, 'Z'))+face(1.50, 1.0, 'Lime', turn)+face(2.85, 1.15, 'Paint', turn))
# Great horns, feathers and a rope with skulls.
for s in (-1, 1):
    t.add('full/horns', [gnarl([(s*.6, 0, 3.75), (s*1.35, 0, 3.85), (s*1.95, 0, 4.4), (s*2.05, 0, 5.15), (s*1.75, 0, 5.6)], [.28, .25, .19, .11, .02], lit('Bone2', 'Bone', 'Bone'), 8, 1, 0, 0, 3, .03)])
    t.add('full/arms', [beam((s*.6, 0, 2.62), (s*1.75, 0, 2.9), .24, .24, 'T1')]+[beam((s*(.95+.26*k), 0, 2.72+.05*k), (s*(.95+.26*k), .02, 2.05-.12*(k % 2)), .05, .20, ('Paint', 'Hide', 'Lime')[k]) for k in range(3)]+[lump(R, (.30, .34, .34), 8).painted(lit('Bone2', 'Bone')).moved(s*1.72, 0, 2.38)])
    t.add('full/torch', [beam((s*1.55, -1.15, -.05), (s*1.45, -1.05, 1.65), .12, .12, 'T0'), Solid.loft([ring(s*1.45, -1.05, z, r, 7) for z, r in ((1.55, .10), (1.75, .20), (1.85, .20))], 'Rope', cap0='Rope', cap1='Dark')]+[Solid.loft([ring(s*1.45+x, -1.05, 1.84, r, 6), ring(s*1.45+x, -1.05, 1.84+h*.4, r*1.1, 6), ring(s*1.45, -1.05, 1.84+h, .01, 6)], 'glow fire', cap0='glow fire') for x, r, h in ((0, .15, .6), (.09, .10, .36))])
t.add('full/feathers', [beam((math.cos(a)*.42, .1, 4.3), (math.cos(a)*1.0, .15, 4.35+math.sin(a)*1.0), .20, .05, ('Paint', 'Lime', 'Paint')[k % 3]) for k, a in enumerate([rad(q) for q in (50, 70, 90, 110, 130)])])
t.add('full/heap', [rock(.7, .6, .4, ('Flint', 'Rock', 'Ledge'), 8).moved(math.cos(a)*1.0, math.sin(a)*.95, -.08) for a in (.6, 1.7, 2.6, 3.6, 5.6)]+[lump(R, (.32, .36, .32), 8).painted(lit('Bone2', 'Bone')).moved(x, -1.15, 0) for x in (-.5, .1, .55)])
t.save()
