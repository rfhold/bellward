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
    skin=(205, 150, 106), skin_deep=(150, 100, 68), lash=(48, 33, 25), nostril=(96, 62, 42), lid=(170, 116, 78), socket=(150, 102, 68), bag=(186, 134, 94), iris=(62, 43, 31), pupil=(54, 37, 27),
    lip_up=(136, 80, 54), mouth=(98, 56, 38), lip_low=(184, 118, 84), sclera=(222, 180, 146), sclera_far=(196, 155, 122), jaw=(130, 88, 58), brow=(62, 47, 37),
    hair=(54, 50, 45), hair_in=(26, 25, 22), streak=(160, 150, 146), streak_low=(128, 118, 114), tunic=(196, 132, 38), trim=(150, 102, 34), tunic_in=(84, 56, 20), belt=(100, 62, 42), brass=(204, 154, 72), bell_in=(100, 72, 34), breeches=(72, 54, 42),
    boot=(98, 70, 50), sole=(90, 65, 48), cord=(70, 44, 30),
)
FLOOR = dict(Head=0.70, Neck=0.80, Bell=0.7, Keeper=0.8, Hair=0.62, Brows=0.8, Tunic=0.68, Skirt=0.76, Sleeves=0.62, Collar=0.8, Arms=0.78, Hands=0.68, Breeches=0.72, Shins=0.82, Boots=0.78)


SOFT = dict(under=1.6, nostril=1.6, underlip=3.5, ledge=1.4, philtrum=2.0, muzzle=2.5, chin=2.0, low=1.2, throat=0.5, socket_in=1.4, socket_out=1.4, bag=0.9, lid=0.8, lash=0.6)


def planes(v, f, m, n, tone, seen, label):
    """Group triangles that form one painted plane; return group ids and shared normals.

    Neighbours merge flattest first while every member stays near the group normal
    and the painting shows no tone step between them.
    """
    raw = np.cross(v[f[:, 1]] - v[f[:, 0]], v[f[:, 2]] - v[f[:, 0]])
    unit = raw / np.linalg.norm(raw, axis=1, keepdims=True)
    limit = np.array([np.cos(np.radians({"Head": 21, "Tunic": 13, "Skirt": 11, "Hair": 11, "Hands": 14, "Arms": 13, "Breeches": 15, "Boots": 13}.get(k, 11))) for k in n])
    edge, pairs = {}, []
    for i, t in enumerate(f):
        for a, b in zip(t, np.roll(t, -1)):
            k = (min(a, b), max(a, b))
            if k in edge:
                pairs.append((edge[k], i))
            edge[k] = i
    pairs = [(a, b) for a, b in pairs if n[a] == n[b] and m[a] == m[b] and not label[a] and not label[b]]
    pairs.sort(key=lambda p: -unit[p[0]] @ unit[p[1]])
    g = np.arange(len(f)); members = {i: [i] for i in g}
    for k in set(label) - {""}:  # one traced plane, one normal, one tone
        q = np.where(label == k)[0]; g[q] = q[0]
        for i in q[1:]:
            del members[i]
        members[q[0]] = list(q)
    for a, b in pairs:
        a, b = g[a], g[b]
        if a == b:
            continue
        both = members[a] + members[b]
        s = raw[both].sum(0); s /= np.linalg.norm(s)
        if (unit[both] @ s).min() < limit[both[0]]:
            continue
        t = [tone[i] for i in both if seen[i]]
        if t and n[both[0]] != "Hair" and max(t) - min(t) > (0.035 if n[both[0]] == "Skirt" else 0.055):
            continue
        for i in members[b]:
            g[i] = a
        members[a] = both; del members[b]
    out = unit.copy()
    for k in members.values():
        s = raw[k].sum(0); q = label[k[0]].rstrip("'")
        if q and n[k[0]] != "Head":  # closed shells: only the side that faces forward shares the plane
            k = [i for i in k if unit[i][2] > 0.35] or k; s = raw[k].sum(0)
        s /= np.linalg.norm(s)
        if n[k[0]] in ("Head", "Neck") and q not in ("", "jaw"):  # small planes turn less than their geometry, so the face stays quiet
            s = s + SOFT.get(q, 0.25) * np.array([0, 0.1, 1.0]); s /= np.linalg.norm(s)
        out[k] = s
    print("  planes", len(members), "from", len(f), "triangles")
    return g, out


def tint(v, f, m, n, label):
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
    group, nrm = planes(v, f, m, n, col @ W / (np.array([ALBEDO[k] for k in m]) @ W), cnt > 12, label)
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
    base["nostril"] = np.array([116.0, 75, 49])
    for k in ("jaw", "socket", "lid", "bag", "lip_up", "lip_low", "mouth", "streak", "streak_low", "trim", "brow", "skin_deep"):
        s = (m == k) & (cnt > 5)
        if s.any() and k != "skin_deep":
            base[k] = np.average(col[s] / lit[s][:, None], axis=0, weights=cnt[s])
            print("  albedo", k, base[k].round(0))
    t = np.ones(len(f))
    for i in np.where(cnt > 5)[0]:
        if m[i] in ("skin", "socket", "jaw", "bag", "lid", "lip_up", "lip_low", "streak", "streak_low", "brass", "hair", "tunic", "breeches", "boot", "sole"):
            if (col[i, 0] - col[i, 2] > (15 if m[i] in ("breeches", "boot", "sole") else 25)) != (m[i] not in ("hair", "streak", "streak_low")):
                continue
            t[i] = np.clip((col[i] @ W) / (base[m[i]] @ W * lit[i]), FLOOR.get(n[i], 0.86), 1.22 if n[i] in ("Brows", "Bell") else 1.12)
    t[n == "Neck"] = 1.08  # its painted tones are mostly cast shadow
    c = kit.project(v[f].mean(1))  # the near arm's cast shadow on the skirt stays out of the albedo
    t[(n == "Skirt") & (c[:, 0] < 346) & (c[:, 1] > 740) & (c[:, 1] < 960)] = 1
    area = np.linalg.norm(np.cross(v[f[:, 1]] - v[f[:, 0]], v[f[:, 2]] - v[f[:, 0]]), axis=1)
    w = np.where(cnt > 5, cnt, 0) + 1e-3 * area
    q2 = kit.project(v)[f][..., :2]; e1, e2 = q2[:, 1] - q2[:, 0], q2[:, 2] - q2[:, 0]
    px_area = abs(e1[:, 0] * e2[:, 1] - e1[:, 1] * e2[:, 0]) / 2
    for k in np.unique(group):
        q = group == k
        # a sliver beside an overlap only shows its contact shadow, so leave that plane neutral
        t[q] = np.average(t[q], weights=w[q]) if cnt[q].sum() > (0.15 if label[q][0] else 0.35) * px_area[q].sum() or n[q][0] not in ("Head", "Ears") else 1.0
    t = np.where(np.isin(n, ["Skirt", "Tunic"]), np.clip(1 + 1.3 * (t - 1), 0.70, 1.14), t)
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
    v, f, m, nm = np.concatenate(V), np.concatenate(F), np.array([k.split("|")[0] for k in M]), np.array(N)
    label = np.array([k.partition("|")[2] for k in M])
    base, t, nrm = tint(v, f, m, nm, label)
    np.savez(path, v=v, f=f, m=m, n=nm, part=np.array([k[0] for k in K]), key=np.array([k[1] for k in K]), base=base, tint=t, nrm=nrm, label=label)


if __name__ == "__main__":
    out = sys.argv[sys.argv.index("--") + 1] if "--" in sys.argv else "/tmp/bellward-art/reed-cutter/model.npz"
    dump(build(), out)
