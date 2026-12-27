"""Coiled straw skep on a rough board, honeycomb at the entrance."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / "_kit"))
from shape import *

t = Thing('hive', {'Oak': (114, 76, 54), 'Board': (147, 106, 72), 'Straw': (189, 138, 76),
                   'Cord': (140, 93, 55), 'Opening': (58, 38, 28), 'Honey': (240, 157, 34),
                   'Wax': (251, 200, 92)})
stand = [Solid.box((.11, .11, .46), 'Oak', (x, y, -.12)) for x in (-.24, .24) for y in (-.22, .22)]
stand += [Solid.box((.8, .277, .068), 'Board', (0, y, .32)) for y in (-.34, -.055, .23)]
rows = []
for i, r in enumerate((.34, .35, .35, .34, .32, .29, .25, .19, .12)):
    for dz, dr in ((0, -.023), (.03, 0), (.061, -.005)):
        rows.append([ring(k*math.tau/12, r+dr, .388+.082*i+dz) for k in range(12)])
def straw(i, k):
    return 'Cord' if i%3 == 2 else 'Straw'


skep = Solid.loft(rows, straw, cap1='Straw')
open_skep = Solid.loft(rows[:15]+[
    [ring(k*math.tau/12, r, z) for k in range(12)]
    for r, z in ((.257, .776), (.252, .583))], straw, cap1='Opening')
hole = Solid.box((.15, .06, .084), 'Opening', (0, -.355, .388))
for state in ('full', 'picked'):
    t.add(state+'/stand', stand)
    t.add(state+'/skep', [skep if state == 'full' else open_skep, hole])
comb = []
for i, x in enumerate((-.152, -.076, 0, .076, .152)):
    for j in range(2 if i%2 else 1):
        p = vec(x, -.356, .452+.084*j-.04*(i%2))
        comb.append(tube([p+UP*.018, p-vec(0,.04,0)], [.053,.053], 'Wax', 6, cap='Honey'))
t.add('full/comb', comb)
t.save()
