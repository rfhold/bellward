import sys, os
from pathlib import Path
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
    skin=(214, 134, 84), skin_deep=(166, 98, 56), brow=(66, 38, 27), lash=(48, 30, 18), nostril=(140, 82, 44), lip=(116, 62, 36), lip_low=(192, 112, 66), iris=(52, 31, 19), pupil=(42, 24, 14),
    sclera=(206, 176, 152), hair=(98, 52, 42), tunic=(196, 128, 38), tunic_in=(116, 74, 24), belt=(100, 58, 38), brass=(206, 158, 78), bell_in=(98, 74, 44), breeches=(78, 50, 34),
    boot=(96, 64, 44), sole=(84, 55, 38), nail=(222, 146, 98), cord=(150, 96, 30),
)
FLOOR = dict(Head=0.72, Bell=0.62, Keeper=0.80, Ears=0.74, Hair=0.62, Tunic=0.78, Skirt=0.80, Arms=0.82, Hands=0.80, Breeches=0.72, Shins=0.84, Boots=0.80)


def planes(v, f, m, n, tone, seen, given):
    """Group triangles that form one painted plane; return group ids and shared normals.

    Neighbours merge flattest first while every member stays near the group normal
    and the painting shows no tone step between them.
    """
    raw = np.cross(v[f[:, 1]] - v[f[:, 0]], v[f[:, 2]] - v[f[:, 0]])
    unit = raw / np.linalg.norm(raw, axis=1, keepdims=True)
    limit = np.array([np.cos(np.radians({"Head": 21, "Tunic": 13, "Skirt": 11, "Hair": 9, "Hands": 14, "Arms": 13}.get(k, 11))) for k in n])
    edge, pairs = {}, []
    for i, t in enumerate(f):
        for a, b in zip(t, np.roll(t, -1)):
            k = (min(a, b), max(a, b))
            if k in edge:
                pairs.append((edge[k], i))
            edge[k] = i
    pairs = [(a, b) for a, b in pairs if n[a] == n[b] and m[a] == m[b] and not given[a] and not given[b]]
    pairs.sort(key=lambda p: -unit[p[0]] @ unit[p[1]])
    g = np.arange(len(f)); members = {i: [i] for i in g}
    for a, b in pairs:
        a, b = g[a], g[b]
        if a == b:
            continue
        both = members[a] + members[b]
        s = raw[both].sum(0); s /= np.linalg.norm(s)
        one = m[a] == "-"  # traced as a single painted plane
        if (unit[both] @ s).min() < (0.85 if one else limit[both[0]]):
            continue
        t = [tone[i] for i in both if seen[i]]
        if t and not one and max(t) - min(t) > (0.035 if n[both[0]] == "Skirt" else 0.055):
            continue
        for i in members[b]:
            g[i] = a
        members[a] = both; del members[b]
    first = {}
    for i in np.where(given != "")[0]:  # planes named by the head trace
        k = first.setdefault((n[i], given[i], m[i]), i)
        if k != i:
            g[i] = k; members[k] = members[k] + [i]; del members[i]
    out = unit.copy()
    for k in members.values():
        s = raw[k].sum(0); out[k] = s / np.linalg.norm(s)
    print("  planes", len(members), "from", len(f), "triangles")
    return g, out


def tint(v, f, m, n, given):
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
    group, nrm = planes(v, f, m, n, col @ W / (np.array([ALBEDO[k] for k in m]) @ W), cnt > 12, given)
    lit = kit.lit(nrm)
    base = {k: np.array(c, float) for k, c in ALBEDO.items()}
    for k in ("skin", "hair", "tunic", "belt", "breeches", "boot"):
        s = (m == k) & (cnt > 12) & ((n != "Head") | (v[f][..., 1].min(1) > 153))
        if not s.any():
            continue
        ratio = col[s] / lit[s][:, None]
        o = np.argsort(ratio @ W); c = np.cumsum(cnt[s][o])
        pick = o[(c > 0.45 * c[-1]) & (c < 0.80 * c[-1])]
        base[k] = np.average(ratio[pick], axis=0, weights=cnt[s][pick]) * 0.95
        if k == "belt":  # same brightness, a touch less yellow, so the cloth dye never selects it
            base[k][2] = max(base[k][2], base[k][1] * 0.735)
        print("  albedo", k, base[k].round(0))
    t = np.ones(len(f))
    neck = (n == "Head") & (v[f][..., 1].min(1) < 155.9)
    c = v[f].mean(1)
    neck |= (n == "Head") & (c[:, 1] > 160.2) & (c[:, 1] < 163.6) & (c[:, 2] > 14.2)  # painted chin shadow stays out of the albedo
    for i in np.where((cnt > 5) & ~neck)[0]:
        if m[i] in ("skin", "-", "skin_deep", "brass", "hair", "tunic", "breeches", "boot", "sole"):
            if (col[i, 0] - col[i, 2] > 25) != (m[i] != "hair"):
                continue
            t[i] = np.clip((col[i] @ W) / (base[m[i]] @ W * lit[i]), FLOOR.get(n[i], 0.86), 1.06 if n[i] in ("Bell",) else 1.12)
    area = np.linalg.norm(np.cross(v[f[:, 1]] - v[f[:, 0]], v[f[:, 2]] - v[f[:, 0]]), axis=1)
    w = np.where(cnt > 5, cnt, 0) + 1e-3 * area
    q2 = kit.project(v)[f][..., :2]; e1, e2 = q2[:, 1] - q2[:, 0], q2[:, 2] - q2[:, 0]
    px_area = abs(e1[:, 0] * e2[:, 1] - e1[:, 1] * e2[:, 0]) / 2
    for k in np.unique(group):
        q = group == k
        # a sliver beside an overlap only shows its contact shadow, so leave that plane neutral
        t[q] = np.average(t[q], weights=w[q]) if cnt[q].sum() > 0.35 * px_area[q].sum() or n[q][0] not in ("Head", "Ears") else 1.0
    t = np.where(np.isin(n, ["Head", "Skirt", "Tunic"]), np.clip(1 + 1.3 * (t - 1), 0.70, 1.14), t)
    return np.array([base[k] for k in m]), t, nrm, group, ib


