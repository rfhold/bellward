"""Leaning headstone and loose earth at its foot."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "haunted-parts"))
from masonry import *

t = Thing('haunted-grave', colors)
outline = [(-.51,-.1),(.51,-.1),(.51,.93),(.32,1.01),(.24,1.21),
           (.06,1.29),(-.19,1.25),(-.33,1.08),(-.51,.99)]
slab = Solid.loft([[vec(x*k, y, z*k) for x,z in outline]
                   for k,y in [(1,.16),(1,-.13),(.93,-.19)]], 'Mist', cap1='Lime')
parts = [slab, tube([(0,-.17,.79),(0,-.23,.79)], [.2,.16], 'Flint', 8),
         tube([(0,-.22,.79),(0,-.25,.79)], [.102,.068], 'Chip', 6)]
t.add('full/slab', [s.turned(Matrix.Rotation(.1, 4, 'Y')) for s in parts])
soil = [stone(0,0,-.12,1.19,.52,.34,'Moss'),
        lump(R,(1.11,2.06,.25),17,'Soil').moved(0,-1.17,-.022)]
for i in range(10):
    soil.append(lump(R,(.32,.39,.17),7,'Clay').moved(R.uniform(-.34,.34),R.uniform(-1.91,-.42),.055))
t.add('full/earth', soil)
t.add('full/turf', H.tufts(R, [(-.65, -.1), (.68, .1), (.62, -1.3), (-.62, -1.8), (0, .4)])); t.add('full/moss', H.moss(R, [(.35, -.02, .98, .24), (-.3, -.2, .22, .3)]))
t.save()
