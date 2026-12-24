"""look_worn.py OUT yaws poses ITEM[+ARMOR],...  one row per yaw and pose; columns keepers x items. K, FIT(json file), CELL, H, Z, EL in the environment."""
import sys, os, json, pathlib; sys.dont_write_bytecode = True; sys.path.insert(0, str(pathlib.Path(__file__).parent))
import numpy as np, base, draw, place
E = os.environ.get; out, yaws, poses, its = draw.args()[:4]; ks = E('K', ','.join(base.KEEPERS)).split(','); W, Hh, Z, el = float(E('CELL', 1.25)), float(E('H', 2.0)), float(E('Z', .95)), float(E('EL', 12)); px = int(E('PX', 330))
draw.start(int(E('S', 12))); FIT = json.loads(pathlib.Path(E('FIT')).read_text()) if E('FIT') else place.build(sorted({i for q in its.split(',') for i in [q.split('+')[0].split('/')[0]] + [x for x in q.split('+')[1:] if x[0] not in 'KJN']}), ks)
r = 0
for pose in poses.split(','):
    for yaw in yaws.split(','):
        c = 0
        for n in ks:
            k = base.Keeper(n); D = k.pose(pose)
            for q in its.split(','):
                i, *arm = q.split('+'); st = i.split('/')[1] if '/' in i else ''; i = i.split('/')[0]; row = FIT[n][i]; parts = row['states'][st]['parts'] if st else row['parts']; at = (c * W, 0, -r * Hh); t = {}
                if any(x[0] == 'K' for x in arm): t = dict(torso='fitted', skirt='fitted')
                if any(x[0] == 'J' for x in arm): t['hair'] = None
                if any(x[0] == 'N' for x in arm): t['hands'] = 'empty'
                draw.keeper(k, D, k.faces(**t), at, float(yaw)); draw.pieces(D, base.carry(k, base.Glb(base.item_file(i)), parts), at, float(yaw))
                for x in arm:
                    if x[0] in 'KJN': draw.pieces(D, base.armor(k, x), at, float(yaw), tint=(.42, .47, .52) if x[0] == 'K' else None)
                    else: draw.pieces(D, base.carry(k, base.Glb(base.item_file(x)), FIT[n][x]['parts']), at, float(yaw))
                c += 1
        r += 1
H = r * Hh; draw.shot(base.WORK / f'look/{out}.jpg', 0, el, ((c - 1) * W / 2, 0, Z - (r - 1) * Hh / 2), H, int(c * px), int(c * px * H / (c * W)))
