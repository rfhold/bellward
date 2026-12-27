"""Staghorn coral washed up with fragments of the reef."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_kit"))
from shape import *

R = random.Random(354)
t = Thing('beach-coral', {
    'Reef': (133, 117, 106), 'White': (225, 188, 143), 'Rose': (188, 86, 70),
    'Wine': (138, 62, 58), 'Peach': (220, 130, 91)})
reef = [lump(R, (.91, .56, .32), 12, 'Reef'),
        lump(R, (.47, .45, .28), 10, 'White').moved(-.37, .18, -.031)]
for i in range(5):
    d = ring(i*2.4)
    p = d*.12 + UP*.063
    joint = p+d*R.uniform(.096, .19) + UP*R.uniform(.12, .28)
    tip = joint+d*.14 + UP*R.uniform(.08, .26)
    reef.append(tube([p, joint, tip, tip+UP*.068], [.09, .069, .048, .029],
                     lambda j, k: ('Wine', 'Rose', 'Peach')[j], 5))
    for sign in (-1, 1):
        q = joint + d.cross(UP)*sign*.12 + UP*.066
        reef.append(tube([joint, q, q+UP*R.uniform(.08, .18)], [.056, .044, .024],
                         lambda j, k: ('Rose', 'Peach')[j], 5))
t.add('full/reef', reef)
t.save()
