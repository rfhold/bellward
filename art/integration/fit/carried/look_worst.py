"""Blender: close pictures of chosen cases. look_worst.py OUT KEEPER:ITEM:STATE:POSE:YAW[:ARMOR] ..."""
import sys, json, pathlib; sys.dont_write_bytecode = True; sys.path.insert(0, str(pathlib.Path(__file__).parent))
import numpy as np, base, draw, poses
a = draw.args(); fit = json.loads((base.HERE / 'fit.json').read_text()); draw.start(10); N = 6; W, H = 1.5, 2.2; rows = -(-len(a[1:]) // N)
for c, s in enumerate(a[1:]):
    n, i, st, q, yaw, *arm = s.split(':'); k = base.Keeper(n); at = ((c % N) * W, 0, -(c // N) * H); D, E, parts = poses.place(fit, k, i, st, q)
    draw.keeper(k, D, k.faces(**(dict(torso='fitted', skirt='fitted') if arm else {})), at, float(yaw)); draw.pieces(E, base.carry(k, base.Glb(base.item_file(i)), parts), at, float(yaw))
    for x in arm: draw.pieces(D, base.armor(k, x), at, float(yaw), tint=(.42, .47, .52))
    draw.label(f'{n[:4]} {i} {st} {q}', (at[0], -.9, at[2] + 2.0), .08)
(base.WORK / 'look').mkdir(exist_ok=True); draw.shot(base.WORK / f'look/{a[0]}.jpg', 0, 12, ((N - 1) * W / 2, 0, .95 - (rows - 1) * H / 2), rows * H, 2000, int(2000 * rows * H / (N * W)))
