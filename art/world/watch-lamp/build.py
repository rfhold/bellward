"""A lantern on a stone post beside the dark trail."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'watch-parts'))
from watch import *

t = Thing('watch-lamp', colors)
t.add('full/post', [stone(0, 0, -.12, .78, .78, .4, 'Moss')]+[stone(0, 0, .27+.36*i, .5-.02*i, .5-.02*i, .35) for i in range(4)]+[stone(0, 0, 1.7, .68, .68, .14, 'Lime')])
t.add('full/lantern', lantern(0, 0, 1.83, 1.05))
t.add('full/ivy', list(ivy(.1, -.29, 1.3, 4)))
t.add('full/turf', H.tufts(R, [(-.45, .1), (.42, -.25), (.1, .48)])); 
t.save()
