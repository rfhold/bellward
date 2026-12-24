"""Joints and skin weights for the traced parts. Works in centimetres on model.npz."""
from pathlib import Path

import numpy as np


def mix(a, b, x):
    v = np.clip((x - a) / (b - a), 0.0, 1.0)
    return v * v * (3.0 - 2.0 * v)


SHOULDER = {"SL": 0.35, "SR": 0.35, "al1": 0.3, "ar1": 0.3, "al2": 0.16, "ar2": 0.16, "al3": 0.12, "ar3": 0.12, "k10": 0.3, "k14": 0.3, "k20": 0.12, "k24": 0.12}


# plane, neighbour, share of the neighbour's tone
SOFTEN = [("socket_in", "cheek", 0.6), ("socket_in'", "cheek'", 0.6), ("socket_out", "cheek", 0.6), ("socket_out'", "cheek'", 0.6), ("lid", "cheek", 0.2), ("lid'", "cheek'", 0.2),
          ("root", "nose", 0.4), ("underlip", "low", 0.9), ("muzzle'", "muzzle", 0.8), ("chin", "low", 0.4), ("ledge", "chin", 0.35), ("low'", "chin", 0.35)]
# The face is a ridge at the midline, so its far side falls into full shadow along one straight line. Planes beside the
# ridge get a normal that catches less key light: lit, half lit, shadow. (plane, corners it must touch, light left)
HALF = [("muzzle", {"L0", "q0"}, 0.20), ("chin", {"t0", "cpm", "g0", "t1", "cp"}, 0.17), ("underlip", {"z0", "g0"}, 0.16), ("low", {"c1", "cp"}, 0.32)]
KEY = np.array([-0.54, 0.78, 0.31])  # key light of the painting, model axes


