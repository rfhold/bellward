"""Somebody came this far: a tall shield, half melted, a lance snapped off beside it, a helm, and the
stone behind still pale where the shield kept the fire away."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'road-parts'))
from road import *

colors = dict(colors, Bone=(246, 216, 160), Old=(212, 172, 118), Char=(46, 34, 36), Slag=(92, 70, 64), Skin=(140, 44, 38), Faded=(178, 78, 52), Rim=(148, 122, 98), Rust=(150, 82, 48))
t = Thing('waste-fallen', colors)

# The shield stands in the ash and leans back. Its outline goes round from the foot; the top right is gone.
edge = [(0, -.35), (.55, .15), (.86, .95), (.9, 1.75), (.62, 1.9), (.4, 1.62), (.12, 2.1), (-.2, 2.62), (-.62, 2.55), (-.9, 2.3), (-.86, .95), (-.55, .15)]
lean = Matrix.Rotation(-.34, 4, 'X')
def plate(size, y0, y1, m, face):
    mid = vec(0, 0, 1.15)
    at = lambda x, z, y: vec(x*size, y + .16*(x*size)**2, mid.z+(z-mid.z)*size)
    return Solid.loft([[at(x, z, y0) for x, z in edge], [at(x, z, y1) for x, z in edge]], m, cap0=face, cap1=m)
t.add('full/shield', [plate(1., -.05, .09, 'Rim', 'Rim').turned(lean)])
t.add('full/field', [plate(.84, -.11, -.04, 'Skin', 'Skin').turned(lean)])
t.add('full/boss', [lump(R, (.52, .36, .52), 12, 'Rim').moved(-.1, -.14, 1.2).turned(lean)])
t.add('full/bar', [Solid.box((.16, .06, 1.7), 'Faded', (-.5, -.02, .35)).turned(lean)])
# Metal that ran down and set.
t.add('full/slag', [lump(R, (1.1, .7, .3), 11, 'Slag').moved(.75, -.35, .04), lump(R, (.5, .4, .22), 9, 'Slag').moved(1.35, -.75, .03)])
# The lance: its butt stuck in the ground, the rest beside it.
t.add('full/lance', [tube([(-1.5, .35, -.3), (-1.72, .42, 1.5), (-1.78, .44, 2.05)], [.075, .07, .03], 'Oak', 6), tube([(-2.5, -.9, .08), (.3, -1.35, .1)], [.07, .065], 'Oak', 6)])
t.add('full/point', [Solid.loft([[vec(.3, -1.45, .1), vec(.32, -1.35, .17), vec(.34, -1.25, .1), vec(.32, -1.35, .03)], [vec(.98, -1.46, .1)]], 'Bright')])
t.add('full/helm', [lump(R, (.52, .6, .56), 14, 'Rim').moved(-.75, -.95, .2)])
t.add('full/slit', [Solid.box((.36, .1, .09), 'Char', (-.75, -1.24, .2))])
t.add('full/crest', [Solid.box((.08, .5, .16), 'Skin', (-.75, -.92, .45))])
t.save()
