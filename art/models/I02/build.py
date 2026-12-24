"""I02 pickaxe: twin curved picks through a riveted steel eye on a bound haft."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / '_groups/staves'))
from family import *
it = Item('I02', 1313, 880, SHEET)
B, BG, BL, W = 'Brass', 'Brass groove', 'Brass light', 'Pale wood'
rows = [(578.3, 9.5, W), (580.5, 14.5, W), (586, 18.6, W, None, [0, 1.6, -.3, 1.2]), (605, 19.4, W), (633, 19.2, BG), (633.6, 19.8, BL), (636, 22, B), (647.5, 22, BG), (650, 20, BL), (651.6, 21, B), (655, 21, BG), (656.8, 19.8, BL),
        (658.6, 20.8, B), (668.5, 20.8, B), (671, 17.6, BG)]
rows += wrap(671.4, 1042, 16.9, [695, 729, 763, 800, 832, 867, 907, 939, 978, 1011], seed=8)
rows += [(1042.4, 18.4, BL), (1044.5, 20.6, B), (1053.5, 20.6, BG), (1056, 19, BG), (1058, 19, BL), (1060, 21.3, B), (1068, 21.3, B), (1071, 18.6, BG), (1071.4, 18.2, W), (1078, 17.8, W), (1083, 14.8, W), (1086.7, 10, W)]
it.lathe('haft', rows, cap=W)
SD, SL, S, SP = 'Steel dark', 'Steel light', 'Steel', 'Steel deep'
it.prism('eye', 1313.3, [(590.3, 21.8, 21.5), (594.5, 25, 24.8), (612, 24.6, 24.5), (620.5, 21, 21)], 6.5, [S, SD, SP], S, SP)
for y in (-24.7, 24.7): it.rivet('rivet front' if y < 0 else 'rivet back', 1313.4, 603.5, y, 4.2, 3, [S, SL])
# stations along each arm: x offset from the eye, top row, ridge row, bottom row, half depth
arm = [(0, 591, 601.5, 624.5, 11.5), (25, 592.3, 602.5, 624.8, 11), (47, 595.6, 606, 625.6, 10), (72, 604, 613.6, 628.4, 8), (93, 615.5, 623.6, 633.4, 5.6), (110, 628.8, 634.6, 640, 3.2)]
def sect(s, a, drop=0):
    x, t, r, b, d = a; X = 1313 + s * x
    return [(X, -d * .30, t), (X, -d, r), (X, -d * .34, b), (X, d * .34, b), (X, d, r), (X, d * .30, t)]
R = [[(1183, 0, 647)]] + [sect(-1, a) for a in reversed(arm[1:])] + [sect(1, a) for a in arm] + [[(1437.2, 0, 648.5)]]
R[1:6] = [[(1313 + (x - 1313) * 1.03, y, z) for x, y, z in r] for r in R[1:6]]
it.loft('picks', R, [[S, SD, SP, SD, S, SL]] * len(R), SD)
it.save()