class Body:
    def __init__(self, path, final=False):
        d = np.load(path)
        self.v, self.f, self.mat, self.fpart = d["v"], d["f"], d["m"], d["n"]
        self.part, self.key, self.base, self.tint, self.nrm = d["part"], d["key"], d["base"], d["tint"], d["nrm"]
        self.at = {(p, k): i for i, (p, k) in enumerate(zip(self.part, self.key)) if k}
        gain = Path(path).with_name("gain.npy")
        if gain.exists():
            self.tint = self.tint * np.load(gain)
        if final:
            self.soften(d["label"])
        self.joints, self.parent, self.W, self.contact = {}, {}, {}, {}
        self.build()
        self.normalize()
        self.main = ~np.isin(self.part, ["Breeches", "Shins", "Boots"])

    def soften(self, label):
        """Pull each named face plane part of the way to the tone of its neighbour."""
        area = np.linalg.norm(np.cross(self.v[self.f[:, 1]] - self.v[self.f[:, 0]], self.v[self.f[:, 2]] - self.v[self.f[:, 0]]), axis=1)
        col = self.base * self.tint[:, None]; new = col.copy()
        mean = lambda k: np.average(col[label == k], axis=0, weights=area[label == k])
        for k, to, a in SOFTEN:
            q = label == k; assert q.any(), k
            new[q] = col[q] * (1 - a) + mean(to) * a
        q = (new != col).any(1); self.base = self.base.copy(); self.base[q] = new[q]; self.tint[q] = 1
        k = KEY / np.linalg.norm(KEY); self.nrm = self.nrm.copy()
        for name, touch, left in HALF:
            q = (label == name) & np.array([bool(touch & set(x)) for x in self.key[self.f]]); assert q.any(), name
            for i in np.where(q)[0]:
                n = self.nrm[i]; flat = n - (n @ k) * k
                self.nrm[i] = left * k + np.sqrt(1 - left**2) * flat / np.linalg.norm(flat)

    def p(self, part, *keys):
        return np.mean([self.v[self.at[part, k]] for k in keys], 0)

    def bone(self, name, parent, pos):
        self.parent[name] = parent
        self.joints[name] = np.asarray(pos, float)
        self.W[name] = np.zeros(len(self.v))

    def build(self):
        v, part = self.v, self.part
        x, y, z = v.T
        side = np.where(x >= 0, 1, -1)
        root = 89.0
        b = self.bone
        b("Hips", None, [0, root, 0]); b("Spine", "Hips", [0, root + 3, 0]); b("Chest", "Spine", [0, 117, 0])
        b("Neck", "Chest", [0, 148, -0.4]); b("Head", "Neck", [0, 154, 1.6])
        J = {
            ".R": ([-8.6, root, 0], [-10.2, 46, -3.8], [-10.9, 10, -11.8], [-17.6, 140.5, -0.8], [-23.5, 111, -0.4], [-25.8, 87, 1.0]),
            ".L": ([9.0, root, 0], [11.7, 46, -3.2], [14.2, 10, -9.6], [17.8, 140.5, -1.2], [22.8, 111, -0.8], [25.4, 87, 1.0]),
        }
        for t, q in J.items():
            for n, up, at in zip(("Thigh", "Shin", "Foot", "UpperArm", "Forearm", "Hand"), ("Hips", "Thigh" + t, "Shin" + t, "Chest", "UpperArm" + t, "Forearm" + t), q):
                b(n + t, up, at)
        for t in (".L", ".R"):
            b("Apron" + t, "Hips", self.joints["Thigh" + t]); b("Skirt" + t, "Hips", self.joints["Thigh" + t])
        H = lambda *k: self.p("Head", *k)
        b("Jaw", "Head", H("y0") - [0, -2, 7])
        for t, m in ((".R", ""), (".L", "'")):
            b("Brow" + t, "Head", H("r2" + m)); b("Lid" + t, "Head", H("l4" + m)); b("Cheek" + t, "Head", H("K2" + m)); b("Lip" + t, "Head", H("m2" + m))
        W = self.W
        tag = {-1: ".R", 1: ".L"}

        def give(sel, **w):
            for k, a in w.items():
                W[k.replace("_", ".")][sel] = np.broadcast_to(a, len(v))[sel]

        # legs
        leg = np.isin(part, ["Breeches", "Shins", "Boots"])
        a, f, w = mix(57, 35, y), mix(17, 7, y), mix(89, 76, y)
        for s, t in tag.items():
            q = leg & (side == s)
            W["Thigh" + t][q] = ((1 - a) * w)[q]; W["Shin" + t][q] = (a - f)[q]; W["Foot" + t][q] = f[q]
            W["Hips"][q] = ((1 - a) * (1 - w))[q]
            self.contact[t] = v[q & (y < 11)]
        # torso cloth, belt and skirt share one field so layers move together
        cloth = np.isin(part, ["Tunic", "Sleeves", "Collar", "Skirt", "Belt", "Keeper", "Belt tail", "Bell", "Cord"])
        yy = y.copy()
        yy[part == "Keeper"] = self.v[part == "Keeper", 1].mean()
        sk = mix(102, 77, yy) * np.isin(part, ["Skirt", "Belt", "Keeper", "Belt tail", "Tunic"])
        spin, chest = mix(91, 111, yy), mix(111, 124, yy)
        W["Hips"][cloth] = ((1 - spin) * (1 - sk))[cloth]; W["Spine"][cloth] = ((1 - sk) * spin * (1 - chest))[cloth]; W["Chest"][cloth] = ((1 - sk) * chest)[cloth]
        for s, t in tag.items():
            half = sk * mix(-11, 11, x * s)
            fr = mix(-11, 6, z)
            W["Apron" + t][cloth] = (half * fr)[cloth]; W["Skirt" + t][cloth] = (half * (1 - fr))[cloth]
        # arms
        fore, hand = mix(118, 104, y), mix(91.5, 83.5, y)
        arm = np.zeros(len(v))
        for i in np.where(part == "Tunic")[0]:
            arm[i] = SHOULDER.get(self.key[i], 0.0)
        q = part == "Sleeves"; arm[q] = 0.4 + 0.6 * mix(145.5, 136, y)[q]
        arm[np.isin(part, ["Arms", "Hands"])] = 1
        for k in W:
            W[k] *= 1 - arm
        for s, t in tag.items():
            q = arm * (side == s)
            W["UpperArm" + t] += q * (1 - fore); W["Forearm" + t] += q * (fore - hand); W["Hand" + t] += q * hand
        cloth_hand = np.isin(part, ["Sleeves", "Tunic"])
        assert max(W["Hand" + t][cloth_hand].max() for t in tag.values()) == 0
        self.face()

    def face(self):
        v, part, key, W = self.v, self.part, self.key, self.W
        x, y, z = v.T
        head = np.isin(part, ["Head", "Ears", "Hair", "Brows", "Eyes"])
        skin = part == "Head"
        W["Head"][head] = 1
        # throat blends from the skull down to the chest so the bob and the collar both stay put
        q = part == "Neck"; h, c = mix(149, 157.5, y), 1 - mix(142.5, 151, y)
        W["Head"][q] = (h * (1 - c))[q]; W["Neck"][q] = ((1 - h) * (1 - c))[q]; W["Chest"][q] = c[q]
        H = W["Head"]

        def take(bone, amount):
            a = np.clip(amount, 0, 1) * H
            W[bone] += a; H[:] -= a

        k0 = np.char.rstrip(key, "'")
        look = lambda table, own: np.array([table.get(k, 0.0) for k in k0]) * own
        jaw = {k: 0.92 for k in "y0 y1 y2 z0 z1 z2 g0 g1 t0 t1 cp cpm c0 c1 tc".split()}
        jaw.update(jw=0.8, j3=0.8, u0=0.75, g3=0.6, j2=0.5, g2=0.3, m2=0.4, M2=0.2, J2=0.12)
        take("Jaw", look(jaw, skin))
        lid = {**{k: 0.93 for k in "l1 l2 l4 l5 l6 o1 o2 o3 o4 o5".split()}, "k1": 0.2, "k2": 0.25, "k3": 0.25, "k4": 0.25, "k5": 0.2}
        for t, m, s in ((".R", "", -1), (".L", "'", 1)):
            own = skin & (side_of(key) == m)
            brow = look(dict(r1=0.8, r2=0.9, r3=0.8, b1=0.6, b2=0.75, b3=0.65, D3=0.2, D2=0.08), own)
            brow = np.maximum(brow, 0.9 * ((part == "Brows") & (x * s > 0)))
            take("Brow" + t, brow); take("Lid" + t, np.maximum(look(lid, own), self.shut(m)))
            take("Lip" + t, look(dict(m2=0.9, q1=0.5, q2=0.3, v1=0.5, v2=0.25, M1=0.45), own))
            take("Cheek" + t, look(dict(K2=0.9, K1=0.4, K3=0.6, B1=0.3, B2=0.35, B3=0.2, a1=0.1, M1=0.4, M2=0.2), own))

    def shut(self, m, travel=1.25, lap=0.055, lash=0.2):
        """Lid weights that land each upper-lash corner on the lower lid after the full downward travel (cm)."""
        P = lambda k: self.v[self.at["Head", k + m]]
        low = np.array([P(k) for k in ("e0", "w4", "w3", "w2", "w1", "e5")]); low = low[np.argsort(low[:, 0])]
        out = np.zeros(len(self.v))
        for ks, rise in ((("o1", "o2", "o3", "o4", "o5"), -lap), (("l1", "l2", "l4", "l5", "l6"), lash)):
            for k in ks:
                p = P(k); w = (p[1] - np.interp(p[0], low[:, 0], low[:, 1]) - rise) / travel
                assert w <= 1.0 or rise > 0, (k + m, w)
                out[self.at["Head", k + m]] = np.clip(w, 0, 1)
        return out

    def normalize(self):
        w = np.stack(list(self.W.values()), 1)
        assert np.isfinite(w).all() and (w > -1e-9).all()
        s = w.sum(1)
        assert np.allclose(s, 1, atol=1e-6), (s.min(), s.max(), set(self.part[abs(s - 1) > 1e-6]))
        i = np.argsort(-w, axis=1, kind="stable")[:, :4]
        self.dropped = 1 - np.take_along_axis(w, i, 1).sum(1)
        w = np.take_along_axis(w, i, 1)
        w[w < 0.004] = 0
        w /= w.sum(1, keepdims=True)
        i[w == 0] = 0
        self.j, self.w = i.astype("<u2"), w.astype("<f4")


def side_of(key):
    return np.where(np.char.endswith(key, "'"), "'", "")
