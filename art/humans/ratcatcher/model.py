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


def visible(v, f, box=(0, 0, 1024, 1536), k=1):
    """Id buffer from the matched camera over a painting box, k samples per pixel."""
    q = (kit.project(v) - [box[0], box[1], 0]) * [k, k, 1]
    w, h = (box[2] - box[0]) * k, (box[3] - box[1]) * k
    zb, ib = np.full((h, w), -1e9), np.full((h, w), -1)
    for i, t in enumerate(f):
        a, b, c = q[t]
        x0, y0 = np.maximum(np.floor(np.minimum(np.minimum(a, b), c)[:2]).astype(int), 0)
        x1, y1 = np.ceil(np.maximum(np.maximum(a, b), c)[:2]).astype(int)
        X, Y = np.meshgrid(np.arange(x0, min(x1, w - 1) + 1), np.arange(y0, min(y1, h - 1) + 1))
        d = (b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1])
        if d >= 0 or not X.size:  # image rows grow downward, so front faces are negative
            continue
        w1 = ((X + 0.5 - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (Y + 0.5 - a[1])) / d
        w2 = ((b[0] - a[0]) * (Y + 0.5 - a[1]) - (X + 0.5 - a[0]) * (b[1] - a[1])) / d
        z = a[2] + w1 * (b[2] - a[2]) + w2 * (c[2] - a[2])
        s = np.s_[y0 : y0 + X.shape[0], x0 : x0 + X.shape[1]]
        m = (w1 >= 0) & (w2 >= 0) & (w1 + w2 <= 1) & (z > zb[s])
        zb[s][m] = z[m]; ib[s][m] = i
    return ib


ALBEDO = dict(
    skin=(226, 170, 130), lash=(52, 33, 22),
    sclera=(252, 220, 198), brow=(172, 89, 38), hair=(176, 92, 36), tunic=(196, 132, 38), tunic_in=(108, 68, 22), belt=(100, 62, 44), brass=(200, 155, 80), bell_in=(104, 72, 32), breeches=(78, 54, 38),
    boot=(103, 72, 46), sole=(84, 58, 38),
)
PINNED = dict(skin=(229.1874, 170.959, 131.0265), hair=(167.1317, 87.9542, 38.2376))  # measured once, so head edits never shift the body
# Rendered colours read off the painting where a plane mean would miss them.
TARGET = {"*under": (160, 106, 78), "*lipshade": (185, 135, 101), "earbody": (201, 145, 111), "earrim": (207, 150, 116), "eartragus": (202, 148, 113), "earroot": (187, 133, 101), "earfold": (154, 101, 73), "earbowltop": (150, 100, 71), "earbowl": (172, 119, 88), "*lipline": (112, 64, 45), "*upperlip": (146, 88, 63), "*lowerlip": (208, 147, 113), "throat": (143, 97, 69), "throat'": (143, 97, 69), "underjaw": (144, 98, 67), "underjaw'": (134, 90, 60)}
FLOOR = dict(Bell=0.70, Buckle=0.80, Hair=0.70, Brows=0.70, Tunic=0.70, Skirt=0.74, Cuffs=0.76, Arms=0.80, Hands=0.76, Breeches=0.72, Shins=0.80, Boots=0.80)
W = np.array([0.35, 0.5, 0.15])


def planes(v, f, m, n, reg, tone, seen):
    """Group triangles that form one painted plane; return group ids and shared normals.

    Named planes group by name. Elsewhere neighbours merge flattest first while they
    stay near the group normal and the painting shows no tone step between them.
    """
    raw = np.cross(v[f[:, 1]] - v[f[:, 0]], v[f[:, 2]] - v[f[:, 0]])
    unit = raw / np.linalg.norm(raw, axis=1, keepdims=True)
    limit = np.array([np.cos(np.radians({"Tunic": 14, "Skirt": 12, "Hair": 10, "Hands": 15, "Arms": 13}.get(k, 11))) for k in n])
    edge, pairs = {}, []
    for i, t in enumerate(f):
        for a, b in zip(t, np.roll(t, -1)):
            k = (min(a, b), max(a, b))
            if k in edge:
                pairs.append((edge[k], i))
            edge[k] = i
    named = {}
    g = np.arange(len(f)); members = {i: [i] for i in g}
    for i in np.where(reg != "")[0]:
        k = (n[i], reg[i])
        if k in named:
            g[i] = named[k]; members[named[k]].append(i); del members[i]
        else:
            named[k] = i
    pairs = [(a, b) for a, b in pairs if n[a] == n[b] and m[a] == m[b] and reg[a] == "" == reg[b]]
    pairs.sort(key=lambda p: -unit[p[0]] @ unit[p[1]])
    for a, b in pairs:
        a, b = g[a], g[b]
        if a == b:
            continue
        both = members[a] + members[b]
        s = raw[both].sum(0); s /= np.linalg.norm(s)
        if (unit[both] @ s).min() < limit[both[0]]:
            continue
        t = [tone[i] for i in both if seen[i]]
        if t and max(t) - min(t) > (0.035 if n[both[0]] == "Skirt" else 0.05):
            continue
        for i in members[b]:
            g[i] = a
        members[a] = both; del members[b]
    out = unit.copy()
    for k in members.values():
        s = raw[k].sum(0); s /= np.linalg.norm(s)
        # keep some facet shape where a named plane bends strongly
        q = s + 0.12 * unit[k] if reg[k[0]] else np.repeat(s[None], len(k), 0)
        out[k] = q / np.linalg.norm(q, axis=1, keepdims=True)
    print("  planes", len(members), "from", len(f), "triangles")
    return g, out


def measure(im, ib, count):
    """Median colour and pixel count inside each visible facet, edges excluded."""
    core = np.ones_like(ib, bool)
    for ax in (0, 1):
        for d in (1, -1):
            core &= np.roll(ib, d, ax) == ib
    col, cnt = np.zeros((count, 3)), np.zeros(count)
    order = np.argsort(ib[core], kind="stable")
    ids, px = ib[core][order], im[core][order]
    for i, a, c in zip(*np.unique(ids, return_index=True, return_counts=True)):
        if i >= 0:
            col[i], cnt[i] = np.median(px[a : a + c], 0), c
    return col, cnt


FREE = ("skin", "brow", "brass", "hair", "tunic", "breeches", "boot", "sole", "belt")


def tint(v, f, m, n, reg):
    """Albedo per material and one correction per painted plane, both measured from the painting."""
    ib = visible(v, f)
    col, cnt = measure(kit.painting(), ib, len(f))
    x0, y0, x1, y1 = box = (385, 10, 595, 230)  # small facial planes need finer samples
    c4, n4 = measure(np.repeat(np.repeat(kit.painting()[y0:y1, x0:x1], 6, 0), 6, 1), visible(v, f, box, 6), len(f))
    head = np.isin(n, ["Head", "Ears", "Brows", "Hair", "Eyes"])
    col[head], cnt[head] = c4[head], n4[head] / 36
    group, nrm = planes(v, f, m, n, reg, col @ W / (np.array([ALBEDO[k] for k in m]) @ W), cnt > 12)
    for s in ("", "'"):  # the step from underjaw to neck lies in the jaw's shadow, so it is lit as part of the underjaw
        nrm[reg == "throat" + s] = nrm[reg == "underjaw" + s].mean(0) / np.linalg.norm(nrm[reg == "underjaw" + s].mean(0))
    lit = kit.lit(nrm)
    base = {k: np.array(c, float) for k, c in ALBEDO.items()}
    for k in ("skin", "hair", "tunic", "belt", "breeches", "boot"):
        s = (m == k) & (cnt > 12)
        ratio = col[s] / lit[s][:, None]
        o = np.argsort(ratio @ W); c = np.cumsum(cnt[s][o])
        pick = o[(c > 0.45 * c[-1]) & (c < 0.80 * c[-1])]
        base[k] = np.average(ratio[pick], axis=0, weights=cnt[s][pick]) * 0.97
        if k == "belt":  # same brightness, a touch less yellow, so the cloth dye never selects it
            base[k][2] = max(base[k][2], base[k][1] * 0.735)
        if k in PINNED:
            base[k] = np.array(PINNED[k])
        print("  albedo", k, base[k].round(0))
    t = np.ones((len(f), 3))
    B = np.array([base[k] for k in m])
    ok = (cnt > np.where(head, 0.3, 5)) & np.isin(m, FREE) & (col[:, 0] - col[:, 2] > np.where(m == "skin", 38, 14)) & (col[:, 0] - col[:, 1] > np.where(m == "skin", 20, 5))
    skin = m == "skin"
    ratio = col / (B * lit[:, None])
    flat = (col @ W) / ((B @ W) * lit)
    t[ok] = np.where((skin & np.isin(n, ["Head", "Ears"]))[ok, None], ratio[ok], flat[ok, None])
    area = np.linalg.norm(np.cross(v[f[:, 1]] - v[f[:, 0]], v[f[:, 2]] - v[f[:, 0]]), axis=1)
    q2 = kit.project(v)[f][..., :2]; e1, e2 = q2[:, 1] - q2[:, 0], q2[:, 2] - q2[:, 0]
    px_area = abs(e1[:, 0] * e2[:, 1] - e1[:, 1] * e2[:, 0]) / 2
    seen = {}
    for k in np.unique(group):
        q = group == k
        w = np.where(ok[q], cnt[q], 0)
        good = w.sum() > (0.12 if reg[q][0] else 0.3) * px_area[q].sum() and w.sum() > (1 if head[q][0] else 5)
        t[q] = np.average(t[q], weights=w + 1e-6, axis=0) if good else 1.0
        if reg[q][0]:
            seen[n[q][0], reg[q][0]] = t[q][0] if good else None
    for (p, r), c in seen.items():  # a plane hidden in the painting borrows its mirror twin
        o = r[:-1] if r.endswith("'") else r + "'"
        if c is None and seen.get((p, o)) is not None:
            t[(n == p) & (reg == r)] = seen[p, o]
    lo = np.array([0.42 if a == "Head" else 0.45 if a == "Ears" else FLOOR.get(a, 0.8) for a in n])[:, None]
    t = np.clip(t, lo, 1.18)
    # hue follows the painting only partly, so neighbouring skin planes stay one complexion
    q = np.isin(n, ["Head", "Ears"]) & skin
    y = (t[q] * B[q]) @ W / (B[q] @ W)
    hue = t[q] / y[:, None]
    r = reg[q]
    for k in np.unique(r):  # the far side is edged with background, so it takes the near side's hue and part of its tone
        near = k[:-1]
        if k.endswith("'") and (r == near).any():
            hue[r == k] = hue[r == near][0]
            y[r == k] = 0.6 * y[r == k] + 0.4 * y[r == near][0]
    keep = np.where(np.isin(np.char.rstrip(np.char.lstrip(r, "*"), "'"), ["upperlip", "lowerlip", "lipline", "under"]), 1.0, 0.7)[:, None]
    hue = hue.mean(0) + keep * (hue - hue.mean(0))
    t[q] = hue / ((hue * B[q]) @ W / (B[q] @ W))[:, None] * y[:, None]
    t[np.char.startswith(reg, "neck") | np.char.startswith(reg, "earback") | ((n == "Head") & (reg == ""))] = 1.0
    for k in ("cheek", "cheek'", "upperlip", "*upperlip", "fold'"):
        if (reg == k).any():
            print("  plane", k, t[reg == k][0].round(2), cnt[reg == k].sum())
    return B, t, nrm, group


def dump(parts, path):
    V, F, M, N, K, n = [], [], [], [], [], 0
    for p in parts:
        inv = {i: str(k) for k, i in reversed(list(p.key.items()))}  # midline aliases keep the unprimed name
        used = sorted({i for f in p.f for i in f})
        re = {i: j for j, i in enumerate(used)}
        V.append(np.array(p.v)[used]); F.append(np.array([[re[i] for i in f] for f in p.f]) + n); M += p.m; N += [p.name] * len(p.f)
        K += [(p.name, inv.get(i, "")) for i in used]
        n += len(used)
    v, f, nm = np.concatenate(V), np.concatenate(F), np.array(N)
    m, reg = np.array([(k + "|").split("|")[:2] for k in M]).T
    base, t, nrm, group = tint(v, f, m, nm, reg)
    np.savez(path, v=v, f=f, m=m, n=nm, part=np.array([k[0] for k in K]), key=np.array([k[1] for k in K]), base=base, tint=t, nrm=nrm, reg=reg, group=group, tint0=t)


if __name__ == "__main__":
    out = sys.argv[sys.argv.index("--") + 1] if "--" in sys.argv else "/tmp/bellward-art/ratcatcher/model.npz"
    dump(build(), out)
