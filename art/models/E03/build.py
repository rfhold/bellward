"""E03 sun staff: rimmed brass disc with a gnomon on both faces."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / '_groups/staves'))
from family import *
it = Item('E03', 629, 590, SHEET)
B, BG, BL = 'Brass', 'Brass groove', 'Brass light'
N, cx, cz = 28, 628.7, 294.3
prof = [(0, 10.6, 'Sun face'), (47.8, 10.2, BL), (50, 8.4, BG), (52.5, 6.6, BG), (57, 8.6, BG), (58.6, 15.6, BL), (61, 17, B), (64.3, 15, B), (67.6, 8.5, B)]
prof = prof + [(r, -y, m) for r, y, m in reversed(prof)]
R, M = [], []
for i, (r, y, m) in enumerate(prof):
    R.append([(cx, -y, cz)] if r == 0 else [(cx + r * math.sin(2 * math.pi * (k + .5) / N), -y, cz - r * math.cos(2 * math.pi * (k + .5) / N)) for k in range(N)])
    M.append(m if i < 9 else prof[i + 1][2] if i + 1 < len(prof) else m)
it.loft('disc', R, M, B)
PK = 'Brass light'
it.prism('gnomon', 628, [(352, 9.6, 16.4), (308, 8, 16.4), (299.5, 6.6, 15), (293.5, 3.2, 10.9)], 3.1, [B, BL, BL], BG)
rows = [(355, 13.8, B), (407.6, 14.2, BG), (408, 17.6, BL), (410.5, 20.2, B), (418, 20.2, BG), (421, 17.4, BG), (424, 17.4, BL), (427, 20.2, B), (447.5, 20.2, B), (455, 17.4, BG),
        (455.4, 17, 'Leather'), (462, 17, 'Leather seam'), (462.4, 15.9, 'Leather')]
rows += wrap(463, 1066, 15.9, [492, 520, 535, 570, 602, 626, 671, 702, 731, 765, 801, 843, 880, 926, 960, 985, 1014, 1048], seed=7)[1:]
rows += [(1066.8, 17, BL), (1069.5, 19, B), (1079.5, 19, B), (1087, 14.5, BG)]
it.lathe('staff', rows, cap=BG)
it.save()
