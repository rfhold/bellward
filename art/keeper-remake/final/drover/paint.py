"""Atlas: every facet owns a padded patch; colour is a function of rest position, so seams match."""
import numpy as np

from kit import project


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
DYE = dict(tunic=255, tunic_in=255, cord=255)

GRAIN = dict(tunic=0.030, tunic_in=0.03, skin=0.014, hair=0.016, breeches=0.05, boot=0.045, sole=0.045, belt=0.05, brass=0.03)


def atlas(b, size=2048, tall=3072):
    """Loose faces are packed first, exactly as approved; fitted faces use the rows added below 2048."""
    v, f = b.v, b.f
    tri = v[f]
    edge = np.linalg.norm(tri - np.roll(tri, 1, 1), axis=2)
    # right angle of the patch goes on the widest corner
    roll = (np.argmax(edge, 1) + 1) % 3
    order = (np.arange(3) + roll[:, None]) % 3
    cell = np.where(edge.max(1) > 9, 64, np.where(edge.max(1) > 3.2, 40, 20))
    cell[np.isin(b.fpart, ["Head"])] = np.maximum(cell[np.isin(b.fpart, ["Head"])], 40)
    dye = np.array([DYE.get(m, 0) for m in b.mat])
    alpha = np.zeros((tall, size), "uint8")
    im = np.zeros((tall, size, 3), "f4"); im[:] = b.base[b.mat == "tunic"][0]
    uv = np.zeros((len(f), 3, 2))
    x = y = 0
    pad = 2.5
    started = False
    late = np.isin(b.fpart, ["Wrist cap", "Tucked skirt"]) | np.char.startswith(b.fpart.astype(str), "Fit ")
    cell[late] = np.minimum(cell[late], 40)
    for new, c in ((new, c) for new in (False, True) for c in (64, 40, 20)):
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
                k = b.tint[i] * (1 + g * (0.55 * noise(p, 2.1, 7) + 0.6 * noise(p, 0.35, 11)))
                if b.fpart[i] == "Head" and m == "skin" and (b.given[i] == "throat" or b.given[i].startswith("neck")):
                    k = k * jaw_shadow(p)
                col = b.base[i] * np.asarray(k)[..., None]
                im[y : y + c, x : x + c][own] = col[own]; alpha[y : y + c, x : x + c][own] = dye[i]
            x += c
        if x:
            x, y = 0, y + c
    print("atlas rows used", y, "of", tall)
    return np.dstack([np.clip(im + 0.5, 0, 255).astype("uint8"), alpha]), uv


def jaw_shadow(p):
    """The painting's single diagonal cast shadow across the front of the neck."""
    q = project(p)
    px, py = q[..., 0], q[..., 1]
    edge = np.interp(py, [205, 211, 228, 292, 300], [452, 460, 470, 530, 560])
    t = np.clip((px - edge) / 3.0 + 0.5, 0, 1)
    return 1 - 0.30 * t * ((p[..., 1] < 157.5) & (p[..., 2] > 2.5) & (py < 303))
