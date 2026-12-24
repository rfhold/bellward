"""view.py OUT cols W H 'keeper;worn;pose;az;el;span;y[;mix]' ...: any cells"""
import sys; sys.path.insert(0, __file__.rsplit('/', 1)[0])
from draw import *
a = sys.argv[sys.argv.index('--')+1:]; T = rows.load(); C = []
for s in a[4:]:
    k, w, p, az, el, sp, y = s.split(';')[:7]; C.append(dict(k=k, worn=w.split('+'), pose=p, az=float(az), el=float(el), span=float(sp), at=(0, float(y), 0), label=f'{k[:6]} {w[:11]} {p}'))
sheet(a[0], C, int(a[1]), (int(a[2]), int(a[3])), T)
