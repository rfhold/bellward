import sys, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import numpy as np
import body
import head
import kit


def build():
    h = head.parts()
    parts = h[:-1] + ([] if os.environ.get("HEAD_ONLY") else body.parts()) + h[-1:]  # hair stays last: the game hides that index range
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
    skin=(130, 78, 50), skin_deep=(104, 60, 38), lash=(30, 18, 12), nostril=(52, 28, 19), brow=(74, 60, 48), lip=(112, 60, 42), lipline=(48, 26, 18), iris=(50, 36, 25), pupil=(38, 27, 19),
    sclera=(214, 202, 192), hair=(212, 206, 204), tunic=(197, 128, 42), tunic_in=(96, 60, 16), belt=(100, 62, 44), brass=(206, 160, 82), bell_in=(104, 74, 34), breeches=(74, 54, 42),
    boot=(98, 72, 53), sole=(76, 55, 41),
)
W = np.array([0.35, 0.5, 0.15])
# allowed range of a painted plane's tone against the neutral albedo
RANGE = dict(Head=(0.38, 1.25), Ears=(0.55, 1.2), Eyes=(0.8, 1.15), Hair=(0.62, 1.12), Bell=(0.7, 1.2), Tunic=(0.68, 1.12), Skirt=(0.74, 1.12), Thumbs=(0.6, 1.15), Arms=(0.6, 1.15), Shins=(0.7, 1.12), Breeches=(0.6, 1.12), Boots=(0.86, 1.14))
LIMIT = {"Head": 18, "Ears": 20, "Hair": 9, "Tunic": 12, "Skirt": 10, "Thumbs": 14, "Arms": 13, "Boots": 24}


def planes(v, f, m, n, tone, seen, tag):
    """Group triangles that form one painted plane; return group ids and shared normals.

    Neighbours merge flattest first while every member stays near the group normal
    and the painting shows no tone step between them.
    """
    raw = np.cross(v[f[:, 1]] - v[f[:, 0]], v[f[:, 2]] - v[f[:, 0]])
    unit = raw / np.linalg.norm(raw, axis=1, keepdims=True)
    limit = np.array([np.cos(np.radians(LIMIT.get(k, 11))) for k in n])
    edge, pairs = {}, []
    for i, t in enumerate(f):
        for a, b in zip(t, np.roll(t, -1)):
            k = (min(a, b), max(a, b))
            if k in edge:
                pairs.append((edge[k], i))
            edge[k] = i
    pairs = [(a, b) for a, b in pairs if n[a] == n[b] and m[a] == m[b] and tag[a] == tag[b]]
    pairs.sort(key=lambda p: -unit[p[0]] @ unit[p[1]])
    g = np.arange(len(f)); members = {i: [i] for i in g}
    for a, b in pairs:
        a, b = g[a], g[b]
        if a == b:
            continue
        both = members[a] + members[b]
        s = raw[both].sum(0); s /= np.linalg.norm(s)
        one = tag[a] not in LOOSE  # traced as a single painted plane
        if not one and (unit[both] @ s).min() < limit[both[0]]:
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


LOOSE = ("", "scalp", "helix")


def tint(v, f, m, n, tag):
    """Albedo per material and one tone per painted plane, both measured from the painting."""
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
    base = np.array([ALBEDO[k] for k in m], float)
    group, nrm = planes(v, f, m, n, col @ W / (base @ W), cnt > 12, tag)
    # measure each whole plane, one pixel inside its border
    gb = np.where(ib >= 0, group[ib], -1)
    edge = np.ones_like(gb, bool)
    for ax in (0, 1):
        for d in (1, -1):
            edge &= np.roll(gb, d, ax) == gb
    gcol, gcnt, gall = {}, {}, {}
    for k in np.unique(gb[gb >= 0]):
        q = gb == k
        e = q & edge
        e = e if e.sum() > 5 else q
        gcol[k], gcnt[k] = np.median(im[e], 0), int(e.sum()); gall[k] = int(q.sum())
    lit = kit.lit(nrm)
    for k in ("skin", "hair", "tunic", "belt", "breeches", "boot"):
        s = (m == k) & (cnt > 12)
        if s.any():
            ratio = col[s] / lit[s][:, None]
            o = np.argsort(ratio @ W); c = np.cumsum(cnt[s][o])
            pick = o[(c > 0.45 * c[-1]) & (c < 0.85 * c[-1])]
            print("  measured albedo", k, np.average(ratio[pick], axis=0, weights=cnt[s][pick]).round(0), "used", ALBEDO[k])
    area = np.linalg.norm(np.cross(v[f[:, 1]] - v[f[:, 0]], v[f[:, 2]] - v[f[:, 0]]), axis=1)
    q2 = kit.project(v)[f][..., :2]; e1, e2 = q2[:, 1] - q2[:, 0], q2[:, 2] - q2[:, 0]
    px_area = abs(e1[:, 0] * e2[:, 1] - e1[:, 1] * e2[:, 0]) / 2
    t = np.ones(len(f)); out = base.copy()
    for k in np.unique(group):
        q = group == k
        part, mat = n[q][0], m[q][0]
        if part == "Hair" and not tag[q][0]:  # hidden curls only graze the painted outline
            continue
        if gall.get(k, 0) < max(5, 0.35 * px_area[q].sum()) or mat in ("tunic_in", "bell_in", "pupil"):
            continue
        c = gcol[k]
        if (c[0] - c[2] > 22) == (mat in ("hair",)):  # a neighbour bleeding across the traced edge
            continue
        lo, hi = RANGE.get(part, (0.80, 1.14))
        r = (c @ W) / (base[q][0] @ W * lit[q][0])
        r = np.clip(r, lo, hi)
        if part in ("Head", "Ears", "Hair", "Eyes") and mat != "iris":  # keep the painted hue of each plane
            hue = c / (c @ W) * (base[q][0] @ W)
            out[q] = hue
        t[q] = r
    return out, t, nrm, group


def dump(parts, path):
    V, F, M, N, K, n = [], [], [], [], [], 0
    lab = []
    for p in parts:
        inv = {i: str(k) for k, i in reversed(list(p.key.items()))}  # midline aliases keep the unprimed name
        used = sorted({i for f in p.f for i in f})
        re = {i: j for j, i in enumerate(used)}
        V.append(np.array(p.v)[used]); F.append(np.array([[re[i] for i in f] for f in p.f]) + n); M += [x.split('|')[0] for x in p.m]; lab += [(x.split('|') + [''])[1] for x in p.m]; N += [p.name] * len(p.f)
        K += [(p.name, inv.get(i, "")) for i in used]
        n += len(used)
    v, f, m, nm = np.concatenate(V), np.concatenate(F), np.array(M), np.array(N)
    base, t, nrm, group = tint(v, f, m, nm, np.array(lab))
    np.savez(path, v=v, f=f, m=m, n=nm, part=np.array([k[0] for k in K]), key=np.array([k[1] for k in K]), base=base, tint=t, nrm=nrm, group=group, tag=np.array(lab))


if __name__ == "__main__":
    out = sys.argv[sys.argv.index("--") + 1] if "--" in sys.argv else "/tmp/bellward-art/hearth-tender/model.npz"
    dump(build(), out)
