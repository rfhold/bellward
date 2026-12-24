"""Joints and skin weights for the traced parts. Works in centimetres on model.npz."""
import numpy as np


def mix(a, b, x):
    v = np.clip((x - a) / (b - a), 0.0, 1.0)
    return v * v * (3.0 - 2.0 * v)


ARMHOLE = dict(aS=0.35, aC=0.4, aF=0.3, aI=0.45, aQ=0.45, aB=0.4, aA=0.35, bS=0.35, bC=0.4, bF=0.3, bI=0.45, bQ=0.45, bB=0.4, bA=0.35)
SLEEVE = {f"r{i}{k}{t}" for i in range(5) for k in "ocfiqba" for t in ("", "'")}


class Body:
    def __init__(self, path):
        d = np.load(path)
        self.v, self.f, self.mat, self.fpart = d["v"], d["f"], d["m"], d["n"]
        self.given = d["given"]
        self.part, self.key, self.base, self.tint, self.nrm = d["part"], d["key"], d["base"], d["tint"], d["nrm"]
        self.at = {(p, k): i for i, (p, k) in enumerate(zip(self.part, self.key)) if k}
        self.joints, self.parent, self.W, self.contact = {}, {}, {}, {}
        self.build()
        self.normalize()
        self.main = ~np.isin(self.part, ["Breeches", "Shins", "Boots"])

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
        b("Neck", "Chest", [0, 147, 1.1]); b("Head", "Neck", [0, 153, 3.1])
        limb = {
            ".R": ([-9.4, root, 0], [-13.9, 46, -1.5], [-14.8, 10, -8.6], [-20.1, 140, 0.6], [-26.9, 111, -0.6], [-31.6, 87, 2.4]),
            ".L": ([11.0, root, 0], [15.0, 46, -1.0], [16.4, 10, -8.6], [19.5, 140, 0.6], [26.4, 111, -0.6], [31.8, 87, 2.0]),
        }
        for t, q in limb.items():
            for (n, up), p in zip((("Thigh", "Hips"), ("Shin", "Thigh"), ("Foot", "Shin"), ("UpperArm", "Chest"), ("Forearm", "UpperArm"), ("Hand", "Forearm")), q):
                b(n + t, up if up in ("Hips", "Chest") else up + t, p)
        for t in (".L", ".R"):
            b("Apron" + t, "Hips", self.joints["Thigh" + t]); b("Skirt" + t, "Hips", self.joints["Thigh" + t])
        H = lambda *k: self.p("Head", *k)
        b("Jaw", "Head", H("Jm") - [0, -4, 7])
        for t, m in ((".R", ""), (".L", "'")):
            b("Brow" + t, "Head", H("b2" + m)); b("Lid" + t, "Head", H("e3" + m)); b("Cheek" + t, "Head", H("K1" + m)); b("Lip" + t, "Head", H("m1" + m))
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
        cloth = np.isin(part, ["Tunic", "Skirt", "Belt", "Keeper", "Belt tail", "Bell", "Cord"])
        yy = y.copy()
        yy[part == "Keeper"] = self.v[part == "Keeper", 1].mean()
        sk = mix(102, 77, yy) * np.isin(part, ["Skirt", "Belt", "Keeper", "Belt tail", "Tunic"])
        spin, chest = mix(91, 111, yy), mix(110, 124, yy)
        W["Hips"][cloth] = ((1 - spin) * (1 - sk))[cloth]; W["Spine"][cloth] = ((1 - sk) * spin * (1 - chest))[cloth]; W["Chest"][cloth] = ((1 - sk) * chest)[cloth]
        for s, t in tag.items():
            half = sk * mix(-11, 11, x * s)
            fr = mix(-11, 6, z)
            W["Apron" + t][cloth] = (half * fr)[cloth]; W["Skirt" + t][cloth] = (half * (1 - fr))[cloth]
        # arms
        fore, hand = mix(118, 104, y), mix(91.5, 83.5, y)
        for i in np.where(part == "Tunic")[0]:
            cap = self.key[i] == "" and abs(x[i]) > 20 and y[i] < 118
            if cap or self.key[i] in SLEEVE and self.key[i][1] in "234":
                fore[i] = 0.64  # the whole hem turns as one ring
        arm = np.zeros(len(v))
        for i in np.where(part == "Tunic")[0]:
            k = self.key[i]
            arm[i] = ARMHOLE.get(k, 1.0 if k in SLEEVE or (k == "" and abs(x[i]) > 20 and y[i] < 118) else 0.0)
        arm[np.isin(part, ["Arms", "Hands"])] = 1
        for k in W:
            W[k] *= 1 - arm
        for s, t in tag.items():
            q = arm * (side == s)
            W["UpperArm" + t] += q * (1 - fore); W["Forearm" + t] += q * (fore - hand); W["Hand" + t] += q * hand
        cloth_hand = part == "Tunic"
        assert max(W["Hand" + t][cloth_hand].max() for t in tag.values()) == 0
        self.face()

    def face(self):
        v, part, key, W = self.v, self.part, self.key, self.W
        x, y, z = v.T
        head = np.isin(part, ["Head", "Ears", "Hair", "Eyes"])
        skin = part == "Head"
        # neck column: face, scalp and jawline stay on the skull
        neckish = skin & ((key == "") | np.char.startswith(key, "N") & np.isin(np.char.str_len(key), [4, 5]))
        h = np.where(neckish, 0.25 + 0.6 * mix(154, 160, y), 1.0)
        c = np.where(neckish, 1 - mix(147.5, 154, y), 0.0)
        W["Head"][head] = (h * (1 - c))[head]; W["Neck"][head] = ((1 - h) * (1 - c))[head]; W["Chest"][head] = c[head]
        low = neckish & (y < 152)
        W["Head"][low] = 0; W["Neck"][low] = 1 - c[low]
        H = W["Head"]

        def take(bone, amount):
            a = np.clip(amount, 0, 1) * H
            W[bone] += a; H[:] -= a

        face = skin & ~neckish
        k0 = np.char.rstrip(key, "'")
        jaw = np.zeros(len(v))
        for names, a in ((("l2", "l2m", "c1", "c2", "c1m", "dm", "J", "Jm", "U1", "Um"), 0.92), (("l1", "F4"), 0.7), (("K4",), 0.55), (("m4", "m4m"), 0.4), (("m3", "U2"), 0.35), (("m0", "G"), 0.2)):
            jaw[face & np.isin(k0, names)] = a
        take("Jaw", jaw)
        for t, m, s in ((".R", "", -1), (".L", "'", 1)):
            J = self.joints
            own = face & (side_of(key) == m)
            pick = lambda **w: np.array([w.get(k, 0.0) for k in k0]) * own
            lid = pick(k0=0.3, k1=0.8, k2=0.88, k3=0.9, k4=0.88, k5=0.8, k6=0.3, e0=0.1, e1=0.88, e2=0.92, e3=0.92, e4=0.92, e5=0.7, u1=0.2, u2=0.2)
            brow = pick(b0=0.7, b1=0.85, b2=0.9, b3=0.9, b4=0.8, b5=0.75, b6=0.8, b7=0.85, u0=0.3, u1=0.4, u2=0.4, u3=0.35, f1=0.15, n0=0.1)
            ch = pick(K0=0.5, K1=0.9, K2=0.6, K3=0.45, g0=0.15, g1=0.45, g2=0.55, g3=0.35, a2=0.15, F1=0.15, F2=0.1)
            lip = pick(m0=0.6, m1=0.7, m2=0.45, m3=0.35, l1=0.3, K2=0.2)
            take("Brow" + t, brow); take("Lid" + t, lid); take("Lip" + t, lip); take("Cheek" + t, ch)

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
