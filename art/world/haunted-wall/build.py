"""Remnant of the churchyard boundary."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "haunted-parts"))
from masonry import *

t = Thing('haunted-wall', colors)
blocks = []
for i, n in enumerate([4,3,3,2,1]):
    for j in range(n):
        blocks.append(stone(-2.3+1.15*i,0,-.13+.39*j,1.15,.66,.39,'Moss' if j == n-1 else None))
blocks.append(stone(-2.3,0,1.43,1.23,.81,.18,'Lime'))
blocks.extend(ivy(-2.32,-.39,1.56,8))
t.add('full/wall', blocks)
t.add('full/turf', H.tufts(R, [(-2.6, -.5), (-1.2, -.45), (.4, -.45), (1.8, -.45), (2.6, .2), (-.4, .45)])); 
t.save()
