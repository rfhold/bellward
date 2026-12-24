"""heads.py OUT ids [states]: head close-ups, loose and fitted hair"""
import sys; sys.path.insert(0, __file__.rsplit('/', 1)[0])
from draw import *
a = sys.argv[sys.argv.index('--')+1:]; T = rows.load(); C = []
for t in a[1].split(','):
    for h in (a[2].split(',') if len(a) > 2 else ['loose', 'fitted']):
        for k in KEEPERS:
            for az in (25, 205): C.append(dict(k=k, worn=t.split('+'), az=az, el=5, label=f'{k[:8]} {t} {h[0]}', span=.72, at=(0, keeper(k).head['Head'][1] + .1, 0), states=dict(hair=h) if h != '-' else {}))
sheet(a[0], C, 12, (165, 190), T)
