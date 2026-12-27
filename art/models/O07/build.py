"""O07 count's cape: long black wool to below the knee, dull red lining turned back along the front, short shoulder cape, silver clasp of two plates and a bar."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / '_groups/cloth'))
from cape import *
S = Scene('O07', (.001, .001, .001), 0, 0, [
    ('Black wool', (46, 43, 46), .92), ('Black wool light', (60, 56, 59), .91), ('Black wool shade', (38, 36, 40), .93),
    ('Red lining', (112, 44, 42), .9), ('Red lining shade', (88, 36, 36), .92), ('Silver', (128, 127, 124), .66), ('Silver light', (150, 148, 143), .64), ('Silver shade', (92, 91, 92), .7)])
LONG = table([(-1462, (190, 161, 161, 172, 36)), (-1425, (216, 182, 170, 171, 32)), (-1385, (243, 198, 180, 168, 25)), (-1300, (276, 214, 198, 159, 15)), (-1200, (302, 220, 220, 149, 8)),
              (-1090, (325, 220, 246, 135, 2)), (-970, (348, 214, 276, 118, 0)), (-850, (370, 208, 306, 106, 0)), (-740, (388, 204, 330, 99, 0)), (-600, (406, 202, 352, 94, 0)), (-440, (424, 202, 372, 90, 0))])
SHORT = lambda h: (lambda r: (r[0] + 16, r[1] + 14, r[2] + 16, r[3] - 1, r[4]))(LONG(h))
rows = [1462, 1425, 1385, 1300, 1200, 1090, 970, 850, 720, 580, 478, 440]
fold = [.9, -.8, 1, -.9, .9, -1, .8, -.6, .2]
amp = table([(-1462, 0), (-1425, 0), (-1385, 1), (-1300, 4), (-1200, 8), (-1090, 13), (-970, 18), (-850, 23), (-720, 28), (-440, 34)])
drape(S, 'Cloak', rows, 8, fold, lambda h: amp(-h), ('Black wool', 'Black wool shade', 'Red lining', 'Red lining shade'), lambda h: 22, 1, .008, LONG)
width = lambda h: table([(-1300, 34), (-1090, 58), (-850, 74), (-440, 88)])(-h)
facing(S, 'Turned lining', [1330, 1300, 1200, 1090, 970, 850, 720, 580, 478, 434], width, ('Red lining', 'Red lining shade'), 8, LONG)
samp = table([(-1462, 0), (-1425, 1), (-1385, 3), (-1300, 7), (-1180, 13)])
drape(S, 'Shoulder cape', [1466, 1425, 1385, 1300, 1222, 1196], 8, [-.6, .9, -.8, 1, -1, .8, -.9, .5, 0], lambda h: samp(-h), ('Black wool', 'Black wool light', 'Red lining shade', 'Red lining shade'), lambda h: 20, 1, .007, SHORT)
collar(S, ('Red lining shade', 'Black wool light', 'Black wool', 'Black wool', 'Black wool shade', 'Black wool shade', 'Black wool shade', 'Red lining shade'), 4, .8)
for s, side in ((1, 'L'), (-1, 'R')):
    k = S.part(f'Silver plate.{side}'); R = []
    for d, y in ((27, -222), (28, -236), (20, -243), (8, -239)): R.append([P(s * (54 + d * math.cos(a)), y - 10 * (1 - abs(54 + d * math.cos(a)) / 100) + 8, 1402 + d * 1.5 * math.sin(a)) for a in (2 * math.pi * i / 10 for i in range(10))])
    k.loft(R, lambda j, i: ('Silver shade', 'Silver light', 'Silver')[j], 'Silver'); k.done()
k = S.part('Silver bar'); k.loft([[P(x, -244 + y - q, 1402 + z) for y, z in ((-5, -4), (-5, 4), (0, 6), (5, 4), (5, -4), (0, -6))] for x, q in ((-50, -2), (-18, 0), (18, 0), (50, -2))], lambda j, i: 'Silver light' if i in (0, 1) else 'Silver', 'Silver'); k.done()
S.finish()
