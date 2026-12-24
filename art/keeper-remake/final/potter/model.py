import sys, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np
import body
import head
import kit


def build():
    parts = head.parts() + body.parts()  # bald: no scalp hair part
    for p in parts:
        p.triangulate(); p.orient()
        print(f"{p.name:12} verts {len(p.v):4} tris {len(p.f):4} open {p.open} nonmanifold {p.bad} shells {p.shell.max()+1}")
        if p.gaps:
            inv = {i: k for k, i in p.key.items()}
            print('   gaps', [tuple(inv.get(i, i) for i in g) for g in p.gaps][:24])
    return parts


def visible(v, f):
    """Painting-resolution id buffer from the matched camera."""
    q = kit.project(v)
    zb, ib = np.full((1536, 1024), -1e9), np.full((1536, 1024), -1)
    for i, t in enumerate(f):
        a, b, c = q[t]
        x0, y0 = np.maximum(np.floor(np.minimum(np.minimum(a, b), c)[:2]).astype(int), 0)
        x1, y1 = np.ceil(np.maximum(np.maximum(a, b), c)[:2]).astype(int)
        X, Y = np.meshgrid(np.arange(x0, min(x1, 1023) + 1), np.arange(y0, min(y1, 1535) + 1))
        d = (b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1])
        if abs(d) < 1e-9 or not X.size:
            continue
        w1 = ((X + 0.5 - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (Y + 0.5 - a[1])) / d
        w2 = ((b[0] - a[0]) * (Y + 0.5 - a[1]) - (X + 0.5 - a[0]) * (b[1] - a[1])) / d
        z = a[2] + w1 * (b[2] - a[2]) + w2 * (c[2] - a[2])
        s = np.s_[y0 : y0 + X.shape[0], x0 : x0 + X.shape[1]]
        m = (w1 >= 0) & (w2 >= 0) & (w1 + w2 <= 1) & (z > zb[s])
        zb[s][m] = z[m]; ib[s][m] = i
    return ib


# painted colours; materials in MEASURED are re-estimated from the painting each build
ALBEDO = dict(
    skin=(150, 86, 52), lid=(150, 86, 52), skin_shade=(150, 86, 52), lip=(150, 82, 50), skin_deep=(110, 62, 36), lash=(20, 13, 8), nostril=(66, 33, 18), nostril_rim=(80, 42, 24), mouth=(50, 25, 12), limbus=(40, 29, 19), iris=(58, 42, 27), pupil=(24, 17, 11), glint=(220, 200, 174),
    sclera=(252, 228, 204), sclera_top=(218, 194, 168), beard=(136, 124, 111), beard_in=(98, 88, 76), brow=(66, 55, 42), tunic=(205, 126, 32), tunic_side=(205, 126, 32), collar_in=(92, 55, 13), tunic_in=(120, 72, 18), stain=(190, 94, 34), belt=(104, 66, 48), brass=(204, 158, 72), bell_in=(104, 72, 32),
    breeches=(82, 54, 38), boot=(104, 68, 46), sole=(88, 56, 37), nail=(158, 92, 62), cord=(205, 126, 32),
)
MEASURED = ("skin", "beard", "brow", "tunic", "belt", "breeches", "boot")
SAME = dict(tunic_side="tunic", lid="skin", skin_shade="skin", cord="tunic")
TONED = ("skin", "skin_shade", "lid", "lip", "skin_deep", "beard", "brow", "brass", "tunic", "tunic_side", "stain", "breeches", "boot", "sole", "belt", "cord", "nail")
FLOOR = dict(Head=0.42, Ears=0.4, Neck=0.32, Brows=0.6)
CEIL = dict(Head=1.35, Neck=1.2, Ears=1.25)


def planes(v, f, m, n, tone, seen):
    """Group triangles that form one painted plane; return group ids and shared normals.

    Neighbours merge flattest first while every member stays near the group normal
    and the painting shows no tone step between them.
    """
    raw = np.cross(v[f[:, 1]] - v[f[:, 0]], v[f[:, 2]] - v[f[:, 0]])
    unit = raw / np.linalg.norm(raw, axis=1, keepdims=True)
    limit = np.array([np.cos(np.radians({"Head": 16, "Neck": 16, "Tunic": 13, "Skirt": 11, "Hands": 14, "Arms": 13}.get(k, 11))) for k in n])
    edge, pairs = {}, []
    for i, t in enumerate(f):
        for a, b in zip(t, np.roll(t, -1)):
            k = (min(a, b), max(a, b))
            if k in edge:
                pairs.append((edge[k], i))
            edge[k] = i
    pairs = [(a, b) for a, b in pairs if n[a] == n[b] and m[a] == m[b]]
    pairs.sort(key=lambda p: -unit[p[0]] @ unit[p[1]])
    g = np.arange(len(f)); members = {i: [i] for i in g}
    for a, b in pairs:
        a, b = g[a], g[b]
        if a == b:
            continue
        both = members[a] + members[b]
        s = raw[both].sum(0); s /= np.linalg.norm(s)
        if (unit[both] @ s).min() < limit[both[0]]:
            continue
        t = [tone[i] for i in both if seen[i]]
        if t and max(t) - min(t) > (0.035 if n[both[0]] in ("Skirt", "Head") else 0.055):
            continue
        for i in members[b]:
            g[i] = a
        members[a] = both; del members[b]
    out = unit.copy()
    for k in members.values():
        s = raw[k].sum(0); out[k] = s / np.linalg.norm(s)
    print("  planes", len(members), "from", len(f), "triangles")
    return g, out


def tint(v, f, m, n, calib=None):
    """Albedo per material and a small per-facet correction, both measured from the painting."""
    im = kit.painting()
    ib = visible(v, f)
    core = np.ones_like(ib, bool)
    for ax in (0, 1):
        for d in (1, -1):
            core &= np.roll(ib, d, ax) == ib
    col, cnt = np.zeros((len(f), 3)), np.zeros(len(f))
    order = np.argsort(ib[core], kind="stable")
    ids, px = ib[core][order], im[core][order]
    for i, a, c in zip(*np.unique(ids, return_index=True, return_counts=True)):
        if i >= 0:
            col[i], cnt[i] = np.median(px[a : a + c], 0), c
    # facets too small to keep an interior: use every pixel they own
    every = np.argsort(ib, axis=None, kind="stable"); ids, px = ib.ravel()[every], im.reshape(-1, 3)[every]
    for i, a, c in zip(*np.unique(ids, return_index=True, return_counts=True)):
        if i >= 0 and cnt[i] <= 5 and c > 5:
            col[i], cnt[i] = np.median(px[a : a + c], 0), 6
    W = np.array([0.35, 0.5, 0.15])
    group, nrm = planes(v, f, m, n, col @ W / (np.array([ALBEDO[k] for k in m]) @ W), cnt > 5)
    lit = kit.lit(nrm)
    base = {k: np.array(c, float) for k, c in ALBEDO.items()}
    for k in MEASURED:
        s = (m == k) & (cnt > 12)
        ratio = col[s] / lit[s][:, None]
        o = np.argsort(ratio @ W); c = np.cumsum(cnt[s][o])
        pick = o[(c > 0.45 * c[-1]) & (c < 0.80 * c[-1])]
        base[k] = np.average(ratio[pick], axis=0, weights=cnt[s][pick])
        if k == "belt":  # same brightness, a touch less yellow, so the cloth dye never selects it
            base[k][2] = max(base[k][2], base[k][1] * 0.735)
        print("  albedo", k, base[k].round(0))
    base["skin"][2] *= 1.07  # medians across lit facets lose a little blue
    for a, b in SAME.items():
        base[a] = base[b]
    t = np.ones(len(f))
    lo = np.array([FLOOR.get(k, 0.72) for k in n]); hi = np.array([CEIL.get(k, 1.14) for k in n])
    for i in np.where(cnt > 5)[0]:
        if m[i] in TONED:
            t[i] = (col[i] @ W) / (base[m[i]] @ W * lit[i])
    if calib is not None:
        t = np.where(cnt > 5, t * calib, t)
    t = np.clip(t, lo, hi)
    area = np.linalg.norm(np.cross(v[f[:, 1]] - v[f[:, 0]], v[f[:, 2]] - v[f[:, 0]]), axis=1)
    w = np.where(cnt > 5, cnt, 0) + 1e-3 * area
    q2 = kit.project(v)[f][..., :2]; e1, e2 = q2[:, 1] - q2[:, 0], q2[:, 2] - q2[:, 0]
    px_area = abs(e1[:, 0] * e2[:, 1] - e1[:, 1] * e2[:, 0]) / 2
    known = np.zeros(len(f), bool)
    for k in np.unique(group):
        q = group == k
        # a sliver beside an overlap only shows its contact shadow; the neck under the jaw is painted as that shadow
        if cnt[q].sum() > (0.02 if n[q][0] == "Neck" else 0.35) * px_area[q].sum():
            t[q] = np.average(t[q], weights=w[q]); known[q] = True
    for k in ("stain", "tunic_side"):  # each is one painted tone
        q = m == k
        t[q] = np.average(t[q], weights=w[q])
    t[np.isin(m, ["nostril", "nostril_rim"])] = 1.0
    # unseen facets continue their neighbours' tone and fade to the part's middle tone
    edge, near = {}, [[] for _ in f]
    for i, tri in enumerate(f):
        for a, b in zip(tri, np.roll(tri, -1)):
            e = (min(a, b), max(a, b))
            if e in edge and n[edge[e]] == n[i] and m[edge[e]] == m[i]:
                near[i].append(edge[e]); near[edge[e]].append(i)
            edge[e] = i
    mid = {k: np.median(t[known & (n == k[0]) & (m == k[1])]) if (known & (n == k[0]) & (m == k[1])).any() else 1.0 for k in set(zip(n, m))}
    todo = ~known
    while todo.any():
        ring = [i for i in np.where(todo)[0] if any(not todo[j] for j in near[i])]
        if not ring:
            for i in np.where(todo)[0]:
                t[i] = mid[n[i], m[i]]
            break
        new = [0.65 * np.mean([t[j] for j in near[i] if not todo[j]]) + 0.35 * mid[n[i], m[i]] for i in ring]
        t[ring] = new; todo[ring] = False
    return np.array([base[k] for k in m]), t, nrm


def carry(calib, f, n, key):
    """Approved tone multipliers. The face is matched by point names, because its nostril points moved; the rest by order."""
    c = np.load(calib); q = np.ones(len(f)); tri = lambda k, t: tuple(sorted(k[t]))
    for p in dict.fromkeys(n):
        a, b = np.where(n == p)[0], np.where(c["n"] == p)[0]
        if p != "Head":
            assert len(a) == len(b), p
            q[a] = c["q"][b]; continue
        old = {tri(c["key"], c["f"][i]): c["q"][i] for i in b}
        new = [i for i in a if tri(key, f[i]) not in old]
        for i in a:
            q[i] = old.get(tri(key, f[i]), 1.0)
        for i in new:
            q[i] = np.mean([old[k] for k in old if len(set(k) & set(key[f[i]])) == 2] or [1.0])
        print("  face facets with new corners", len(new))
    return q


def dump(parts, path, calib=None):
    V, F, M, N, K, n = [], [], [], [], [], 0
    for p in parts:
        inv = {i: str(k) for k, i in reversed(list(p.key.items()))}  # midline aliases keep the unprimed name
        used = sorted({i for f in p.f for i in f})
        re = {i: j for j, i in enumerate(used)}
        V.append(np.array(p.v)[used]); F.append(np.array([[re[i] for i in f] for f in p.f]) + n); M += p.m; N += [p.name] * len(p.f)
        K += [(p.name, inv.get(i, "")) for i in used]
        n += len(used)
    v, f, m, nm = np.concatenate(V), np.concatenate(F), np.array(M), np.array(N)
    base, t, nrm = tint(v, f, m, nm, None if calib is None else carry(calib, f, nm, np.array([k[1] for k in K])))
    np.savez(path, v=v, f=f, m=m, n=nm, part=np.array([k[0] for k in K]), key=np.array([k[1] for k in K]), base=base, tint=t, nrm=nrm)


if __name__ == "__main__":
    a = sys.argv[sys.argv.index("--") + 1 :]
    dump(build(), a[0], a[1] if len(a) > 1 else None)
