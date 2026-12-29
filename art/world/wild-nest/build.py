"""A mound of reeds and mud with leathery eggs."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'wild-parts'))
from wild import *

t = Thing('wild-nest', colors)
mud = [Solid.loft([[vec(math.cos(a)*r*R.uniform(.93, 1.07), math.sin(a)*r*.88, z+R.uniform(-.02, .02)) for a in [k*math.tau/12 for k in range(12)]]
                   for z, r in ((-.14, 1.55), (.2, 1.28), (.46, .92), (.52, .74), (.36, .5))], lambda i, k: ('Wet', 'Reed', 'Reed', 'Wet')[i] if k % 3 else 'Soil', cap1='Soil')]
reeds = []
for i in range(26):
    a = i*.2417*2 + R.uniform(-.1, .1)
    r = R.uniform(.75, 1.4)
    z = .5 - (r-.7)*.55
    d = ring(a + R.choice((1.2, -1.2)), R.uniform(.35, .6))
    p = ring(a, r, max(.05, z)+.05)
    reeds.append(tube([p - d, p + vec(0, 0, .06), p + d], [.028, .034, .012], 'Reed' if i % 3 else 'Old', 4))
eggs = [lump(R, (.24, .2, .29), 14, 'rock').painted(shade(R, ('Old', 'Bone', 'Bone'))).turned(Matrix.Rotation(R.uniform(-.6, .6), 4, 'X')).moved(x, y, .5)
        for x, y in ((-.2, .1), (.1, .22), (.16, -.12), (-.13, -.2), (.38, .08))]
t.add('full/mound', mud)
t.add('full/reeds', reeds)
t.add('full/eggs', eggs)
t.save()
