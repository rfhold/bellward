"""Atlas: every facet owns a padded patch; colour is a function of rest position, so seams match."""
import numpy as np

from shade import Shade


def noise(p, f, seed):
    q = p * f
    i = np.floor(q).astype(np.int64); t = q - i; t = t * t * (3 - 2 * t)
    out = 0
    for c in np.ndindex(2, 2, 2):
        h = i + np.array(c)
        k = (h[..., 0] * 73856093) ^ (h[..., 1] * 19349663) ^ (h[..., 2] * 83492791) ^ seed
        k = (k * 2654435761) & 0xFFFFFFFF; k = ((k ^ (k >> 15)) * 2246822519) & 0xFFFFFFFF; k ^= k >> 13
        w = np.prod(np.where(np.array(c), t, 1 - t), -1)
        out = out + w * ((k & 0xFFFF) / 32767.5 - 1)
    return out


# Dye amount per material, written to the texture alpha: 255 takes the full dye, 0 never changes.
DYE = dict(tunic=255, tunic_in=255)

GRAIN = dict(tunic=0.030, tunic_in=0.03, skin=0.014, skin_cheek=0.014, hair=0.016, breeches=0.05, boot=0.045, sole=0.045, belt=0.05, brass=0.03)


def atlas(b, size=2048, tall=3072):
    """Loose faces are packed first; fitted faces use the rows added below 2048."""
    # scale bright planes down as a whole, since clipping one channel would shift their hue
    peak = (b.base * b.tint).max(1)
    b.tint = b.tint * np.minimum(1, 247 / peak)[:, None]
    v, f = b.v, b.f
    soft = Shade(b)
    tri = v[f]
    edge = np.linalg.norm(tri - np.roll(tri, 1, 1), axis=2)
    # right angle of the patch goes on the widest corner
    roll = (np.argmax(edge, 1) + 1) % 3
    order = (np.arange(3) + roll[:, None]) % 3
    cell = np.where(edge.max(1) > 12, 64, np.where(edge.max(1) > 4.5, 32, 20))
    top = edge.max(1)
    cell[(b.fpart == "Head") & (top > 1.6)] = 64
    cell[(b.fpart == "Head") & (top > 3.4) | (b.fpart == "Eyes") & (top > 0.9)] = 96
    cell[np.isin(b.fpart, ["Arms", "Shins"]) & (top > 5)] = 64
    print("cells", {int(c): int((cell == c).sum()) for c in np.unique(cell)})
    late = np.isin(b.fpart, ["Wrist cap", "Tucked skirt"]) | np.char.startswith(b.fpart.astype(str), "Fit ")
    cell[late] = np.where(top[late] > 4.5, 32, 20)
    dye = np.array([DYE.get(m, 0) for m in b.mat])
    alpha = np.zeros((tall, size), "uint8")
    im = np.zeros((tall, size, 3), "f4"); im[:] = b.base[b.mat == "tunic"][0]
    uv = np.zeros((len(f), 3, 2))
    x = y = 0
    pad = 2.5
    started = False
    for new, c in ((new, c) for new in (False, True) for c in (96, 64, 32, 20)):
        if new and not started:
            x, y, started = 0, size, True
        ids = np.where((cell == c) & (late == new))[0]
        # two facets share a cell; dyed and undyed facets never do, so alpha cannot bleed between them
        pairs = [q[n : n + 2] for a in np.unique(dye[ids]) for q in [ids[dye[ids] == a]] for n in range(0, len(q), 2)]
        for pair in pairs:
            if x + c > size:
                x, y = 0, y + c
            assert y + c <= (tall if new else size)
            for h, i in enumerate(pair):
                e = c - 2 * pad - 2
                P = np.array([[pad, pad], [pad + e, pad], [pad, pad + e]])
                if h:
                    P = c - P
                T = np.empty((3, 2)); T[order[i]] = P
                uv[i] = (T + [x, y]) / [size, tall]
                X, Y = np.meshgrid(np.arange(c) + 0.5, np.arange(c) + 0.5)
                A = np.linalg.inv(np.c_[T, np.ones(3)].T)
                w = np.stack([X, Y, np.ones_like(X)], -1) @ A.T
                own = (X + Y > c) if h else (X + Y <= c) | (len(pair) == 1)
                w = np.clip(w, 0, 1); w /= w.sum(-1, keepdims=True)
                p = w @ tri[i]
                m = b.mat[i]
                g = GRAIN.get(m, 0.0)
                k = b.tint[i] * (1 + g * (0.55 * noise(p, 2.1, 7) + 0.6 * noise(p, 0.35, 11)))[..., None]
                if m == "skin":
                    k = k * freckles(p, b.fpart[i])
                col = b.base[i] * np.asarray(k)
                col = soft(p, b.fpart[i], b.reg[i], m, col)
                im[y : y + c, x : x + c][own] = col[own]; alpha[y : y + c, x : x + c][own] = dye[i]
            x += c
        if x:
            x, y = 0, y + c
    print("atlas rows used", y, "of", tall)
    return np.dstack([np.clip(im + 0.5, 0, 255).astype("uint8"), alpha]), uv


def freckles(p, part):
    """Small authored freckles, sparse and seeded on arms and shins; shade.py places those on the face."""
    k = np.ones(p.shape[:-1])
    if part in ("Arms", "Shins"):
        q = p / 1.9
        i = np.floor(q)
        h = lambda n: np.modf(np.abs(np.sin(i @ np.array([12.9898, 78.233, 37.719]) + n) * 43758.5453))[0]
        c = np.stack([h(1), h(2), h(3)], -1) * 0.6 + 0.2
        d = np.linalg.norm(q - i - c, axis=-1) * 1.9
        k = k - 0.13 * np.clip(1.7 - d / 0.13, 0, 1) * (h(4) > 0.55)
    return np.stack([1 - 0.45 * (1 - k), k, 1 - 1.15 * (1 - k)], -1)
