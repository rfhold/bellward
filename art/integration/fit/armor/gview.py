"""gview.py BONES.npz OUT cols W H 'keeper;worn;act;frame;az;el;span;y' ...: cells in real game poses. az is measured from the way the chest faces."""
import sys; sys.path.insert(0, __file__.rsplit('/', 1)[0])
from draw import *
a = sys.argv[sys.argv.index('--')+1:]; Z = np.load(a[0]); T = rows.load(); C = []
for s in a[5:]:
    k, w, act, f, az, el, sp, y = s.split(';'); K = keeper(k); D = dict(zip(K.names, Z[f'{KEEPERS.index(k)}|{act}|body'][int(f)].astype(float))); z = D['Chest'][:3, 2]; c = app(D['Chest'], K.head['Chest']); turn = math.degrees(math.atan2(z[0], z[2]))
    C.append(dict(k=k, worn=w.split('+'), pose=D, az=turn + float(az), el=float(el), span=float(sp), at=(c[0], c[1] + float(y), c[2]), label=f'{k[:6]} {act} {f}'))
sheet(a[1], C, int(a[2]), (int(a[3]), int(a[4])), T)
