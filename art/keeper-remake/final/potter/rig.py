"""Joints and skin weights for the traced parts. Works in centimetres on model.npz."""
import numpy as np


def mix(a, b, x):
    v = np.clip((x - a) / (b - a), 0.0, 1.0)
    return v * v * (3.0 - 2.0 * v)


BACK = {"a": 0.8, "b": 1.0, "c": 1.0, "d": 0.8, "e": 1.0, "f": 1.0, "g": 1.0, "h": 1.0, "i": 1.0, "j": 1.0, "A": 0.08, "B": 0.4, "D": 0.3}
SHOULDER = {"Ta": 0.1, "Tb": 0.2, "Lb": 0.45, "Lc": 0.75, "Ls1": 0.75, "Tap": 0.4, "Lx": 0.8, "S1": 0.15, "Rap": 0.4, "Rb": 0.65, "Rd": 0.4, "Re": 0.7, "R1": 0.1, "R2": 0.25, "R4": 0.4, "R5": 0.75, "Rj": 0.8, "E1": 0.15}


def sleeve(key):
    """Share of a tunic point carried by the arm."""
    if key in SHOULDER:
        return SHOULDER[key]
    if len(key) == 2 and key[1] in "lr" and key[0] in "abcdefghijABCDEFGHIJKL":
        return BACK.get(key[0], 0.0)
    return 1.0 if key[:1] in ("L", "R") and key not in ("Ll", "Lr") else 0.0


class Body:
    def __init__(self, path):
        d = np.load(path)
        self.v, self.f, self.mat, self.fpart = d["v"], d["f"], d["m"], d["n"]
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
        b("Neck", "Chest", [0, 150, 2.0]); b("Head", "Neck", [0, 156, 4.5])
        for t, hip, knee, foot, arm, elbow, wrist in (
            (".R", [-10.6, root, 0], [-15.9, 46, -2.2], [-17.3, 10, -3.6], [-23.2, 142, -1.0], [-30.4, 111, -0.7], [-33.2, 88, 2.4]),
            (".L", [10.2, root, 0], [12.9, 46, -2.6], [13.8, 10, -6.2], [23.2, 142, -1.2], [29.0, 111, -0.6], [32.0, 88, 2.8]),
        ):
            b("Thigh" + t, "Hips", hip); b("Shin" + t, "Thigh" + t, knee); b("Foot" + t, "Shin" + t, foot)
            b("UpperArm" + t, "Chest", arm); b("Forearm" + t, "UpperArm" + t, elbow); b("Hand" + t, "Forearm" + t, wrist)
        for t in (".L", ".R"):
            b("Apron" + t, "Hips", self.joints["Thigh" + t]); b("Skirt" + t, "Hips", self.joints["Thigh" + t])
        H = lambda *k: self.p("Head", *k)
        b("Jaw", "Head", H("Mma") - [0, -2, 9])
        for t, m in ((".R", ""), (".L", "'")):
            b("Brow" + t, "Head", H("R2" + m)); b("Lid" + t, "Head", H("e2" + m)); b("Cheek" + t, "Head", H("C2" + m)); b("Lip" + t, "Head", H("P2" + m))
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
        cloth = np.isin(part, ["Tunic", "Collar", "Skirt", "Belt", "Buckle", "Belt tail", "Bell", "Cord"])
        yy = y.copy()
        yy[part == "Buckle"] = self.v[part == "Buckle", 1].mean()
        sk = mix(102, 77, yy) * np.isin(part, ["Skirt", "Belt", "Buckle", "Belt tail", "Tunic"])
        spin, chest = mix(91, 111, yy), mix(110, 124, yy)
        W["Hips"][cloth] = ((1 - spin) * (1 - sk))[cloth]; W["Spine"][cloth] = ((1 - sk) * spin * (1 - chest))[cloth]; W["Chest"][cloth] = ((1 - sk) * chest)[cloth]
        for s, t in tag.items():
            half = sk * mix(-11, 11, x * s)
            fr = mix(-11, 6, z)
            W["Apron" + t][cloth] = (half * fr)[cloth]; W["Skirt" + t][cloth] = (half * (1 - fr))[cloth]
        # arms
        fore, hand = mix(118, 104, y), mix(91.5, 83.5, y)
        arm = np.zeros(len(v))
        for i in np.where(part == "Tunic")[0]:
            k = self.key[i]
            arm[i] = sleeve(str(k))
        cap = (part == "Tunic") & (self.key == "") & (abs(x) > 24)
        arm[cap] = 1
        arm[np.isin(part, ["Cuffs", "Arms", "Hands"])] = 1
        for k in W:
            W[k] *= 1 - arm
        for s, t in tag.items():
            q = arm * (side == s)
            W["UpperArm" + t] += q * (1 - fore); W["Forearm" + t] += q * (fore - hand); W["Hand" + t] += q * hand
        cloth_hand = np.isin(part, ["Cuffs", "Tunic"])
        assert max(W["Hand" + t][cloth_hand].max() for t in tag.values()) == 0
        self.face()

    def face(self):
        v, part, key, W = self.v, self.part, self.key, self.W
        x, y, z = v.T
        head, neck, skin = np.isin(part, ["Head", "Ears", "Brows", "Eyes"]), part == "Neck", part == "Head"
        W["Head"][head] = 1
        c = 1 - mix(143, 152, y); h = 0.9 * mix(151, 160, y)
        W["Chest"][neck] = c[neck]; W["Head"][neck] = ((1 - c) * h)[neck]; W["Neck"][neck] = ((1 - c) * (1 - h))[neck]
        H = W["Head"]

        def take(bone, amount):
            a = np.clip(amount, 0, 1) * H
            W[bone] += a; H[:] -= a

        k0 = np.char.rstrip(key, "'")
        table = lambda own, **w: np.array([w.get(str(k), 0.0) for k in k0]) * own
        take("Jaw", table(skin, Mmb=0.95, Ob=0.95, Mll=0.95, Q1=0.7, Q2=0.95, Ms=0.95, G6=0.95, G5=0.95, G4=0.9, G3=0.7, G2=0.55, X1=0.9, Mt=0.95, Mc=0.95, Mu=0.95, H4=0.95, H5=0.95, H2=0.9, H1=0.8, J1=0.75, J2=0.8, D2=0.5, P2=0.3, D7=0.2, Ua=0.4, Ub=0.4, J0=0.12))
        for t, m, s in ((".R", "", -1), (".L", "'", 1)):
            own = skin & (side_of(key) == m)
            brow = table(own, R1=0.85, R2=0.9, U1=0.8, U2=0.8, B4=0.55, A3=0.12, c2=0.2, c3=0.25, c4=0.25)
            take("Brow" + t, np.maximum(brow, 0.9 * ((part == "Brows") & (x * s > 0))))
            take("Lid" + t, table(own, k1=0.63, k2=0.93, k3=0.93, k4=0.58, e1=0.70, e2=0.99, e3=0.99, e4=0.64, c1=0.14, c2=0.28, c3=0.32, c4=0.26, c5=0.12, k0=0.03, k5=0.03))
            take("Lip" + t, table(own, P2=0.8, D7=0.75, D9=0.45, D8=0.5, D1=0.6, D4=0.5, D5=0.35, Oa=0.35, L3=0.4, G2=0.35, D2=0.3))
            take("Cheek" + t, table(own, C2=0.9, C1=0.45, L2=0.7, L3=0.5, C3=0.55, N4=0.2, N3=0.15, g2=0.25, g3=0.3, g4=0.25, C0=0.2, D4=0.2))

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
