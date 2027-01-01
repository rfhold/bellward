"""Pierced wheel cross."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "haunted-parts"))
from masonry import *

t = Thing('haunted-monument', colors)
parts = [stone(0, 0, -.15, 1.87, 1.52, .51, 'Flint'),
         stone(0, 0, .36, 1.55, 1.21, .33, 'Moss'),
         stone(0, 0, .69, 1.21, .96, .65),
         stone(0, 0, 1.34, 1.39, 1.09, .23, 'Lime'),
         stone(0, 0, 1.57, .45, .43, 2.75, 'Mist'),
         stone(0, 0, 3.07, 2.13, .45, .4, 'Mist')]
parts.extend(arch(0, 0, 3.27, .6, .18, .6, .29, 8))
parts.extend(a.turned(Matrix.Rotation(math.pi, 4, 'X')).moved(0, 0, 6.54)
             for a in arch(0, 0, 3.27, .6, .18, .6, .29, 8))
parts.append(tube([(0, -.21, 3.27), (0, -.32, 3.27)], [.29,.24], 'Bronze', 8))
parts.append(tube([(0, -.3, 3.27), (0, -.39, 3.27)], [.19,.086], 'Gold', 8))
t.add('full/cross', parts)
t.add('full/turf', H.tufts(R, [(-.95, -.7), (.95, -.4), (.4, .85), (-1., .4)])); t.add('full/moss', H.moss(R, [(.6, -.3, 1.6, .4), (-.7, .3, .72, .4), (.8, 0, 3.5, .3)]))
t.save()
