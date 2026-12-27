"""M07 ibex-horn boots: thick hide boots with a shaggy fur edge, a length of ridged horn along each side of the sole with its tip hooked over the toe, horn pegs at the heel, tied with thongs."""
import sys, pathlib, copy
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / '_groups/boots'))
from rare_wraps import *
from boots import boot
from items import BOOTS
D = copy.deepcopy(BOOTS['M02']); del D['stud']
D.update(label='Ibex', colors={'leather': (118, 92, 66), 'toe': (104, 79, 57), 'band': (92, 68, 49), 'heel': (100, 76, 55), 'cuff': (150, 126, 96), 'cuff low': (126, 103, 77), 'edge': (170, 147, 114), 'seam': (62, 46, 35), 'sole': (72, 55, 43), 'sole edge': (90, 70, 53), 'lining': (82, 63, 48)},
    cuff=dict(yf=444, yr=886, h=190, top=50, bottom=236, tilt=12, rim=58, chamfer=17, flare=-6))
def extra(S, D):
    add(S, 'horn', (134, 114, 88), .82); add(S, 'horn dark', (88, 72, 56), .86); add(S, 'horn tip', (160, 140, 110), .8); add(S, 'Thong', (62, 45, 34)); add(S, 'Thong light', (84, 62, 46))
    g = lambda j, i: 'horn dark' if j % 2 else 'horn'; t = lambda j, i: 'horn tip' if j == 5 else g(j, i)
    for s in (1, -1):
        k = [(846, 88, 850, 25), (800, 124, 868, 34), (732, 140, 888, 36), (660, 146, 900, 36), (590, 152, 906, 35), (520, 162, 908, 34), (450, 172, 908, 33), (384, 178, 906, 31), (322, 178, 904, 29), (264, 168, 902, 27), (214, 146, 900, 25), (176, 116, 898, 22), (142, 84, 906, 18), (118, 58, 930, 12), (112, 44, 962, 4)]
        cone(S, 'Horn rail ' + ('out' if s > 0 else 'in'), [((s * x, y, z), r * (1.1 if n % 2 else .92), r * (1.06 if n % 2 else .92)) for n, (y, x, z, r) in enumerate(k)], lambda j, i: 'horn tip' if j > 11 else g(j, i), 5, ('horn dark', 'horn tip'), (0, 0, 1))
        cone(S, 'Heel peg ' + ('out' if s > 0 else 'in'), [((s * 62, 812, 880), 34, 32), ((s * 66, 838, 910), 31, 29), ((s * 68, 852, 940), 22, 20), ((s * 68, 856, 969), 10, 9)], lambda j, i: 'horn tip' if j == 2 else g(j, i), 5, None)
    R = D['shaft'][1:] + [D['A'], D['B'], D['seam']]
    def cut(t, g):
        i = min(int(t), len(R) - 2); u = t - i; f = lambda r: section(r[0], r[1], r[2], *(r[3:] or (0, 0)), edge=True, grow=g); return [lerp(a, b, u) for a, b in zip(f(R[i]), f(R[i + 1]))]
    for n, (a, b, k) in enumerate(((1.1, 1.36, 9), (2.0, 2.24, 11), (2.92, 3.14, 21))): band(S, f'Thong {n + 1}', [cut(a, -16), cut(a, k), cut(b, k), cut(b, -16)], ('Thong', 'Thong light', 'Thong'))
    e = lambda g, z: [(x, y, z + 12 * (1 - (y - 444) / 442)) for x, y, _ in section((444 - g, 0), (886 + g, 0), 190 + g, edge=True)]
    rnd = random.Random(5); F = ('cuff', 'cuff low', 'seam'); fur(S, 'Fur edge low', rnd, e, 150, 262, F, (22, 64), 18); fur(S, 'Fur edge', rnd, lambda g, z: e(g + 9, z), 52, 168, F, (18, 52), 20)
build(boot, 'M07', D, extra)
