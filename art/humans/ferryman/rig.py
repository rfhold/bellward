"""Joints and skin weights for the traced parts. Works in centimetres on model.npz."""
import numpy as np


def mix(a, b, x):
    v = np.clip((x - a) / (b - a), 0.0, 1.0)
    return v * v * (3.0 - 2.0 * v)


SLEEVE = set("l1 l2 l3 l4 s3 s4 s5 s6 s7 s8 s9 sf i1 i2 c0 c1 c2 c3 r1 r2 r3 r4 r5 e2 e3 e4 q1 q2 q3 d0 d1 d2 d3 al bl cl dl el fl gl hl il jl ar br cr dr er fr gr hr ir jr".split())
SHOULDER = {"sh": 0.35, "r0": 0.35, "Bl": 0.4, "Br": 0.4, "Dl": 0.3, "Dr": 0.3, "ax": 0.45, "xx": 0.45, "ap": 0.3, "l1": 0.6, "s3": 0.85, "sf": 0.6, "r1": 0.45, "al": 0.8, "ar": 0.8, "i1": 0.8, "dl": 0.8, "dr": 0.8, "q1": 0.8, "t1": 0.15, "Al": 0.08, "Ar": 0.08}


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
        b("Neck", "Chest", [0, 153, 0.3]); b("Head", "Neck", [0, 159, 2.4])
        for t, s in ((".R", -1), (".L", 1)):
            b("Thigh" + t, "Hips", [s * 11.2, root, 0]); b("Shin" + t, "Thigh" + t, [s * 14.3, 46, -3.0]); b("Foot" + t, "Shin" + t, [s * 14.8, 10, -7.6])
            b("UpperArm" + t, "Chest", [s * 24.6, 145, -3.2]); b("Forearm" + t, "UpperArm" + t, [s * 32.4, 111, -3.6]); b("Hand" + t, "Forearm" + t, [s * 34.6, 87, 0.0])
        for t in (".L", ".R"):
            b("Apron" + t, "Hips", self.joints["Thigh" + t]); b("Skirt" + t, "Hips", self.joints["Thigh" + t])
        H = lambda *k: self.p("Head", *k)
        b("Jaw", "Head", H("l0b") - [0, -2, 7])
        for t, m in ((".R", ""), (".L", "'")):
            b("Brow" + t, "Head", H("R2" + m)); b("Lid" + t, "Head", H("e2" + m)); b("Cheek" + t, "Head", H("K2" + m)); b("Lip" + t, "Head", H("m2" + m))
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
            arm[i] = SHOULDER.get(k, 1.0 if k in SLEEVE else 0.0)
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
        head = np.isin(part, ["Head", "Ears", "Hair", "Brows", "Moustache", "Eyes"])
        skin = part == "Head"
        # neck column: face, scalp and jawline stay on the skull
        neckish = skin & ((key == "") | np.isin(key, ["u0", "u1", "u2", "u1'", "u2'", "X3", "X3'", "xF3", "xF3'", "xFn"]))
        h = np.where(neckish, 0.25 + 0.6 * mix(154, 160, y), 1.0)
        c = np.where(neckish, 1 - mix(145, 153.5, y), 0.0)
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
        for names, a in ((("l0b", "l1", "s0", "s1", "t0", "t1", "c0", "c1"), 0.92), (("l0", "w1", "j3"), 0.8), (("q0", "m1", "j2"), 0.5), (("m2", "G"), 0.25)):
            jaw[face & np.isin(k0, names)] = a
        jaw[np.isin(k0, ["u0", "u1"]) & skin] = 0.35
        take("Jaw", jaw)
        for t, m, s in ((".R", "", -1), (".L", "'", 1)):
            J = self.joints
            own = face & (side_of(key) == m)
            top = {"k1": 0.75, "k2": 0.85, "k3": 0.85, "k4": 0.75, "e1": 0.92, "e2": 0.92, "e3": 0.92, "e4": 0.9, "Uc": 0.3, "U2": 0.3, "k0": 0.3, "k5": 0.3, "e6": 0.2, "e7": 0.2, "e8": 0.15}
            lid = np.array([top.get(k, 0.0) for k in k0]) * own
            brow = np.array([{"R1": 0.8, "R1b": 0.75, "R2": 0.9, "R3": 0.6, "U1": 0.35, "U2": 0.45, "U3": 0.35, "Uc": 0.5, "D1": 0.15}.get(k, 0.0) for k in k0]) * own
            brow = np.maximum(brow, 0.9 * ((part == "Brows") & (x * s > 0)))
            ch = np.array([{"K1": 0.45, "K1b": 0.7, "K2": 0.9, "K5": 0.7, "K6": 0.6, "K3": 0.6, "B2": 0.3, "B1": 0.25, "B3": 0.2, "a1": 0.15, "a3": 0.2, "M1": 0.3, "M2": 0.3}.get(k, 0.0) for k in k0]) * own
            lip = np.array([{"L1": 0.5, "M1": 0.6, "m2": 0.7, "m1": 0.35, "M2": 0.5}.get(k, 0.0) for k in k0]) * own
            q = part == "Moustache"
            lip = np.where(q, 0.85 * mix(0.3, 4.0, x * s), lip)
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
