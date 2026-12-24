"""look.py KEEPER OUT [all|ids] : quick front/back sheet from tune.json"""
import sys; sys.path.insert(0, __file__.rsplit('/', 1)[0])
from draw import *
a = sys.argv[sys.argv.index('--')+1:]; T = rows.load(); ids = ITEMS if a[2] == 'all' else a[2].split(','); C = []
for t in ids:
    fr = dict(J=dict(at=(0, 1.62, .03), span=.8), K=dict(at=(0, 1.15, 0), span=1.05), L=dict(at=(0, .68, 0), span=1.15), M=dict(at=(0, .22, .02), span=.6), N=dict(at=(0, .88, 0), span=.85))[t[0]]
    C += [dict(k=a[0], worn=[t], az=az, el=6, label=f'{t}', **fr) for az in (15, 195)]
sheet(a[1], C, min(10, len(C)), (300, 300), T)
