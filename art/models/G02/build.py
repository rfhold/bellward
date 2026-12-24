"""G02 herbal. Icon coordinates are the 80x90 icon enlarged 5.44 times, offset (0, 500)."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / '_groups/shields'))
from books import *
b = Book('G02', .38, 217, 507, 481, 14, 111, 430, 188, 45, 26,
         {'Cover': (92, 107, 80), 'Cover edge': (112, 128, 96), 'Spine': (114, 72, 64),
          'Leaf light': (134, 147, 106), 'Leaf': (113, 128, 90), 'Leaf edge': (158, 171, 128)})
b.bands([(600, 632, 668), (805, 838, 873)], 121)
b.corners(77, 62)
P = b.I.part('Leaf small', 'Front cover', b.fp)
b.leaf(P, (210, 592), (185, 838), [(205, 650), (194, 715), (187, 780)], [(172, 640), (147, 712), (155, 780)], [(243, 652), (240, 716), (210, 782)],
       'Leaf light', 'Leaf', 'Leaf edge', lo=-3, hi=-11)
P = b.I.part('Leaf sprig', 'Front cover', b.fp)
b.leaf(P, (393, 540), (184, 842), [(338, 608), (292, 676), (250, 742), (214, 798)], [(328, 559), (270, 604), (240, 664), (205, 768)],
       [(390, 592), (370, 658), (322, 718), (240, 796)], 'Leaf light', 'Leaf', 'Leaf edge', lo=-6, hi=-19)
b.leaf(P, (381, 733), (133, 970), [(325, 780), (274, 832), (224, 886), (176, 934)], [(316, 761), (244, 811), (183, 878), (151, 930)],
       [(377, 794), (358, 858), (298, 914), (208, 954)], 'Leaf light', 'Leaf', 'Leaf edge', lo=-6, hi=-19)
S = b.I.part('Leaf stem', 'Front cover', b.fp)
rings = []
for (x, z), w in (((190, 832), 5), ((166, 872), 3.2), ((143, 916), 1.4)):
    X, Z = b.p((x, z)); rings.append([(X-w, 4, Z-w*.6), (X-w, -5, Z-w*.6), (X, -9, Z), (X+w, -5, Z+w*.6), (X+w, 4, Z+w*.6)])
S.loft(rings, 'Leaf edge', ('Leaf edge', 'Leaf edge'))
b.I.save('G02 Herbal')
