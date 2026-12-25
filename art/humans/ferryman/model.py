import sys, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np
import body
import head
import kit


def build():
    h = head.parts()
    parts = h[:-1] + body.parts() + h[-1:]  # hair stays last: the game hides that index range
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


ALBEDO = dict(
    skin=(222, 150, 112), skin_cheek=(222, 150, 112), skin_bag=(222, 150, 112), skin_under=(222, 150, 112), skin_lid=(222, 150, 112), skin_neck=(222, 150, 112), skin_deep=(160, 95, 66), lash=(66, 42, 28), nostril=(132, 80, 56), limbus=(58, 49, 38), iris=(80, 70, 55), pupil=(50, 41, 32),
    sclera=(222, 198, 180), hair=(226, 215, 200), tunic=(196, 132, 38), tunic_in=(116, 74, 24), belt=(100, 58, 38), brass=(200, 155, 80), bell_in=(104, 72, 32), breeches=(78, 54, 38),
    boot=(103, 65, 42), sole=(88, 55, 35), nail=(233, 168, 132), cord=(92, 52, 35),
)
FLOOR = dict(Head=0.72, Bell=0.62, Buckle=0.80, Ears=0.74, Hair=0.80, Brows=0.70, Moustache=0.70, Tunic=0.78, Skirt=0.80, Cuffs=0.82, Collar=0.84, Arms=0.86, Hands=0.80, Breeches=0.84, Shins=0.88, Boots=0.86)


ONE = ("skin_cheek", "skin_bag", "skin_under", "skin_lid", "skin_neck")  # each traced as a single painted plane
FORM = dict(skin_cheek=0.90, skin_bag=0.92, skin_under=0.74, skin_lid=1.10, skin_neck=1.0)  # painted tone the light alone does not give


def planes(v, f, m, n, tone, seen):
    """Group triangles that form one painted plane; return group ids and shared normals.

    Neighbours merge flattest first while every member stays near the group normal
    and the painting shows no tone step between them.
    """
    raw = np.cross(v[f[:, 1]] - v[f[:, 0]], v[f[:, 2]] - v[f[:, 0]])
    unit = raw / np.linalg.norm(raw, axis=1, keepdims=True)
    limit = np.array([np.cos(np.radians({"Head": 21, "Tunic": 13, "Skirt": 11, "Moustache": 15, "Hair": 9, "Hands": 14, "Arms": 13}.get(k, 11))) for k in n])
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
        one = m[a] in ONE
        if (unit[both] @ s).min() < (0.85 if one else limit[both[0]]):
            continue
        t = [tone[i] for i in both if seen[i]]
        if t and not one and max(t) - min(t) > (0.035 if n[both[0]] == "Skirt" else 0.055):
            continue
        for i in members[b]:
            g[i] = a
        members[a] = both; del members[b]
    out = unit.copy()
    for k in members.values():
        s = raw[k].sum(0); out[k] = s / np.linalg.norm(s)
    print("  planes", len(members), "from", len(f), "triangles")
    return g, out


