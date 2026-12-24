import sys; sys.path.insert(0, __file__.rsplit('/',1)[0])
from lib import *
for n in KEEPERS:
    k = Keeper(n); print('KK', n, {q: v.round(3).tolist() for q, v in k.head.items() if not q.endswith('.R') and q[0] in 'HSCNUFT'}, 'R', {q: v.round(3).tolist() for q, v in k.head.items() if q.endswith('.R') and q[:2] in ('Up','Fo','Ha','Th','Sh')}, {c: round(float(k.length(c)),2) for c in k.anim})
    D = k.clip('Walking', .25); print('head vs chest', {c: [round(float(np.degrees(np.arccos(np.clip((np.trace(k.clip(c,u)['Head'][:3,:3].T@k.clip(c,u)['Chest'][:3,:3])-1)/2,-1,1))))) for u in (.2,.5,.9)] for c in k.anim})
print('KK', [x for x in k.names])
for t in ITEMS:
    if t in OWN: continue
    it = Item(t); print('KK', t, len(it.F), it.under.sum(), it.joints)
