"""look_held.py OUT ZOOM yaw,yaw GLOVE state:pose:ID,ID ... : rows = one spec per yaw, columns = keepers x items"""
import sys, pathlib; sys.dont_write_bytecode = True; sys.path.insert(0, str(pathlib.Path(__file__).parent))
import numpy as np, base, draw, place
a = draw.args(); out, zoom, yaws, gl, specs = a[0], a[1], [float(x) for x in a[2].split(',')], a[3], a[4:]
draw.start(12); close = zoom == 'hand'; W, Hh = (float(__import__('os').environ.get('CELL', .5)),) * 2 if close else (1.5, 2.15); ks = (sys.argv[-1:] and base.KEEPERS); import os
if os.environ.get('K'): ks = os.environ['K'].split(',')
ids = sorted({i for s in specs for i in s.split(':')[2].split(',')}); fit = place.build(ids, ks); r = 0; cols = 0
for s in specs:
    st, pose, its = s.split(':')
    for yaw in yaws:
        c = 0
        for n in ks:
            k = base.Keeper(n); D = k.pose(pose)
            for i in its.split(','):
                row = fit[n][i]; q_ = row if st == 'carry' else row['states'][st]; parts = q_['parts']; h_ = parts[0]['bone']; g = q_.get('grip') or dict(bone=h_, palm=k.at[h_] + [0, -.08, 0]); b = k.joints.index(g['bone'])
                p = D[b][:3, :3] @ np.array(g['palm']) + D[b][:3, 3] if close else np.array([0, 0, 0]); q = np.radians(yaw); x, y = p[0], -p[2]
                at = (c * W - (x * np.cos(q) - y * np.sin(q)), -(x * np.sin(q) + y * np.cos(q)), -r * Hh - p[1])
                t = k.faces(hands='empty' if gl != '-' else 'loose')
                if close:
                    arm = np.isin(np.array(k.joints)[k.j[k.f[t][:, 0], 0]], [g['bone'], g['bone'].replace('Hand', 'Forearm')]); t = t[arm]
                draw.keeper(k, D, t, at, yaw); pc = base.carry(k, base.Glb(base.item_file(i)), parts)
                for x in pc:
                    if close: x['f'] = x['f'][np.abs(base.posed(D, x)[x['f']] - p).max((1, 2)) < .26]
                draw.pieces(D, [x for x in pc if len(x['f'])], at, yaw)
                if gl != '-': draw.pieces(D, base.armor(k, gl), at, yaw)
                c += 1
        cols = max(cols, c); r += 1
H = r * Hh; z0 = Hh / 2 if close else 2.08
px = 300 if close else 330
draw.shot(base.WORK / f'look/{out}.jpg', 0, 0 if close else 12, ((cols - 1) * W / 2, 0, z0 - H / 2), H * (1 if close else 1.0), int(cols * px), int(cols * px * H / (cols * W)))
