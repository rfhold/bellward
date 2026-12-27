"""Build fit.json. Every number that was tuned by eye is in this file.

    place.py            all items
    place.py I03 I11    only these; the other rows of fit.json stay"""
import json, sys
import numpy as np
import aim, base, hold
from hold import frame, put, rows, UP
IDS = {"A": 8, "B": 7, "C": 4, "D": 5, "E": 5, "F": 4, "G": 5, "H": 6, "I": 33, "O": 7, "P": 12, "Q": 10}
ALL = [f"{t}{n + 1:02}" for t, c in IDS.items() for n in range(c) if (t, n) != ("G", 3)]
HELD = [i for i in ALL if i[0] in "ABCEFGHI"]
# lowest point of each staff below its drawn grip, metres
FOOT = {"E01": 1.187, "E02": 1.069, "E03": 1.069, "E04": 1.069, "E05": 1.071, "A07": .455, "A08": .442, "I31": .982}
DISH = {"H01": .029, "H02": .045, "H03": .035, "H04": .045, "H05": .035, "H06": .055}   # free depth behind each shield face at the grip


TOE = {"drover": 30, "hearth-tender": 30}   # degrees the book leans away from the skirt; 15 for the others
OUT = dict(A=.022, B=.018, C=.022, E=.022, M=.022, F=.018, G=.034, H=0., I=.022)   # metres the grip sits outside the hand's middle, to clear the skirt
# Degrees a tool turns about its own length at rest: a hammer hangs head down, a sickle's bow shows from the front
# and from the side. A strike has no turn, so that the edge or the face leads the knife's level cut.
ROLL = {"sickle": 45, "hammer": 90}
BROAD = {"potter": .01, "ferryman": .01, "hearth-tender": .008}