def approved(v, f, m, n, given, base, t, nrm):
    """Tones of the approved model, which were calibrated against the painting. Unmoved facets keep them exactly."""
    d = np.load(Path(__file__).resolve().parent / "tones.npz")
    at = {(str(a), *np.round(c, 3)): i for i, (a, c) in enumerate(zip(d["n"], d["mid"]))}
    mean = lambda q, k: np.mean(d[k][q], 0) if q.any() else None
    for i, c in enumerate(v[f].mean(1)):
        j = at.get((str(n[i]), *np.round(c, 3)))
        if j is not None and d["m"][j] == m[i]:
            base[i], t[i], nrm[i] = d["base"][j], d["tint"][j], d["nrm"][j]
            continue
        q = (d["n"] == n[i]) & (d["m"] == m[i])
        if q.any():
            base[i] = mean(q, "base"); w = q & (d["given"] == given[i]); t[i] = mean(w if w.any() else q, "tint")
            if given[i] and w.any():
                nrm[i] = d["nrm"][w][0]
    base[m == "brass"] = ALBEDO["brass"]; t[m == "brass"] = 1
    return base, t, nrm


def finish(keys, m, n, given, base, t, nrm):
    """Final face fixes that only change shading: soft lower lip, level normals under the jaw, white eyes."""
    unit = lambda a: a / np.linalg.norm(a, axis=-1, keepdims=True)
    head = n == "Head"; chin = nrm[head & (given == "22")][0]; skin = base[head & (m == "skin")][0]
    for k, mix_, tone in (("28", 0.75, 1.12), ("29", 0.8, 1.04)):
        q = head & (given == k); nrm[q] = unit(nrm[q] * (1 - mix_) + chin * mix_); t[q] = tone
    q = m == "lip_low"; base[q] = skin * 0.6 + base[q] * 0.4
    jaw = np.array([[str(k).rstrip("'") for k in r] for r in keys]); under = np.isin(given, ["under", "throat"])
    under |= (given == "") & np.array([{"G", "N0_3", "N0_4"} == set(r) for r in jaw])
    q = head & under; nrm[q] = unit(np.array([0, -0.45, 0.89])); t[q] = JAW  # one shaded plane, out of the key light
    base[m == "sclera"] = (255, 236, 214)
    return base, t, nrm


JAW = 0.92


def dump(parts, path):
    V, F, M, N, K, G, n = [], [], [], [], [], [], 0
    for p in parts:
        inv = {i: str(k) for k, i in reversed(list(p.key.items()))}  # midline aliases keep the unprimed name
        used = sorted({i for f in p.f for i in f})
        re = {i: j for j, i in enumerate(used)}
        V.append(np.array(p.v)[used]); F.append(np.array([[re[i] for i in f] for f in p.f]) + n); M += p.m; N += [p.name] * len(p.f)
        named = getattr(p, "group", {}); G += [named.get(frozenset(t)) or next((k for k, s in getattr(p, "tags", ()) if s.issuperset(t)), "") for t in p.f]
        K += [(p.name, inv.get(i, "")) for i in used]
        n += len(used)
    v, f, m, nm = np.concatenate(V), np.concatenate(F), np.array(M), np.array(N)
    base, t, nrm, group, ib = tint(v, f, m, nm, np.array(G))
    base, t, nrm = approved(v, f, m, nm, np.array(G), base, t, nrm)
    base, t, nrm = finish(np.array([k[1] for k in K])[f], m, nm, np.array(G), base, t, nrm)
    np.savez(path, v=v, f=f, m=m, n=nm, part=np.array([k[0] for k in K]), key=np.array([k[1] for k in K]), base=base, tint=t, nrm=nrm, group=group, given=np.array(G), ids=ib, paint=kit.painting().astype("u1"))


if __name__ == "__main__":
    out = sys.argv[sys.argv.index("--") + 1] if "--" in sys.argv else "/tmp/bellward-art/drover/model.npz"
    dump(build(), out)
