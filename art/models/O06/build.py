"""O06 shroud cape: thin burial linen that hangs limp in narrow folds, torn and frayed at the hem, stained by earth, bunched at the neck and tied with its own corners."""
import sys, pathlib, random
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / '_groups/cloth'))
from rare_cloth import *
S = Scene('O06', (.001, .001, .001), 0, 0, [
    ('Shroud linen', (180, 172, 152), .94), ('Shroud linen light', (198, 190, 170), .94), ('Shroud shade', (150, 143, 126), .95), ('Shroud inside', (122, 115, 101), .95),
    ('Earth stain light', (166, 154, 131), .95), ('Earth stain', (146, 131, 107), .96), ('Earth stain dark', (114, 99, 79), .96)])
rnd = random.Random(23); n = 34
w = [rnd.uniform(.72, 1.3) for _ in range(n)]; t = sum(w); cols = [-1]
for v in w: cols.append(cols[-1] + 2 * v / t)
cols[-1] = 1
dep = [(1 if i % 2 else -1) * rnd.uniform(.55, 1.25) for i in range(n + 1)]; dep[0] = dep[-1] = 0; low = [rnd.uniform(.0, .4) * (i % 3 == 0) for i in range(n + 1)]
dep = [d * min(1, (1 - abs(c)) * 5) for d, c in zip(dep, cols)]
amp = table([(-1462, 0), (-1425, 1), (-1385, 3), (-1300, 7), (-1200, 11), (-1090, 14), (-970, 16), (-850, 17), (-700, 18)])
room = table([(-1462, 6), (-1425, 19), (-1385, 18), (-1300, 14), (-1150, 21), (-1050, 21), (-900, 12), (-742, 3)])
wave = lambda h, i: room(-h) + amp(-h) * (dep[i] + low[i] * math.sin(h * .02 + i))
hem = [742 + rnd.uniform(-34, 26) for _ in range(n + 1)]
for i, d in ((4, 66), (11, 58), (15, 120), (22, 74), (28, 62)): hem[i] += d
for i, d in ((3, 24), (12, 62), (14, 30), (16, 70), (21, 34), (23, 58), (29, 20), (32, 34)): hem[i] -= d
rows = [1462, 1425, 1385, 1300, 1200, 1090, 970, 868, 806, 742]
stain = [rnd.random() for _ in range(n)]
def tone(j, i):
    if j == 8: return 'Earth stain dark'
    if j == 7: return 'Earth stain' if stain[i] < .7 else 'Earth stain light'
    if j == 6 and stain[i] < .55: return 'Earth stain light'
    return 'Shroud linen light' if stain[i] > .78 else 'Shroud shade' if dep[i] < 0 and stain[i] < .3 else 'Shroud linen'
limp(S, 'Shroud', rows, cols, hem, wave, (tone, 'Shroud inside', 'Earth stain dark'))
bunch(S, 'Bunched cowl', rnd, ('Shroud shade', 'Shroud linen light', 'Shroud linen light', 'Shroud linen', 'Shroud linen', 'Shroud shade', 'Shroud shade', 'Shroud inside'), 22, wob=5)
m = lambda j, i: ('Shroud linen light', 'Shroud linen', 'Shroud linen')[i] if i < 3 else 'Shroud shade'
sag(S, 'Knot band', [((-74, -196, -262), 30, 17, 10), ((-44, -222, -248), 27, 18, 0), ((-12, -238, -238), 31, 24, -8), ((20, -238, -234), 32, 25, 8), ((50, -222, -244), 26, 18, 0), ((78, -196, -260), 30, 17, -10)], m, 'Shroud shade')
sag(S, 'Knot loop', [((2, -214, -272), 23, 12, 0), ((6, -250, -268), 25, 13, 0), ((8, -270, -238), 28, 13, 5), ((4, -256, -206), 24, 13, 0), ((0, -218, -200), 21, 12, 0)], m, 'Shroud shade')
sag(S, 'Knot tail long', [((8, -226, -212), 18, 9, 0), ((26, -240, -170), 27, 8, 14), ((38, -240, -112), 32, 6, -10), ((36, -238, -52), 34, 5, 12), ((48, -240, -4), 20, 3, 0)], lambda j, i: 'Earth stain' if j == 3 else m(j, i), 'Earth stain')
sag(S, 'Knot tail short', [((-8, -226, -212), 18, 9, 0), ((-34, -240, -180), 26, 8, -14), ((-54, -240, -134), 30, 6, 8), ((-60, -236, -88), 22, 3, 0)], m, 'Earth stain')
S.finish()
