"""E04 jade staff: bare forked branch holding an eight-sided jade crystal."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / '_groups/staves'))
from family import *
it = Item('E04', 860, 590, SHEET)
lower = [(1087, 18.5, 18.5), (1083, 20.6, 20.2), (1050, 19.8, 19.4), (960, 18.9, 18.6), (840, 18.2, 18.3), (700, 18.7, 18.2), (560, 18.1, 18), (470, 18.5, 18.2),
         (430, 18.4, 18.6, .8), (404, 19.4, 19.8, 2.5), (387, 22.3, 21.5, 5), (375, 26.8, 24, 8)]
prong = [(858, 361.5, 825.5, 366, 27, 853.5, 349), (852.5, 351, 815, 355, 30, 847, 341), (843, 339, 806.5, 342, 30, 840, 332),
         (833.5, 326.5, 802.5, 328, 26, 834.6, 324), (826.5, 313, 801.5, 314, 21, 826, 313), (822.3, 298, 804.3, 298, 15, 822, 298), (820.8, 283, 809.5, 283, 8.5, 820.8, 283)]
V, F = fork_rows(prong, 860, (818.5, 267), lower, 353)
side = ['Wood', 'Wood', 'Wood shade', 'Wood', 'Wood', 'Wood', 'Wood', 'Wood shade', 'Wood', 'Wood']
pr = ['Wood shade', 'Wood', 'Wood', 'Wood', 'Wood shade', 'Wood shade', 'Wood shade', ]
it.part('fork shaft', V, [(f, 'Wood dark' if m == 'end' else (side if m[0] == 'side' else pr)[m[1]]) for f, m in F])
up = [0, 1.5, -.5, .8, 0, 1.2, -.6, .6]
face = ['Jade', 'Jade light', 'Jade', 'Jade', 'Jade shade', 'Jade', 'Jade', 'Jade shade']
it.lathe('crystal', [(198, 0, 'Jade light'), (232.5, 24.3, face, 24.3, up), (326, 24.8, 'Jade', 24.6, up[::-1]), (357.5, 0, 'Jade')], turn=.09, x=859.3)
it.save()
