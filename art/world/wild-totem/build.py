"""A goblin marker: carved faces, a skull and rags."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'wild-parts'))
from wild import *

t = Thing('wild-totem', colors)
pole = [tube([(0, 0, -.2), (.03, 0, 1.4), (-.04, 0, 3.0)], [.2, .17, .13], 'Bark', 8, cap='Sap'),
        limb((-.95, -.02, 2.42), (.92, .02, 2.56), .08)]
face = []
for z, m, w in ((.62, 'Rust', .56), (1.34, 'Woad', .5)):
    face.append(Solid.loft([[vec(x*w*f, y*w*f, z+h) for x, y in ((-.5, -.42), (0, -.56), (.5, -.42), (.5, .4), (-.5, .4))]
                            for h, f in ((0, .82), (.14, 1), (.42, 1.04), (.52, .8))], m, cap1='Ochre'))
    for s in (-1, 1):
        face.append(Solid.box((.1, .06, .09), 'Bone', (s*.12, -w*.545, z+.3)))
    for i in range(4):
        x = -.13 + i*.087
        face.append(Solid.loft([[vec(x-.03, -w*.53, z+.2), vec(x+.03, -w*.53, z+.2), vec(x, -w*.62, z+.18)], [vec(x, -w*.56, z+.08)]], 'Bone'))
rags = []
for x, m, h in ((-.82, 'Rust', .8), (-.5, 'Ochre', .55), (.46, 'Rust', .62), (.78, 'Hide', .86)):
    z = 2.44 + x*.07
    rags.append(Solid.loft([[vec(x+u, y+k, z-d) for u, k in ((-w, -.02), (w, -.02), (w, .02), (-w, .02))]
                            for d, w, y in ((.04, .11, -.1), (h*.55, .1, -.15), (h, .03, -.09))], m))
t.add('full/pole', pole)
t.add('full/face', face)
t.add('full/rags', rags)
t.add('full/skull', skull((-.04, -.04, 3.14), 1.05, 0, .26))
t.save()
