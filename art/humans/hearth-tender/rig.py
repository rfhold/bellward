"""Joints and skin weights for the traced parts. Works in centimetres on model.npz."""
import numpy as np


def mix(a, b, x):
    v = np.clip((x - a) / (b - a), 0.0, 1.0)
    return v * v * (3.0 - 2.0 * v)


SLEEVE = set("l2 l3 l4 l5 l6 s1 s2 s3 s4 s5 s6 s7 s8 i1 i2 i3 i4 r2 r3 r4 r5 r6 r7 r8 r9 q0 q1 q2 q3 q4 bl cl dl el fl gl hl il jl br cr dr er fr gr hr ir jr".split())
BACK = set("al ar bl br cl cr dl dr el er fl fr gl gr hl hr il ir jl jr".split())
SHOULDER = {"l1": 0.45, "sh": 0.35, "cap": 0.5, "r0": 0.4, "r1": 0.5, "l2": 0.85, "r2": 0.85, "s1": 0.85, "s5": 0.8, "r3": 0.85, "ax": 0.5, "ch3": 0.28, "fold": 0.12, "Bl": 0.4, "Br": 0.4, "Dl": 0.3, "Dr": 0.3, "al": 0.8, "ar": 0.8, "dl": 0.85, "dr": 0.85, "i1": 0.9, "q4": 0.9, "Al": 0.08, "Ar": 0.08}

