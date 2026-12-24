"""Save the shapes that the checks and pictures use, for prove.py to compare with."""
import json, numpy as np, base
fit = json.loads((base.HERE / 'fit.json').read_text()); out = {}
for n, rows in fit.items():
    k = base.Keeper(n); D = {'rest': k.pose('rest'), 'walk': k.pose('Walking@0.0')}
    for i, r in rows.items():
        g = base.Glb(base.item_file(i))
        for st, x in [('carry', r)] + list(r.get('states', {}).items()):
            ps = base.carry(k, g, x['parts'])
            for lab, d in D.items(): p = np.concatenate([base.posed(d, q) for q in ps]); out[f'{n}|{i}|{st}|{lab}'] = np.r_[p.mean(0), p.min(0), p.max(0)]
np.savez_compressed(base.HERE / 'proof.npz', **out)
