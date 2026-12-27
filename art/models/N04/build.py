"""N04 gravedigger's gloves: heavy stained leather with wide cuffs, linen wound round the wrist and the palm, earth on fingers and knuckles."""
import sys, pathlib, copy
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / '_groups/boots'))
from rare_wraps import *
from gloves import glove
from items import GLOVES
D = copy.deepcopy(GLOVES['N01'])
D.update(label='Grave glove', colors={'back': (118, 90, 64), 'side': (102, 77, 55), 'finger': (114, 87, 62), 'finger low': (90, 69, 50), 'cuff': (110, 83, 58), 'edge': (124, 98, 72), 'seam': (48, 36, 28), 'lining': (56, 42, 33)},
    cuff=dict(x=(318, 750), top=30, bottom=232, y=(390, 682), flare=16, chamfer=12, rim=40))
def extra(S, D):
    add(S, 'Grave linen', (168, 156, 130)); add(S, 'Grave linen light', (186, 174, 148)); add(S, 'Grave linen soiled', (132, 116, 91)); add(S, 'Grave earth', (66, 51, 38), .97)
    q = lambda g, z, x, y, tx=0, ty=0: [(a, b, c + tx * (a - 535) / 200 + ty * (b - 535) / 130) for a, b, c in plan(OVAL, x[0] - g, x[1] + g, y[0] - g, y[1] + g, z)]
    M = ('Grave linen', 'Grave linen light', 'Grave linen soiled')
    for n, (z0, z1, x, y, g, tx, ty, m) in enumerate((((176), 224, (316, 752), (388, 684), 15, 13, -6, M), (212, 268, (322, 746), (394, 678), 17, -14, 7, ('Grave linen light', 'Grave linen', 'Grave linen soiled')),
            (258, 304, (322, 744), (396, 674), 20, 10, 9, M), (294, 338, (322, 740), (406, 660), 16, -9, -6, ('Grave linen soiled', 'Grave linen', 'Grave linen soiled')))):
        band(S, f'Wrist wrap {n + 1}', [q(-16, z0 + 4, x, y, tx, ty), q(g, z0, x, y, tx, ty), q(g - 2, z1, x, y, tx, ty), q(-16, z1 - 4, x, y, tx, ty)], m)
    p = lambda g, z, t: [(a, b, c + t * (a - 550) / 200) for a, b, c in plan(SHELL, 344 - g, 768 + g, 403 - g, 638 + g, z)]
    band(S, 'Palm wrap', [p(-14, 470, 26), p(5, 466, 26), p(5, 516, 26), p(-14, 512, 26)], M)
    strip(S, 'Wrap end', [(690, 402, 300, (22, 10, -4), 5), (704, 372, 336, (25, 10, 2), 5), (712, 370, 392, (27, 8, 7), 4), (704, 378, 440, (21, 7, -8), 3)], 'Grave linen soiled', 'Grave linen soiled')
    n = lambda x, y, z: math.sin(x * .031 + 1.2) + math.sin(y * .043 + x * .017) + math.sin(z * .027 + 2.1)
    soil(S, ('Hand', 'Index', 'Middle', 'Ring', 'Little', 'Thumb'), 'Grave earth', lambda x, y, z: n(x, y, z) * .5 + (z - 740) / 130)
    soil(S, ('Hand', 'Cuff'), 'Grave earth', lambda x, y, z: n(x, y, z) - 1.15 + (.5 if y > 600 else 0))
build(glove, 'N04', D, extra)