def tool(i):
    """Which of the one-handed tools an item is, or None."""
    if "I31" <= i <= "I33": return ("rod", "lasso", "whistle")[int(i[1:]) - 31]
    return None if not "I11" <= i <= "I30" else ("sickle", "hammer", "needle", "chisel")[(int(i[1:]) - 11) // 5]


def held(k, i, g):
    """state -> parts, plus the grip data that an aimed state needs."""
    t = aim.family(i); out = {}; H = {s: hold.hand(k, s) for s in "LR"}

    def v(s, inn, up, thumb): return np.array([-H[s]["s"] * inn, up, thumb], float)

    def add(name, s, R, scale=1., item=(0, 0, 0), shift=(0, 0, 0)):
        p = H[s]["palm"] + v(s, shift[0] - (OUT[t] + (.011 if k.name == "drover" and t == "G" else BROAD.get(k.name, 0)) if t != "H" else 0), shift[1], shift[2]); lie = R @ base.turn((0, 1, 0), ROLL[tool(i)]) if name == "carry" and tool(i) in ROLL else R; out[name] = dict(parts=rows(g, put(p, lie, scale, item), "Hand." + s), grip=dict(bone="Hand." + s, palm=[round(float(x), 5) for x in p], item=[round(float(x), 5) for x in item], scale=scale, turn=[round(float(x), 6) for x in R.T.reshape(-1)]))
    I0 = k.pose("idle 0")

    def rest(s, alt=None):
        """The rest-pose turn that gives the aims.json carry direction when the human stands idle."""
        r = aim.AIMS[t]["carry"]; R = I0[k.joints.index("Hand." + s)][:3, :3]; w = [np.array(q, float) for q in ((0, 0, 1), (H[s]["s"], 0, 0), (0, 1, 0))]
        return R.T @ frame(aim.direction(r["Y"], *w, None, None), **{a: aim.direction(r[a], *w, None, None) for a in "XZ" if a in r})
    if t in "AB":
        for s in "RL" if i[0] == "B" else "R":
            n = "" if s == "R" else "left "; x = v(s, 1, 0, 0) * (1 if s == "R" else -1)
            add(n + "carry", s, rest(s)); add(n + "strike", s, frame(v(s, 0, -.93, .37), X=x))
    elif t == "C":
        add("carry", "L", rest("L")); add("draw", "L", frame(np.array([.37, -.09, .92]), X=-np.array([.22, -.95, -.2])))
    elif t == "E":
        add("carry", "R", rest("R"), item=(0, -max(0, FOOT[i] - .7), 0)); add("strike", "R", frame(v("R", -.7, -.65, .32), Z=UP), item=(0, -.2, 0))
    elif t == "M":
        add("carry", "R", rest("R"), item=(0, .63 - FOOT[i], 0))
        add("strike", "R", frame(v("R", -.7, -.6, .35), X=UP), item=(0, -.1, 0))
    elif t == "F":
        add("carry", "R", rest("R")); add("strike", "R", frame(v("R", 0, -.95, .25), Z=v("R", 0, 0, 1)))
    elif t == "I":
        add("carry", "R", rest("R"), item=(0, -.1, 0)); add("strike", "R", frame(v("R", -.7, -.6, .35), X=UP), item=(0, -.1, 0))
    elif t == "G":
        add("carry", "L", base.turn((0, 0, 1), TOE.get(k.name, 15)) @ frame(v("L", 0, 0, 1), X=-UP), .85, (-.172, .08, .05)); add("use", "L", frame(v("L", 0, 0, 1), X=-UP), .85, (0, 0, 0), (.015, 0, 0))
    elif t == "H":
        out_ = H["L"]["hi"][0] - H["L"]["palm"][0]; add("carry", "L", frame(UP, Z=v("L", -1, 0, 0)), 1., (0, 0, 0), (-max(0, out_ - DISH[i]) - .006, 0, 0))
    return out


# Last number: extra lift over the shoulders, for pauldrons.
# Cape: shoulder scale across, up, front to back; offset up, forward (metres); collar scale.
CAPE = {
    "reed-cutter": dict(clothes=(1.18, 1, 1.05, .03, .01, 1), armor=(1.15, 1.0, 1.5, 0.08, -0.02, 1.25, 0.025, 0.09)),
    "potter": dict(clothes=(1.43, 1.06, 1.4, .03, -.01, 1.05), armor=(1.5, 1.08, 1.68, .08, -.01, 1.24, -.005, .12)),
    "drover": dict(clothes=(1.22, 1, 1.3, .03, -.01, 1), armor=(1.27, 1.08, 1.63, 0.08, 0.0, 1.27, 0.02, 0.105)),
    "ferryman": dict(clothes=(1.47, 1.06, 1.45, .04, -.03, 1.05), armor=(1.6, 1, 1.68, .12, -.04, 1.28, .055, .09)),
    "ratcatcher": dict(clothes=(1.22, 1.03, 1.05, .03, .015, 1), armor=(1.15, 1.0, 1.65, 0.08, -0.03, 1.27, 0.02, 0.12)),
    "hearth-tender": dict(clothes=(1.39, 1, 1.3, .02, -.01, 1), armor=(1.39, 1.05, 1.74, 0.08, -0.05, 1.22, 0.005, 0.055)),
}


def nocked(k, g):
    """In the drawing hand at full draw; grip data lets the game aim it along the hands at any draw."""
    p = hold.hand(k, "R")["palm"]; d = base.unit([-.26, -.65, .72]); R = frame(d, Z=(0, 1, 0)); return dict(parts=rows(g, put(p, R), "Hand.R"), grip=dict(bone="Hand.R", palm=[round(float(v), 5) for v in p], item=[0, 0, 0], scale=1., turn=[round(float(x), 6) for x in R.T.reshape(-1)]))


def cape(k, i, g, x):
    """Every joint shares one matrix, except Neck, which keeps the collar at its own width and height."""
    c = k.at["Chest"]; m = np.eye(4); m[:3, :3] = np.diag([x[0], x[1], x[2]]); m[:3, 3] = c + [0, x[3], x[4]]
    n = np.eye(4); n[:3, :3] = np.diag([x[5]] * 3); p = np.array([0, .27, .03]); n[:3, 3] = (m @ [*p, 1])[:3] - n[:3, :3] @ p
    if len(x) > 6: n[1, 3] = c[1] + x[6]
    A = {}
    for b, s in (("UpperArm.L", 1), ("UpperArm.R", -1)): A[b] = m.copy(); A[b][:3, 3] += np.array([.5 * s, 1, 0]) * (x[7] if len(x) > 7 else 0)
    j = next(q["joints"] for q in g.parts()); return dict(parts=[dict(nodes="all", bone=b, matrix=base.flat(n if b == "Neck" else A.get(b, m))) for b in j])


def neck(k, x):
    """The cord's back point sits 4.5 cm behind the Chest joint and 6.4 cm above the Neck joint on the Reed Cutter; x moves and scales from there."""
    m = np.eye(4); m[:3, :3] = base.turn((1, 0, 0), x[5]) @ np.diag(x[:3]); m[:3, 3] = [k.at["Neck"][0], k.at["Neck"][1] + .064 + x[3], k.at["Neck"][2] - .041 + x[4]]; return m


def finger(k, side, glove=None):
    """Centre, direction and half thickness of the ring finger near its root."""
    s = 1 if side == "L" else -1; h = k.at["Hand." + side]
    if glove:
        x = next(x for x in base.armor(k, glove) if x["name"].startswith("Ring finger") and k.joints[x["j"][0, 0]].endswith(side)); C = x["pts"][:, 0][x["f"]]
    else:
        i, n = k.regions["hands"]["loose"]; F = k.f[i // 3:(i + n) // 3]; F = F[k.p[F].mean(1)[:, 0] * s > 0]; F = F[(k.p[F][:, :, 1].max(1) < h[1] - .062) & (k.p[F][:, :, 1].min(1) < h[1] - .1)]
        key = {}; ids = np.array([key.setdefault(tuple(np.round(q, 4)), len(key)) for q in k.p]); par = list(range(len(key)))

        def f(a):
            while par[a] != a: a = par[a]
            return a
        for t in F: a, b, c = ids[t]; par[f(a)] = f(b); par[f(b)] = f(c)
        g = {}
        for t in F: g.setdefault(f(ids[t[0]]), []).append(t)
        g = sorted((k.p[np.array(t)] for t in g.values() if len(t) >= 28), key=lambda c: c[:, :, 2].mean())
        C = g[1] if len(g) >= 4 else max(g, key=lambda c: np.prod(np.ptp(c.reshape(-1, 3), axis=0)))
    e = np.concatenate([C[:, a] + (C[:, b] - C[:, a]) * u for a, b in ((0, 1), (1, 2), (2, 0)) for u in np.linspace(0, 1, 25)]); top, low = e[:, 1].max(), e[:, 1].min(); wide = np.ptp(e[:, 2]) > .05
    if wide: zc = e[:, 2].min() + .36 * np.ptp(e[:, 2]); e = e[np.abs(e[:, 2] - zc) < .009]

    def cut(u): y = top + (low - top) * u; q = e[np.abs(e[:, 1] - y) < .006]; return (q.min(0) + q.max(0)) / 2, np.ptp(q, axis=0) / 2
    if not wide and not glove:   # curled fingers: slice along the finger itself, from the root
        c = e.mean(0); d = np.linalg.eigh(np.cov((e - c).T))[1][:, 2]; d = d * (-1 if d[1] > 0 else 1); s = (e - c) @ d; lo, hi = s.min(), s.max(); m = lo + (hi - lo) * .42; q = e[np.abs(s - m) < .006]
        n = frame(np.array([1., 0, 0]) if abs(d[0]) < .9 else UP, Z=d); n = frame(n[:, 1] - d * (n[:, 1] @ d), Z=d); w = (q - c) @ n; mid = (w.min(0) + w.max(0)) / 2; return c + n @ [mid[0], mid[1], m], d, np.ptp(w[:, :2], axis=0).max() / 2 * 1.02 + .001
    u = .38
    (a, r), (b, _) = cut(u), cut(u + .3); r = r[0] if wide else max(r[0], r[2]) ; return a, base.unit(b - a), r


def ring(k, side, glove=None):
    c, d, r = finger(k, side, glove); s = max(1.3, (r + .0015) / .0098); m = np.eye(4); m[:3, :3] = frame(np.array([1. if side == "L" else -1, 0, 0]) - d * d[0] * (1 if side == "L" else -1), Z=d) * s; m[:3, 3] = c; return m


# --- slung across the back ------------------------------------------------------------------------------------------
CELL = .015


def field(tri, rear):
    """Rearmost (or frontmost) z over a grid of x and y."""
    t = np.asarray(tri); g = {}; n = 14; uv = [(a / n, b / n) for a in range(n + 1) for b in range(n + 1 - a)]
    for u, v in uv:
        q = t[:, 0] + (t[:, 1] - t[:, 0]) * u + (t[:, 2] - t[:, 0]) * v
        for (x, y), z in zip(np.round(q[:, :2] / CELL).astype(int), q[:, 2]):
            o = g.get((x, y)); g[x, y] = z if o is None else min(o, z) if rear else max(o, z)
    return g


def layers(k, F):
    D = k.pose("rest"); soft = [k.p[k.f[k.faces()]]]; hard = [k.p[k.f[k.faces(torso="fitted", skirt="fitted")]]]

    def tri(ps): return [base.posed(D, x)[x["f"]] for x in ps]
    for a in ("K03", "K05", "K07"): hard += tri(base.armor(k, a))
    cape, over = list(soft), list(hard)
    for i in ("O01", "O02", "O03", "O04"): g = base.Glb(base.item_file(i)); cape += tri(base.carry(k, g, F[i]["parts"])); over += tri(base.carry(k, g, F[i]["states"]["armor"]["parts"]))
    return {n: field(np.concatenate(v), True) for n, v in (("back", soft), ("back armor", hard), ("back cape", cape), ("back cape armor", over))}


BACK = -np.array([0, 0, 1.])


def sling(k, i, g, L):
    t = aim.family(i); sh = k.at["Chest"][1] + .24; out = {}; sets = {"": []}
    if t in "AB": sets = {"": [(frame([.6, -.8, 0], Z=BACK), [-.17, sh, 0], (0, 0, 0))]}
    if t == "B": sets["left "] = [(frame([-.6, -.8, 0], Z=BACK), [.17, sh, 0], (0, 0, 0))]
    if t == "C": sets[""] = [(frame([.5, .86, 0], Z=BACK), [-.04, 1.2, 0], (.1, 0, 0))]
    if t == "D": sets[""] = [(frame([.42 + a, -.9, 0], Z=BACK), [-.2 + b, sh + .13 + c, z], (0, 0, 0)) for a, b, c, z in ((0, 0, 0, 0), (.09, -.045, .015, -.012), (-.09, .045, .015, -.024))]
    if t == "E": sets[""] = [(frame([-.55, .83, 0], Z=BACK), [-.02, 1.27, 0], (0, 0, 0))]
    if t in "IM": sets[""] = [(frame([-.5, .86, 0], Z=BACK), [-.03, 1.14, 0], (0, 0, 0))]
    if t == "H": sets[""] = [(frame(UP, Z=BACK), [0, 1.2, 0], (0, .08, 0))]
    for pre, S in sets.items():
        if not S: continue
        M = [put(np.array(p, float), R, 1., q) for R, p, q in S]; f = field(np.concatenate([((np.c_[q["p"], np.ones(len(q["p"]))] @ (m @ q["world"]).T)[:, :3])[q["f"]] for m in M for q in g.parts()]), False)
        for name, body in L.items():
            dz = min((body[c] - z for c, z in f.items() if c in body), default=-.2) - .006; parts = []
            for m in M: m = m.copy(); m[2, 3] += dz; parts += rows(g, m, "Chest")
            out[pre + name] = dict(parts=parts)
    return out


def build(ids=ALL, humans=base.HUMANS):
    fit = {}; N = json.loads((base.HERE / "neck.json").read_text()) if (base.HERE / "neck.json").exists() else None
    for n in humans:
        k = base.Human(n); F = fit[n] = {}
        for i in [x for x in ALL if x[0] == "O"]: g = base.Glb(base.item_file(i)); F[i] = dict(**cape(k, i, g, CAPE[n]["clothes"]), states=dict(armor=cape(k, i, g, CAPE[n]["armor"])))
        L = layers(k, F) if any(i[0] in "ABCDEHI" and not tool(i) for i in ids) else None
        for i in ids:
            g = base.Glb(base.item_file(i)); t = i[0]
            if i in HELD:
                st = held(k, i, g); first = st.pop("carry"); F[i] = dict(parts=first["parts"], grip=first["grip"], states=st)
            if t in "ABCEHI" and not tool(i): F[i]["states"].update(sling(k, i, g, L))
            if t == "D": st = sling(k, i, g, L); F[i] = dict(parts=st.pop("back")["parts"], states=dict(nocked=nocked(k, g), **{a[5:]: b for a, b in st.items()}))
            if t == "P": F[i] = dict(parts=rows(g, ring(k, "R"), "Hand.R"), states={"left": dict(parts=rows(g, ring(k, "L"), "Hand.L")), "gloved": dict(parts=rows(g, ring(k, "R", "N01"), "Hand.R")), "left gloved": dict(parts=rows(g, ring(k, "L", "N01"), "Hand.L"))})
            if t == "Q" and N:
                cord = N[n][{"Q09": "Q01", "Q10": "Q06"}.get(i, i)]
                F[i] = dict(parts=rows(g, neck(k, cord["clothes"]), "Chest"), states=dict(armor=dict(parts=rows(g, neck(k, cord["armor"]), "Chest"))))
        fit[n] = {i: F[i] for i in ids if i in F}
    return fit


if __name__ == "__main__":
    f = base.HERE / "fit.json"; ids = sys.argv[1:]; fit = build(ids or ALL)
    if ids and f.exists(): fit = {n: {**old, **fit[n]} for n, old in json.loads(f.read_text()).items()}
    f.write_text(json.dumps(fit, indent=None, separators=(",", ":")))
