"""J08 owl-eye hood: hide hood and mantle laid with tawny feathers, a short brow and a dull amber disc at each temple."""
import sys, pathlib
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / '_groups/helmets'))
from rare_head import *
S = Scene('J08', .00062, 500, 560); rnd = random.Random(808)
for n, c, r in (('Hide', (104, 78, 56), .88), ('Hide edge', (136, 104, 74), .84), ('Hide shade', (68, 50, 38), .9), ('Hood lining', (48, 36, 28), .92),
                ('Tawny feather', (164, 122, 78), .88), ('Tawny feather shade', (142, 102, 64), .9), ('Brown feather', (128, 92, 62), .9), ('Brown feather shade', (110, 78, 52), .9), ('Feather end', (106, 76, 52), .9), ('Feather under', (92, 72, 54), .92),
                ('Pale feather', (184, 152, 110), .88), ('Pale feather shade', (166, 132, 92), .88), ('Amber', (160, 108, 50), .75), ('Amber shade', (134, 88, 42), .78), ('Horn dark', (52, 42, 36), .8)): S.mat(n, c, r)
def tone(r): return (('Tawny feather', 'Tawny feather shade') if r.random() < .6 else ('Brown feather', 'Brown feather shade')) + ('Feather end', 'Feather under')
E = list(E_); E[0] = (0, 128, 238); E[1] = (87, 166, 258); E[2] = (163, 256, 328)
K = hood(S, 'Hood hide', 'Hide', 'Hide edge', 'Hide shade', 'Hood lining', E)
def low(a, b): e = [K.edge(v) for v in range(int(a), int(b), 4)]; return max(30, min(e) - 5)
for i, (a, b, n) in enumerate(((130, 154, 7), (98, 136, 12), (62, 102, 12), (24, 67, 9))):
    plumes(S, f'Hood feathers {4 - i}', rnd, K.at, lambda v, e=low(a, max(a + 6, min(b, 128))): e, n, a, b, tone, out=(4, 15 + i, 22 + i))
A = mantle(S, 'Shoulder mantle', 'Hide', 'Hide shade', 'Hide edge', 'Hide shade', 'Hood lining', ((4,300,640),(5,276,702),(8,240,812),(12,222,936)))
plumes(S, 'Mantle feathers low', rnd, A, lambda v: 1, 17, 2.7, 4.12, tone, out=(4, 15, 18), long=.18)
plumes(S, 'Mantle feathers high', rnd, A, lambda v: 1, 14, 1.5, 2.95, tone, out=(4, 16, 23), long=.18)
# brow: short pale feathers laid back from the peak
def pale(r): return (('Pale feather', 'Pale feather shade') if r.random() < .4 else ('Tawny feather', 'Pale feather shade')) + ('Brown feather', 'Feather under')
plumes(S, 'Hood brow', rnd, K.at, lambda v, e=low(6, 27): e, 7, 5, 27, pale, out=(9, 20, 25), long=.5)
p, n = (214, 340, 372), (.86, -.5, -.06); up = (0, 0, -1)
disc(S, 'Hood eye feathers', p, n, up, [(56, -14), (lambda i: 78 if i % 2 else 73, 14), (44, 27)], ['Feather under', 'Feather under', ('Pale feather', 'Pale feather shade'), 'Pale feather'], 18)
disc(S, 'Hood eye rim', p, n, up, [(47, 6), (47, 31), (38, 34)], ['Horn dark', 'Horn dark', 'Horn dark', 'Horn dark'], 10)
disc(S, 'Hood eye amber', p, n, up, [(37, 14), (37, 35), (22, 39)], ['Amber shade', 'Amber shade', ('Amber', 'Amber shade'), 'Amber'], 10)
t = S.part('Toggle', False); t.tube([((-46, 278, 700), 9, 9), ((-20, 270, 698), 15, 15), ((20, 270, 696), 15, 15), ((46, 278, 694), 9, 9)], 'Pale feather shade', 'Horn dark', (0, -1, 0), 7); t.done()
S.finish()