def tint(v, f, m, n):
    """Albedo per material and a small per-facet correction, both measured from the painting."""
    im = kit.painting()
    ib = visible(v, f)
    core = np.ones_like(ib, bool)
    for ax in (0, 1):
        for d in (1, -1):
            core &= np.roll(ib, d, ax) == ib
    lit = kit.lit(kit.normals(v, f))
    col, cnt = np.zeros((len(f), 3)), np.zeros(len(f))
    order = np.argsort(ib[core], kind="stable")
    ids, px = ib[core][order], im[core][order]
    for i, a, c in zip(*np.unique(ids, return_index=True, return_counts=True)):
        if i >= 0:
            col[i], cnt[i] = np.median(px[a : a + c], 0), c
    W = np.array([0.35, 0.5, 0.15])
    group, nrm = planes(v, f, m, n, col @ W / (np.array([ALBEDO[k] for k in m]) @ W), cnt > 12)
    lit = kit.lit(nrm)
    base = {k: np.array(c, float) for k, c in ALBEDO.items()}
    for k in ("skin", "hair", "tunic", "belt", "breeches", "boot"):
        s = (m == k) & (cnt > 12)
        ratio = col[s] / lit[s][:, None]
        o = np.argsort(ratio @ W); c = np.cumsum(cnt[s][o])
        pick = o[(c > 0.45 * c[-1]) & (c < 0.80 * c[-1])]
        base[k] = np.average(ratio[pick], axis=0, weights=cnt[s][pick]) * 0.95
        if k == "belt":  # same brightness, a touch less yellow, so the cloth dye never selects it
            base[k][2] = max(base[k][2], base[k][1] * 0.735)
        print("  albedo", k, base[k].round(0))
    for k in ONE:
        base[k] = base["skin"]
    t = np.ones(len(f))
    neck = (n == "Head") & (v[f][..., 1].min(1) < 155.9)
    c = v[f].mean(1)
    neck |= (n == "Head") & (c[:, 1] > 160.2) & (c[:, 1] < 163.6) & (c[:, 2] > 14.2)  # painted chin and moustache shadows stay out of the albedo
    for i in np.where((cnt > 5) & ~neck)[0]:
        if m[i] in ("skin", "skin_cheek", "skin_deep", "brass", "hair", "tunic", "breeches", "boot", "sole"):
            if (col[i, 0] - col[i, 2] > 25) != (m[i] != "hair"):
                continue
            t[i] = np.clip((col[i] @ W) / (base[m[i]] @ W * lit[i]), FLOOR.get(n[i], 0.86), 1.22 if n[i] in ("Moustache", "Brows", "Bell") else 1.12)
    area = np.linalg.norm(np.cross(v[f[:, 1]] - v[f[:, 0]], v[f[:, 2]] - v[f[:, 0]]), axis=1)
    w = np.where(cnt > 5, cnt, 0) + 1e-3 * area
    q2 = kit.project(v)[f][..., :2]; e1, e2 = q2[:, 1] - q2[:, 0], q2[:, 2] - q2[:, 0]
    px_area = abs(e1[:, 0] * e2[:, 1] - e1[:, 1] * e2[:, 0]) / 2
    for k in np.unique(group):
        q = group == k
        # a sliver beside an overlap only shows its contact shadow, so leave that plane neutral
        t[q] = np.average(t[q], weights=w[q]) if cnt[q].sum() > 0.35 * px_area[q].sum() or n[q][0] not in ("Head", "Ears") else 1.0
    t = np.where(np.isin(n, ["Head", "Skirt", "Tunic"]), np.clip(1 + 1.3 * (t - 1), 0.70, 1.14), t)
    for k, a in FORM.items():
        q = m == k; t[q] = a if k in ("skin_under", "skin_lid", "skin_neck") else t[q] * a
    # under-jaw: one plane per side; neck: level normals, so the shadow edge follows the jaw and not the triangles
    q = m == "skin_under"
    for s in (-1, 1):
        h = q & (c[:, 0] * s > 0); a = np.cross(v[f[h, 1]] - v[f[h, 0]], v[f[h, 2]] - v[f[h, 0]]).sum(0); nrm[h] = a / np.linalg.norm(a)
    q = m == "skin_neck"
    a = np.cross(v[f[q, 1]] - v[f[q, 0]], v[f[q, 2]] - v[f[q, 0]]); a /= np.linalg.norm(a, axis=1, keepdims=True); a = a * [1, 0.15, 1]; nrm[q] = a / np.linalg.norm(a, axis=1, keepdims=True)
    return np.array([base[k] for k in m]), t, nrm


def dump(parts, path):
    V, F, M, N, K, n = [], [], [], [], [], 0
    for p in parts:
        inv = {i: str(k) for k, i in reversed(list(p.key.items()))}  # midline aliases keep the unprimed name
        used = sorted({i for f in p.f for i in f})
        re = {i: j for j, i in enumerate(used)}
        V.append(np.array(p.v)[used]); F.append(np.array([[re[i] for i in f] for f in p.f]) + n); M += p.m; N += [p.name] * len(p.f)
        K += [(p.name, inv.get(i, "")) for i in used]
        n += len(used)
    v, f, m, nm = np.concatenate(V), np.concatenate(F), np.array(M), np.array(N)
    base, t, nrm = tint(v, f, m, nm)
    np.savez(path, v=v, f=f, m=m, n=nm, part=np.array([k[0] for k in K]), key=np.array([k[1] for k in K]), base=base, tint=t, nrm=nrm)


if __name__ == "__main__":
    out = sys.argv[sys.argv.index("--") + 1] if "--" in sys.argv else "/tmp/bellward-art/ferryman/model.npz"
    dump(build(), out)
