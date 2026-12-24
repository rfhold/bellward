"""B02 iron knife. Pixel coordinates from views/0.png and views/1.png."""
import math, pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / '_groups/blades'))
from blades import *

C = 511
sword = ridged('Blade', C, [(668, 50.5, 19.5), (513, 49.5, 18), (406, 43.5, 15.5), (329, 39.5, 14.5), (238, 29.5, 11.5), (176, 21.5, 8.5), (115, 11.5, 5), (85, 5.5, 2.8)],
               'Iron', 54, 690, .8, ql=9, qr=9, rib=3, low=.3)
guard = collar('Guard', C, [(670, 52, 27), (681, 63, 36), (697, 63, 36), (712, 46, 28)], ['Iron edge', 'Iron', 'Iron shade'])
hold = grip([(700, C)], [708, 741, 771, 797, 824, 853, 886, 918], [(708, 45, 26.5), (745, 42.5, 26), (860, 42, 26), (918, 43.5, 26.5)],
            'Leather red', [0, .4, -.5, .5, -.8, 3, -.5, 0], n=8, phase=math.pi / 8, power=2.6)
pommel = collar('Pommel', C, [(914, 43, 27), (924, 49.5, 33), (958, 49.5, 33), (971, 39, 26)], ['Iron edge', 'Iron', 'Iron shade'])
finish('B02', [sword, guard, hold, pommel], .48, 918, (C, 813))
