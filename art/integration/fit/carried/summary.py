"""Short table from check.json: worst value per item type."""
import json, sys, collections, base
d = json.loads((base.HERE / 'check.json').read_text()); G = [('rest', ('rest',)), ('idle', ('idle', 'Standing')), ('walk', ('walk', 'Walking')), ('run', ('run', 'Running')), ('crouch', ('pickup', 'Crouching')), ('jump', ('Jumping',)), ('action', ('cast', 'sword', 'knife', 'left', 'bow', 'staff', 'wand', 'block', 'axe'))]
for n in (sys.argv[1:] or d):
    T = collections.defaultdict(dict)
    for i, o in d[n].items():
        if i[0] == 'P': continue
        for st, r in o.items():
            for q, v in r.items():
                g = next(a for a, b in G if q.startswith(b)); m = v.get('body', v.get('through', v.get('hidden'))); c = T[i[0] + ' ' + st].setdefault(g, [0, '', 0, 999]); 
                if m >= c[0]: c[0], c[1] = m, i
                c[2] = max(c[2], v.get('head', v.get('legs', 0))); c[3] = min(c[3], v.get('low_cm', 999))
    print('==', n)
    for a, r in T.items(): print(f'{a:20}', '  '.join(f"{g}:{v[0]}({v[1]}){'/h' + str(v[2]) if v[2] else ''}{' LOW' + str(v[3]) if v[3] < 1 else ''}" for g, v in r.items()))
