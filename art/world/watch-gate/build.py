"""An arch with two lanterns. The way through is 3 m wide."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'watch-parts'))
from watch import *

t = Thing('watch-gate', colors)
for s in (-1, 1):
    t.add('full/pier', rows(s*2.15-.62, s*2.15+.62, -.12, 2.7, deep=1.1, long=.8)+[stone(s*2.15, 0, 2.68, 1.45, 1.3, .22, 'Lime')])
    t.add('full/side', rows(min(s*2.77, s*3.05), max(s*2.77, s*3.05), -.12, 1.3))
t.add('full/arch', list(arch(0, 0, 2.86, 1.52, .5, 1.1, .8, 11)))
t.add('full/lanterns', lantern(-2.15, 0, 2.9, 1.25)+lantern(2.15, 0, 2.9, 1.25)+[beam((0, 0, 3.98), (0, 0, 3.62), .035, .035, 'Iron')]+lantern(0, 0, 2.86, .95))
t.add('full/flags', flag(-2.15, -.62, 2.55, .72, 1.6)+flag(2.15, -.62, 2.55, .72, 1.6))
t.add('full/ivy', list(ivy(2.6, -.62, 2.6, 8)))
t.add('full/turf', H.tufts(R, [(-3., -.5), (-1.4, -.65), (1.45, .6), (3.1, .4), (2.2, -.75)])); t.add('full/moss', H.moss(R, [(2.6, .3, 2.92, .4), (-1.7, -.4, 2.92, .3), (-.8, 0, 4.36, .4)]))
t.save()