LID_DROP = 1.95  # cm a lid bone travels to shut the eye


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
        b("Neck", "Chest", [0, 144, 1.6]); b("Head", "Neck", [0.4, 150, 4.4])
        for t, s, hip, knee, foot, arm, elbow, wrist in ((".R", -1, -9.6, -11.6, -13.4, (-20.4, 137.5, -1.6), (-27.2, 112, -0.6), (-31.4, 86, 1.6)), (".L", 1, 12.2, 13.9, 16.8, (21.6, 137.5, -1.6), (28.8, 112, -1.2), (33.2, 86, 1.4))):
            b("Thigh" + t, "Hips", [hip, root, 0]); b("Shin" + t, "Thigh" + t, [knee, 46, -2.4]); b("Foot" + t, "Shin" + t, [foot, 10, -7.6])
            b("UpperArm" + t, "Chest", arm); b("Forearm" + t, "UpperArm" + t, elbow); b("Hand" + t, "Forearm" + t, wrist)
        for t in (".L", ".R"):
            b("Apron" + t, "Hips", self.joints["Thigh" + t]); b("Skirt" + t, "Hips", self.joints["Thigh" + t])
        H = lambda *k: self.p("Head", *k)
        b("Jaw", "Head", H("dm") - [0, -2, 7])
        for t, m in ((".R", ""), (".L", "'")):
            b("Brow" + t, "Head", H("r2" + m)); b("Lid" + t, "Head", H("l3" + m)); b("Cheek" + t, "Head", H("m2" + m)); b("Lip" + t, "Head", H("L1" + m))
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
        cloth = np.isin(part, ["Tunic", "Skirt", "Belt", "Buckle", "Belt tail", "Bell"])
        yy = y.copy()
        yy[part == "Buckle"] = self.v[part == "Buckle", 1].mean()
        sk = mix(101, 77, yy) * np.isin(part, ["Skirt", "Belt", "Buckle", "Belt tail", "Tunic"])
        spin, chest = mix(91, 111, yy), mix(110, 124, yy)
        W["Hips"][cloth] = ((1 - spin) * (1 - sk))[cloth]; W["Spine"][cloth] = ((1 - sk) * spin * (1 - chest))[cloth]; W["Chest"][cloth] = ((1 - sk) * chest)[cloth]
        for s, t in tag.items():
            half = sk * mix(-11, 11, x * s)
            fr = mix(-11, 6, z)
            W["Apron" + t][cloth] = (half * fr)[cloth]; W["Skirt" + t][cloth] = (half * (1 - fr))[cloth]
        # arms
        fore, hand = mix(119, 103, y), mix(90, 82, y)
        arm = np.zeros(len(v))
        for i in np.where(part == "Tunic")[0]:
            k = self.key[i]
            arm[i] = SHOULDER.get(k, 1.0 if k in SLEEVE else 0.0)
        cap = (part == "Tunic") & (self.key == "") & (abs(x) > 20) & (y < 118)
        arm[cap] = 1
        arm[np.isin(part, ["Arms", "Thumbs"])] = 1
        for k in W:
            W[k] *= 1 - arm
        for s, t in tag.items():
            q = arm * (side == s)
            W["UpperArm" + t] += q * (1 - fore); W["Forearm" + t] += q * (fore - hand); W["Hand" + t] += q * hand
        cloth_hand = np.isin(part, ["Tunic"])
        assert max(W["Hand" + t][cloth_hand].max() for t in tag.values()) == 0
        self.face()

    def face(self):
        v, part, key, W = self.v, self.part, self.key, self.W
        x, y, z = v.T
        head = np.isin(part, ["Head", "Ears", "Hair", "Eyes"])
        skin = part == "Head"
        k0 = np.char.rstrip(key, "'")
        ring = np.array([k[:1] if k[1:].isdigit() else "" for k in k0])
        neck = skin & (np.isin(ring, list("OUVX")) | (key == ""))
        ring[skin & (key == "")] = "X"
        hw = np.select([ring == "O", ring == "U", ring == "V", ring == "X"], [0.85, 0.5, 0.05, 0.0], 1.0)
        cw = np.select([ring == "V", ring == "X"], [0.45, 1.0], 0.0)
        h, c = np.where(neck, hw, 1.0), np.where(neck, cw, 0.0)
        W["Head"][head] = h[head]; W["Chest"][head] = c[head]; W["Neck"][head] = (1 - h - c)[head]
        H = W["Head"]

        def take(bone, amount):
            a = np.clip(amount, 0, 1) * H
            W[bone] += a; H[:] -= a

        face = skin & ~neck
        jaw = np.zeros(len(v))
        for names, a in (("dm d1 d2 B1 B2 B3 Bm S1 S2 Sm f1 fm c0 c1", 0.92), ("j2", 0.8), ("e7", 0.4), ("L1", 0.35), ("j3", 0.25)):
            jaw[face & np.isin(k0, names.split())] = a
        jaw[np.isin(k0, ["O0", "O1", "O2"]) & skin] = 0.4
        take("Jaw", jaw)
        tables = dict(
            Lid=dict(k1=0.04, k2=0.1, k3=0.12, k4=0.1, k5=0.05, l0=0.2, l1=0.85, l2=0.92, l3=0.92, l4=0.92, l5=0.8, l6=0.1, o1=0.9, o2=0.95, o3=0.95, o4=0.95, o5=0.85, ),
            Brow=dict(b2=0.85, b3=0.8, b4=0.7, b5=0.85, b6=0.8, r1=0.9, r2=0.9, r3=0.8, e3=0.5, k2=0.1, k3=0.15, k4=0.1, e2=0.15),
            Cheek=dict(m1=0.7, m2=0.75, e5=0.5, g1=0.35, g2=0.4, g3=0.3, z1=0.5, e4=0.15, a2=0.15, e6=0.35),
            Lip=dict(L1=0.8, L2=0.7, L3=0.4, t1=0.6, t2=0.35, d1=0.5, d2=0.3, B1=0.5, z1=0.5, B2=0.2),
        )
        for t, m in ((".R", ""), (".L", "'")):
            own = face & (side_of(key) == m)
            low = np.array(sorted((self.p("Head", k + m)[:2] for k in ("o0", "o10", "o9", "o8", "o7", "o6")), key=lambda q: q[0]))
            for k, over in (("l1", -0.12), ("l2", -0.16), ("l3", -0.18), ("l4", -0.16), ("l5", -0.12), ("o1", 0.09), ("o2", 0.06), ("o3", 0.06), ("o4", 0.06), ("o5", 0.05)):
                q = self.p("Head", k + m)  # shut lids: LID_DROP lands the lash exactly on the lower rim
                tables["Lid"][k] = float(np.clip((q[1] - np.interp(q[0], *low.T) + over) / LID_DROP, 0, 1))
            for bone in ("Lid", "Brow", "Lip", "Cheek"):
                take(bone + t, np.array([tables[bone].get(k, 0.0) for k in k0]) * own)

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
