"""refs.py: positions from lib.py for verify.py"""
import sys; sys.path.insert(0, __file__.rsplit('/', 1)[0])
from lib import *
F = json.loads((HERE / 'fit.json').read_text()); I = {t: Item(t) for t in F[HUMANS[0]]}; R = {}
for kn in HUMANS:
    k = Human(kn)
    for c, u in ((None, 0), ('Walking', .375), ('Running', .125)):
        D = k.clip(c, u)
        for t in I: R[f'{kn}|{t}|{c}'] = Placed(I[t], k, F[kn][t]['parts']).pose(D)
SC.mkdir(parents=True, exist_ok=True); np.savez(SC / 'reference.npz', **R); print('REFS', len(R))
