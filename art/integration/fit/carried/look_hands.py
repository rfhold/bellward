import sys, pathlib; sys.dont_write_bytecode = True; sys.path.insert(0, str(pathlib.Path(__file__).parent))
import numpy as np, base, draw
draw.start(16); OUT = base.WORK / 'look'; OUT.mkdir(exist_ok=True)
for c, n in enumerate(base.KEEPERS):
    k = base.Keeper(n); D = k.pose('rest')
    for r, g in enumerate((None, 'N01', 'N02')):
        for v, (yaw) in enumerate((0, 90, -90, 180)):   # right hand seen from front, outside, inside, back
            t = k.faces(hands='empty' if g else 'loose'); h = k.at['Hand.R']; q = np.radians(yaw)
            keep = [i for i in t if (k.w[k.f[i]] * np.isin(k.j[k.f[i]], [k.joints.index('Hand.R'), k.joints.index('Forearm.R')])).sum() > 1.5]
            x, y = h[0], -h[2]; at = (c * 1.3 + v * .3 - (x * np.cos(q) - y * np.sin(q)), -(x * np.sin(q) + y * np.cos(q)), -r * .42)
            draw.keeper(k, D, keep, at, yaw)
            if g: draw.pieces(D, [p for p in base.armor(k, g) if k.joints[p['j'][0, 0]].endswith('.R')], at, yaw)
        if r == 0: draw.label(n, (c * 1.3 + .45, 0, 1.12), .08)
draw.shot(OUT / 'hands.jpg', 0, 0, (3.65, 0, .43), 1.6, 3600, 760)
