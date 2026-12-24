"""How a held item sits in a hand. Rest-space directions: for either hand `in` points at the body, `down` along the fingers, `thumb` forward."""
import numpy as np
import base

UP = np.array([0., 1, 0])


def frame(Y, X=None, Z=None):
    """Columns are where the item's own X, Y and Z axes go. Y is exact; X or Z is only a hint."""
    Y = base.unit(Y)
    if X is not None: X = base.unit(X - Y * (Y @ X)); return np.stack([X, Y, np.cross(X, Y)], 1)
    Z = base.unit(Z - Y * (Y @ Z)); return np.stack([np.cross(Y, Z), Y, Z], 1)


def put(palm, R, scale=1., item=(0, 0, 0)):
    m = np.eye(4); m[:3, :3] = R * np.asarray(scale, float); m[:3, 3] = palm - m[:3, :3] @ np.asarray(item, float); return m


def rows(item, M, bone):
    """fit parts for one placement: nodes that share a node matrix share a row."""
    by = {}
    for q in item.parts(): by.setdefault(tuple(np.round(q["world"], 9).ravel()), []).append(q["name"])
    if len(by) == 1 and np.allclose(np.array(list(by)[0]).reshape(4, 4), np.eye(4)): return [dict(nodes="all", bone=bone, matrix=base.flat(M))]
    return [dict(nodes=sorted(set(v)), bone=bone, matrix=base.flat(M @ np.array(k).reshape(4, 4))) for k, v in by.items()]


def hand(k, side):
    """Bounding boxes of the bare hand in bands below the wrist joint, and the grip point."""
    i, n = k.regions["hands"]["loose"]; F = k.f[i // 3:(i + n) // 3]; s = 1 if side == "L" else -1; F = F[k.p[F].mean(1)[:, 0] * s > 0]; h = k.at["Hand." + side]; q = k.p[F].reshape(-1, 3)
    # points along edges give every band enough samples
    t = k.p[F]; e = np.concatenate([t[:, a] + (t[:, b] - t[:, a]) * u for a, b in ((0, 1), (1, 2), (2, 0)) for u in np.linspace(0, 1, 9)]); d = h[1] - e[:, 1]
    m = e[(d > .065) & (d < .115)]; lo, hi = m.min(0), m.max(0); c = (lo + hi) / 2; c[1] = h[1] - .09
    return dict(palm=c, lo=lo, hi=hi, tip=q[:, 1].min(), s=s)
