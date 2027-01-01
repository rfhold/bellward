"""A round bread oven of stone. Its mouth glows, and the bread goes in over the ledge before it."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'isle-parts'))
from isle import *

t = Thing('isle-oven', colors); S = []
for i in range(9):
    a = (i+.5)*math.tau/9
    S.append(Solid.box((.80, .42, .62), 'rock').turned(Matrix.Rotation(a+math.pi/2+R.uniform(-.06, .06), 4, 'Z')).painted(pale).moved(math.cos(a)*.86, math.sin(a)*.80+.08, .22+R.uniform(-.02, .02)))
S.append(Solid.loft([ring(0, .08, -.1, .95, 12), ring(0, .08, .50, .95, 12)], 'P1', cap1='P2'))
D = [(1.04, .48), (1.06, .74), (.98, 1.04), (.78, 1.34), (.46, 1.56), (.16, 1.64)]
for j in range(len(D)-1):
    (r, z), (s, w) = D[j], D[j+1]
    S.append(Solid.loft([ring(0, .1, z, r*R.uniform(.985, 1.015), 12, j*.5), ring(0, .1, w-.02, s*1.03, 12, j*.5)], 'rock', cap1='rock').painted(pale))
t.add('full/dome', S)
A = [Solid.box((1.5, .55, .16), 'P3', (0, -.86, .44)), Solid.box((1.24, .4, .36), 'rock', (0, -.84, .18)).painted(pale)]
n = 7
for i in range(n):
    a = math.pi*(i+.5)/n
    A.append(Solid.box((.24, .5, .23), 'rock').turned(Matrix.Rotation(-(a-math.pi/2), 4, 'Y')).painted(pale).moved(math.cos(a)*.52, -.86, .72+math.sin(a)*.48))
for s in (-1, 1): A.append(Solid.box((.22, .5, .24), 'rock', (s*.52, -.86, .62)).painted(pale))
t.add('full/mouth', A)
arch = lambda k, y: [vec(math.cos(math.pi*i/8)*.42*k, y, .72+math.sin(math.pi*i/8)*.38*k) for i in range(9)]+[vec(-.42*k, y, .53), vec(.42*k, y, .53)]
t.add('full/fire', [Solid.loft([arch(1., -.90), arch(1., -.80)], 'glow deep', cap0='glow deep'), Solid.loft([arch(.66, -.95), arch(.72, -.89)], 'glow lamp', cap0='glow lamp')]+[Solid.box((.5, .1, .1), 'Deep', (x, -.98, z)).turned(Matrix.Rotation(a, 4, 'Z')) for x, z, a in ((-.05, .57, .15), (.08, .65, -.2))])
F = [Solid.box((.40, .40, .62), 'rock').painted(pale).moved(.12, .55, 1.62), Solid.box((.52, .52, .12), 'P3', (.12, .55, 1.98)), Solid.box((.24, .24, .06), 'Deep', (.12, .55, 2.05))]
t.add('full/flue', F)
W = [tube([(1.12+x, -.42+R.uniform(-.03, .03), z), (1.12+x, .38+R.uniform(-.03, .03), z)], [.085, .085], R.choice(['Bark1', 'Bark2']), 6) for x, z in ((.1, .09), (.29, .09), (.48, .09), (.2, .25), (.39, .25), (.3, .41))]
t.add('full/wood', W)
t.add('full/green', [lump(R, (.9, .5, .16), 10).painted(turf).moved(-.25, .5, 1.36)]+[p for x, y in ((-1.1, -.5), (-.9, .85), (.95, .95)) for p in tuft(x, y, 0, .8)])
t.save()
