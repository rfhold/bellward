"""M06 burglar's boots: soft dark cloth on a leather foot, wound with strips from the ankle to the toe, the soles wrapped so that they make no noise."""
import sys, pathlib, copy
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / '_groups/boots'))
from rare_wraps import *
from boots import boot
from items import BOOTS
D = copy.deepcopy(BOOTS['M01']); del D['stud']
D.update(label='Burglar', colors={'leather': (62, 58, 62), 'toe': (76, 60, 50), 'band': (70, 64, 66), 'heel': (72, 57, 48), 'cuff': (70, 66, 70), 'edge': (88, 82, 84), 'seam': (38, 34, 36), 'sole': (104, 91, 75), 'sole edge': (122, 108, 88), 'lining': (44, 40, 42)},
    cuff=dict(yf=470, yr=918, h=202, top=34, bottom=212, tilt=34, rim=46, chamfer=22, flare=2),
    sole=[(104, 60, 888, 950), (134, 130, 886, 962), (204, 188, 884, 968), (320, 203, 882, 969), (450, 190, 876, 969), (560, 176, 866, 969), (640, 168, 858, 969), (760, 166, 850, 969), (856, 142, 850, 966), (892, 92, 850, 958)])
def extra(S, D):
    add(S, 'Wrap cloth', (92, 84, 80)); add(S, 'Wrap cloth light', (112, 102, 94)); add(S, 'Wrap cloth shade', (66, 60, 60)); add(S, 'Sole rag', (124, 110, 90)); add(S, 'Sole rag shade', (98, 86, 71))
    R = D['shaft'] + [D['A'], *D['heel'][:0], D['B'], D['seam'], *D['toe'][:2]]
    def cut(t, g, down=0):
        i = min(int(t), len(R) - 2); u = t - i; f = lambda r: section(r[0], r[1], r[2], *(r[3:] or (0, 0)), edge=False, grow=g); q = [lerp(a, b, u) for a, b in zip(f(R[i]), f(R[i + 1]))]
        return [(x * (1.1 if z > 850 else 1), y, down if z > 850 and down else z) for x, y, z in q]
    M = ('Wrap cloth', 'Wrap cloth light', 'Wrap cloth shade'); N = ('Wrap cloth light', 'Wrap cloth', 'Wrap cloth shade'); W = ('Sole rag', 'Sole rag', 'Sole rag shade')
    for n, (a, b, g0, g1, m) in enumerate(((1.45, 2.2, 9, 13, M), (2.1, 2.85, 12, 16, N), (2.75, 3.5, 18, 19, M))):
        band(S, f'Ankle wrap {n + 1}', [cut(a, -20), cut(a, g0), cut(b, g1), cut(b, -20)], m)
    for n, (a, b, g0, g1, m) in enumerate(((4.25, 4.95, 17, 14, W), (4.85, 5.6, 21, 15, ('Sole rag shade', 'Sole rag', 'Sole rag shade')), (5.5, 6.4, 18, 12, W))):
        band(S, f'Foot wrap {n + 1}', [cut(a, -20, 940), cut(a, g0, 971), cut(b, g1, 971), cut(b, -20, 940)], m)
    q = lambda g, z, z1: [(x * 1.02, y, z + (z1 - z) * (y - 640) / 260) for x, y, _ in section((640 - g, 0), (892 + g, 0), 152 + g, 0, .15)]
    band(S, 'Heel wrap', [q(-20, 858, 826), q(7, 852, 816), q(11, 966, 966), q(-20, 950, 950)], W)
    cone(S, 'Wrap knot', [((150, 640, 470), 20, 12), ((172, 646, 500), 27, 17), ((172, 650, 534), 17, 12), ((176, 668, 590), 24, 8), ((170, 676, 630), 15, 5)], lambda j, i: 'Wrap cloth' if j < 2 else 'Wrap cloth light', 6, ('Wrap cloth', 'Wrap cloth shade'), (0, 1, 0))
build(boot, 'M06', D, extra)
