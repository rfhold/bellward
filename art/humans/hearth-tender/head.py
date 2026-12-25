"""Head, ears, eyes, neck and curls traced from the painting.

The painted head is turned a little further than the body, so everything here is
built in a head frame rotated by TURN and carried to the body frame at the end.
"""
import importlib.util
import os

import numpy as np

import kit as world

TURN = np.radians(6.0)
Q = np.array([[np.cos(TURN), 0, np.sin(TURN)], [0, 1, 0], [-np.sin(TURN), 0, np.cos(TURN)]])
_s = importlib.util.spec_from_file_location("kit_head", os.path.join(os.path.dirname(os.path.abspath(__file__)), "kit.py"))
kit = importlib.util.module_from_spec(_s)
_s.loader.exec_module(kit)
kit.R = Q.T @ world.R
kit.CENTER = world.CENTER @ Q
from_world = lambda p: np.asarray(p, float) @ Q
Part, at_depth, at_x, at_z, inside, project, sheet = kit.Part, kit.at_depth, kit.at_x, kit.at_z, kit.inside, kit.project, kit.sheet

# name: near pixel, far pixel, depth change from the symmetric fit. Far None is hidden and mirrored.
PAIR = dict(
    h1=((499, 90.5), (555, 92), 0), h2=((469, 106), (570, 105), 0.3),
    e1=((472.5, 108), (571.5, 108.5), 0.3), e2=((478, 136), (583, 141), 0), e3=((473, 154), (587, 150), 0.2), e4=((466, 171), (584.3, 170), 0.2), e5=((468, 197), (590.3, 197), 0), e6=((479, 228), (581.5, 235), 0), e7=((489, 263), (574, 260), 0),
    b2=((489.5, 138.3), (577, 138.3), 0.25), b3=((524, 140), (554.5, 140.5), 0.2), b4=((526, 149), (552, 149), 0.15), b5=((507, 148), (567, 147.7), -0.1), b6=((490, 149.8), (577.5, 148.8), -0.1),
    r1=((489, 147), (578, 146.4), 0.3), r2=((507, 144.6), (564, 145), 0.4), r3=((525.2, 145.8), (552.8, 146), 0.25),
    n1=((530.5, 165), (547.6, 165), 0), n2=((541, 201), (560, 201), 0), q2=((520.3, 165.5), (549.6, 168), -0.45),
    k1=((485, 165.5), (579.6, 166.8), -0.1), k2=((491.5, 159.7), (576.3, 160.5), -0.15), k3=((500, 156.9), (569.5, 156.7), -0.1), k4=((508, 157.8), (562.5, 157.7), -0.15), k5=((514, 162.2), (557, 162.6), -0.2), k6=((518.7, 170.5), (551.7, 170.5), -0.2),
    l0=((480, 171.2), (580.6, 171.2), 0), l1=((487.5, 165.7), (578.9, 166.4), 0.15), l2=((495.5, 162.5), (575, 162.6), 0.3), l3=((503.5, 161.7), (568, 160.9), 0.35), l4=((510.3, 162.8), (561, 161.9), 0.3), l5=((515, 167.2), (556, 166.3), 0.1), l6=((518.8, 173.6), (551.6, 173.6), -0.1),
    o0=((482.6, 171.7), (578.9, 171.6), 0), o1=((489, 168.2), (577.3, 168), 0.1), o2=((496, 165.6), (573.6, 165.3), 0.22), o3=((503.5, 164.8), (568, 163.6), 0.27), o4=((510.3, 165.8), (561, 164.7), 0.22), o5=((513.8, 169.4), (556.6, 168.9), 0.05), o6=((517.4, 173.8), (552.6, 173.5), -0.1),
    o7=((511.2, 176.6), (557, 176.2), 0), o8=((504, 177.9), (562.5, 178.1), 0.05), o9=((497, 177.7), (568, 178.4), 0.05), o10=((489, 175.4), (574.8, 176.9), 0),
    g1=((491, 184), (576.5, 182), 0), g2=((501, 188), (570, 187), 0), g3=((509.5, 185.5), (562, 184), 0), g4=((518.5, 176.6), (554.4, 177.6), -0.1),
    w1=((521.5, 182), (556, 182), -0.1), w2=((524, 191), (560.5, 190), 0), a2=((519.3, 203), (565.2, 200), -0.2), a1=((523, 205.5), (563.8, 202.3), 0.35), a3=((520.6, 209.3), (564, 208), -0.2),
    u1=((526, 209.6), (561.8, 207.7), 0), u2=((530.5, 206.8), (559.3, 205.4), 0), u3=((535.5, 206.8), (556, 207.6), 0.1), u4=((540.3, 211.3), (551.5, 213.2), 0.1), v1=((534, 214), (558.4, 214), 0),
    m1=((490, 205), (584.5, 205.5), 0), m2=((509.5, 207.6), (569, 208.5), 0), z1=((503, 222), (575, 221.5), 0),
    L1=((508.4, 237), (568, 236), 0), L2=((521.5, 233.6), (563.3, 232.3), 0.1), L3=((537, 227.8), (555.5, 228), 0), t1=((523, 235.8), (562, 235.4), 0), t2=((536, 235.2), (554, 235.3), 0), d1=((523, 238), (562, 237.7), 0), d2=((536, 237.7), (554, 237.6), 0),
    B1=((515.5, 240.4), (565.5, 240.2), 0), B2=((523.5, 245), (560.8, 244.6), 0), B3=((535, 247.3), (555.8, 247.3), 0), S1=((529, 251.6), (557.5, 250.2), 0), S2=((537, 254.4), (552.5, 253.8), 0),
    f1=((523, 261), (563, 261), 0), j2=((508, 271), (567, 267.5), 0), c1=((523, 277.6), (557, 276), 0),
    s2=((460, 139), None, -7.35), s3=((448, 154), None, -7.7), s4=((445, 189), None, -7.7), s5=((446.5, 226.5), None, -7.5), s6=((456, 191), None, -7.75), j1=((458, 251), None, -7.0), j3=((471, 257.5), None, -6.45),
)
MID = dict(h0=(535, 98), fo=(537.5, 121), gl=(541.2, 148.5), rt=(540, 165), nt=(550.3, 201.3), nb=(546, 213.3), v0=(547, 216.8), p0=(547, 229.6), tm=(545.7, 235.9), dm=(545.7, 238.4), Bm=(545.5, 247.4), Sm=(544.7, 254.5), fm=(544, 262), c0=(540, 278))
LOOP = "h0 h1 h2 s2 s3 s4 s5 j1 j3 e7 j2 c1 c0 fm Sm Bm dm tm p0 v0 nb nt rt gl fo".split()
REGION = dict(
    forehead="h0 h1 h2 e1 e2 e3 b2 b3 r3 b4 gl fo", glabella="gl b4 n1 rt", ridge="rt n1 n2 nt",
    temple="h2 e1 e2 e3 e4 e5 s6 s4 s3 s2", jawside="s4 s6 e5 e6 e7 j3 j1 s5",
    browtop="e3 b2 b3 r3 r2 r1", browlow="e3 r1 r2 r3 b4 b5 b6", socket="e3 b6 b5 k4 k3 k2 k1 l0 e4", deep="b5 b4 q2 k6 k5 k4", bridge="b4 n1 q2",
    lid="l0 k1 k2 k3 k4 k5 k6 l6 l5 l4 l3 l2 l1", lash="l0 l1 l2 l3 l4 l5 l6 o6 o5 o4 o3 o2 o1 o0",
    bag="o10 g1 g2 g3 g4 l6 o6 o7 o8 o9", noseside="q2 n1 n2 a1 w2 w1 g4 l6 k6", crease="w2 a1 a3 a2", undernose="a1 n2 nt nb u4 u3 u2 u1 a3", nostril="u1 u2 u3 u4", noseshade="a3 u1 u4 nb v0 v1",
    cheek="e4 l0 o0 o10 g1 g2 g3 g4 w1 w2 a2 m2 m1 e5", lower="e5 m1 m2 z1 L1 B1 B2 S1 f1 j2 e7 e6", muzzle="m2 a2 a3 v1 v0 p0 L3 L2 L1 z1",
    lipup="L1 L2 L3 p0 tm t2 t1", lipline="L1 t1 t2 tm dm d2 d1", liplow="L1 d1 d2 dm Bm B3 B2 B1", lipshade="B2 B3 Bm Sm S2 S1", chin="S1 S2 Sm fm c0 c1 j2 f1",
)
SKIN_KEYS = {k: v.split() for k, v in REGION.items()}
MAT = dict(browtop="brow", browlow="brow", lash="lash", lipup="lip", lipline="lipline", liplow="lip", nostril="nostril")
EYE = [f"o{i}" for i in range(11)]
LID = [("e3", "e4"), ("l0", "e4"), ("l0", "o0"), ("l6", "o6"), ("m2", "a2"), ("f1", "fm")]


def solve_pair(p, q):
    """Mirror-symmetric point whose two images land on p and q."""
    u = np.array([5.0, 160.0, 14.0])
    f = lambda u: np.r_[project(u * [-1, 1, 1])[:2] - p, project(u)[:2] - q]
    for _ in range(12):
        r = f(u)
        J = np.stack([(f(u + d) - r) / 1e-3 for d in np.eye(3) * 1e-3], 1)
        u = u - np.linalg.lstsq(J, r, rcond=None)[0]
    return u


def landmarks():
    near, far, uv = {}, {}, {}
    for n, px in MID.items():
        near[n] = far[n] = at_x(*px, 0.0)
        uv[n] = px
    for n, (p, q, k) in PAIR.items():
        uv[n] = p
        if q is None:
            near[n] = at_x(*p, k); far[n] = near[n] * [-1, 1, 1]
        else:
            z = solve_pair(np.array(p), np.array(q))[2] + k
            near[n], far[n] = at_z(*p, z), at_z(*q, z)
    return near, far, uv


def ring_edges(names):
    return list(zip(names, names[1:] + names[:1]))


def face():
    P = Part("Head")
    near, far, uv = landmarks()
    breaks = [list(e) for r in SKIN_KEYS.values() for e in ring_edges(r)] + [list(e) for e in LID]
    tris = sheet(uv, LOOP, breaks, [EYE])
    for n in near:
        P.add(near[n], n)
        if n in MID:
            P.key[n + "'"] = P.key[n]
        else:
            P.add(far[n], n + "'")
    for t in tris:
        c = np.mean([uv[k] for k in t], 0)
        tag = next((r for r, ns in SKIN_KEYS.items() if inside(c, [uv[k] for k in ns])), None)
        assert tag, (t, c)
        tag = "forehead" if tag == "glabella" else tag
        for m in ("", "'"):
            P.face([k + m for k in t], f"{MAT.get(tag, 'skin')}|{tag}{m if tag not in ('forehead', 'glabella', 'ridge', 'chin', 'lipup', 'lipline', 'liplow', 'lipshade', 'undernose', 'noseshade') else ''}")
    P.near, P.far = near, far
    back(P)
    return P


CROWN = dict(  # near half of the bare skull, head frame
    A1=(3.7, 174.2, 8.4), T1=(6.5, 171.8, 5.6), T2=(7.3, 168.5, 1.0), Bq=(4.3, 175.4, 2.2), Cq=(4.1, 173.4, -4.0), Dq=(4.4, 169.2, -6.6), Er=(7.4, 163.0, -1.2), Eq=(5.2, 162.8, -6.8), Fr=(6.9, 156.6, -0.6), Fq=(4.7, 155.6, -5.6),
)
CROWN0 = dict(A0=(174.9, 9.0), B0=(176.6, 2.4), C0=(174.6, -4.6), D0=(169.8, -7.9), E0=(163.0, -8.4), F0=(155.4, -7.0))
# neck rows: chin line first, then the painted edge of the jaw shadow, the throat, and a skirt under the tunic
RIM = "c0 c1 j2 e7 j3 j1 s5 Fr Fq F0".split()


def back(P):
    for n, p in CROWN.items():
        P.add(np.array(p) * [-1, 1, 1], n); P.add(p, n + "'")
    for n, (y, z) in CROWN0.items():
        P.add([0, y, z], n); P.key[n + "'"] = P.key[n]
    quads = "h0 h1 A1 A0|h1 h2 T1 A1|h2 s2 T1|s2 T2 T1|s2 s3 T2|s3 Er T2|s3 s4 Er|s4 s5 Fr Er|A0 A1 Bq B0|A1 T1 Bq|T1 T2 Bq|B0 Bq Cq C0|Bq T2 Cq|C0 Cq Dq D0|Cq T2 Dq|T2 Er Eq Dq|D0 Dq Eq E0|Er Fr Fq Eq|E0 Eq Fq F0"
    for m in ("", "'"):
        for f in quads.split("|"):
            P.face([k + m for k in f.split()], "skin|scalp")
    yy = lambda py: at_x(521, py, 0)[1]

    def cyl(a, rx, rz, zc, y):
        a = np.radians(a)
        return np.array([-rx * np.sin(a), y, zc + rz * np.cos(a)])

    ang = (0, 20, 40, 62, 82, 104, 124, 142, 162, 180)
    pys = (309, 308, 302, 291, 278, 262, 250, 262, 268, 270)
    U = [cyl(a, 6.35, 6.7, 3.6, yy(p)) for a, p in zip(ang, pys)]
    O = [cyl(a, 6.2, 6.5, 3.6, yy(p)) for a, p in zip(ang, (271, 270, 266, 256, 246, 236, 230, 246, 256, 258))]
    pys2 = (333, 331, 325, 316, 306, 299, 297, 296, 296, 296)
    V = [cyl(a, 6.5, 7.2 if a < 60 else 6.7, 3.5, yy(p)) for a, p in zip(ang, pys2)]
    # chest skin under the neckline, body frame
    X = [(0, 128.5, 15.6), (-2.6, 132.0, 13.6), (-6.4, 134.2, 11.6), (-8.6, 135.8, 8.4), (-10.6, 138.2, 4.6), (-12.2, 142.6, 0.4), (-11.4, 142.2, -3.0), (-9.0, 141.8, -5.6), (-5.0, 141.6, -7.0), (0, 141.6, -7.6)]
    for row, pts, tag in (("O", O, "under"), ("U", U, "under"), ("V", V, "neck"), ("X", X, "chest")):
        for m, s in (("", 1), ("'", -1)):
            for i, p in enumerate(pts):
                if i in (0, 9) and m:
                    P.key[f"{row}{i}'"] = P.key[f"{row}{i}"]
                    continue
                p = np.array(p) * [s, 1, 1]
                if row == "X" and m and 3 <= i <= 4:  # the far side of the neckline sits higher
                    p = p + [0.8, 1.1, 0]
                P.add(from_world(p) if row == "X" else p, f"{row}{i}{m}")
    rows = [RIM] + [[f"{r}{i}" for i in range(10)] for r in "OUVX"]
    for m in ("", "'"):
        for a, b, tag in zip(rows, rows[1:], ("under", "shadow", "", "")):
            for i in range(9):
                t = "skin|" + tag + m if tag and i < 6 else "skin"
                P.face([a[i] + m, a[i + 1] + m, b[i + 1] + m, b[i] + m], t)
    P.fan([P.key[f"X{i}"] for i in range(10)] + [P.key[f"X{i}'"] for i in range(8, 0, -1)], "skin")


def eyes(F):
    """Shallow almond eyeballs behind the lids; the lids cut the top and bottom of each iris."""
    P = Part("Eyes")
    for m, side, c, r in (("", 0, (503.7, 170.0), 9.3), ("'", 1, (566.8, 170.0), 7.9)):
        rim = np.array([PAIR[k][side] for k in EYE], float)
        pts = np.array([F.v[F.key[k + m]] for k in EYE])
        g = np.linalg.lstsq(np.c_[rim, np.ones(11)], pts[:, 2], rcond=None)[0]
        mid = rim.mean(0)

        def surf(p, lift=0.0):
            u = (np.asarray(p, float) - mid) / [19, 13]
            return at_z(*p, g @ [*p, 1] - 0.36 + 0.18 * max(0, 1 - u @ u) + lift)

        a = np.radians(np.arange(0, 360, 30))
        uv = {f"r{i}": tuple(mid + (q - mid) * [1.05, 1.55]) for i, q in enumerate(rim)}
        uv |= {f"i{i}": (c[0] + r * np.sign(np.cos(t)) * abs(np.cos(t)) ** 0.55, c[1] + 1.0 + (9.4 if np.sin(t) > 0 else 8.0) * np.sin(t)) for i, t in enumerate(a)}
        uv |= {f"p{i}": (c[0] + 0.3 + 0.5 * r * np.cos(t), c[1] + 4.6 * np.sin(t)) for i, t in enumerate(a)}
        rn, irn, pn = ([f"{k}{i}" for i in range(n)] for k, n in (("r", 11), ("i", 12), ("p", 12)))
        # the top sinks away so the closing lid passes in front of it
        ids = {k: P.add(surf(p, -0.28 - 0.25 * max(0, 166.5 - p[1]) if k[0] == "r" else -0.3 * max(0, 165.5 - p[1]))) for k, p in uv.items()}
        for t in sheet(uv, rn, [irn + irn[:1], pn + pn[:1]]):
            q = np.mean([uv[k] for k in t], 0)
            mat = "pupil" if inside(q, [uv[k] for k in pn]) else "iris" if inside(q, [uv[k] for k in irn]) else "sclera"
            P.face([ids[k] for k in t], f"{mat}|{mat}{m}")
        low = [P.add(surf(uv[k], -2.6)) for k in rn]
        P.strip([ids[k] for k in rn], low, "sclera", True); P.fan(low, "sclera")
    return P


def ears():
    """Ear plate traced under the curls, mirrored for the far side."""
    P = Part("Ears")
    out = dict(a=(446, 189, -7.6), b=(441, 177, -7.9), c=(428, 171, -8.9), d=(415, 174, -9.7), e=(410.5, 184, -10.0), f=(410.5, 205, -9.9), g=(419, 216, -9.3), h=(429, 226, -8.6), i=(437, 228, -8.1), j=(447, 226, -7.5))
    inn = dict(p=(423, 184, -8.7), q=(436, 197, -7.95), r=(439, 212, -7.9), s=(428.5, 205, -8.5), t=(420, 196, -9.0), o=(430, 197, -8.15))
    uv = {k: v[:2] for k, v in (out | inn).items()}
    br = [b.split() for b in ("p q r s t p", "o p", "o q", "o r", "o s", "o t", "p b", "q a", "r j", "s h", "t f")]
    tris = sheet(uv, list(out), br)
    for s, m in ((1, ""), (-1, "'")):
        f = {k: P.add(at_x(*v) * [s, 1, 1]) for k, v in (out | inn).items()}
        b = {}
        for k in out:
            q = at_x(*out[k]) + [0, 0, -1.1]
            b[k] = P.add(q * [s, 1, 1])
        g = {k: P.add((at_x(*out[k]) * [0, 1, 0] + [-6.6, 0, 1.2 + 0.35 * (at_x(*out[k])[2] - 1.2)]) * [s, 1, 1]) for k in out}
        for t in tris:
            c = np.mean([uv[k] for k in t], 0)
            deep = "o" in t
            P.face([f[k] for k in t], "skin_deep|concha" if deep else "skin|tragus" if inside(c, [uv[k] for k in "aqrj"]) else "skin|helix")
        n = list(out)
        for r0, r1 in ((f, b), (b, g)):
            P.strip([r0[k] for k in n], [r1[k] for k in n], "skin", True)
        P.fan([g[k] for k in n], "skin")
    return P


# Curl silhouette, painted facet corners and hairline. Third value lifts the point off the guide ellipsoid.
CURL = dict(
    N5=(427, 258, 0), N4=(418, 247, -0.5), N3=(404, 250, 0), N2=(375, 226, 0), F6=(376, 206.5, -1), F5=(368, 203.5, 0), F4=(350, 182, 0), F3=(349, 157, 0), F2=(348, 135, 0), F1=(386, 104, -0.6),
    L5=(393, 80, 0), L4=(396, 70, 0), L3=(411, 61, 0), L2=(430, 49, 0), L1=(456, 53, -0.6), T1=(471, 34, 0), T2=(509, 26, 0), T3=(526, 32, 0), T4=(561, 50, 0), T5=(573.5, 61, 0), T6=(576, 86, -0.6), R2=(592, 95, 0), R3=(603, 108, 0), R4=(604, 153, 0), R5=(586, 177.5, 0),
    T7=(476, 57, 1.6), T8=(513.5, 67, 2.2), T9=(547, 56, 1.8), L9=(473.5, 60, 0.6), L7=(398, 77, 1.0), L8=(433, 87, 1.4), L10=(441, 97, 0.0), L11=(432, 99.5, 0.2), L12=(407, 123, -1.0),
    C2=(438, 147, 1.6), F8=(400, 143.5, 0.6), F7=(363, 158, 1.2), F9=(371, 158, 1.4), G1=(416, 164, -0.4), G2=(420, 165, 0.2), F10=(374, 190, 0.8), F11=(378, 195, -0.6), M1=(394, 223, 1.0), M2=(403, 207, 0.0), M3=(428, 229, 0.6), R6=(589, 125, 1.4), R7=(583, 88, 0.2),
)
FRONT = dict(  # hairline rim: pixel and lift off the skin beneath
    f5=(578, 174, "e4'", -1.6), f4=(580, 152, "e3'", -1.4), f3=(577.5, 141, "e2'", -1.4), f2=(572.5, 126, "e2'", -1.3), f1=(568, 114, "e1'", -0.9),
    T13=(570, 104.5, "h2'", 0.05), T12=(555, 92.8, "h1'", 0.1), T10=(535, 98.3, "h0", 0.12), T11=(499, 91.2, "h1", 0.12), H2=(469.3, 106.2, "h2", 0.12), H3=(460.3, 139.5, "s2", 0.15), H4=(448.3, 154.2, "s3", 0.2), H5=(445.3, 188.7, "s4", 1.3), E0=(407.5, 180.5, None, 3.0),
    Ea=(411.5, 188, None, -1.4), Eb=(413, 207, None, -2.2), Ec=(431, 226, None, -2.6), Ed=(451, 228, None, -3.0), Ee=(453, 259.5, None, -3.0),
)
SIL = list(CURL)[:25]
FACET = dict(
    t1="T1 T2 T3 T9 T8 T7", t2="T7 T8 T10 T11 L9", t3="T8 T9 T10", t4="T9 T5 T12 T10", t5="T3 T4 T5 T9", t6="T5 T6 T12", t7="T6 T13 T12", t8="L1 T1 T7 L9",
    r1="T6 R7 R2 R3 R6 T13", r2="R3 R4 R6", r3="R6 R4 R5 f5 f4 f3 f2 f1 T13",
    l1="L1 L2 L3 L4 L5 L7 L8 L9", l2="L9 T11 H2 L10 L8", l3="L5 L7 L8 L10 L11 L12 F1", c1="L11 L10 H2 H3 C2 F8 L12", c2="F8 C2 H3 H4 G2 G1", c3="G1 G2 H4 H5 E0",
    f1="F1 F2 F7 F9 F8", f2="F1 L12 F8", f3="F2 F3 F7", f4="F3 F4 F7", f5="F7 F4 F10 F9", f6="F9 F10 F8", f7="F4 F5 F6 F11 F10", g1="F8 G1 E0 F6 F11 F10",
    n1="E0 F6 N2 M1", n2="N2 N3 M1", n3="E0 M1 M2 Ea", n4="M1 N3 N4 M3 Ec Eb M2", n5="M3 N4 N5 Ee Ed Ec",
)
HAIR_C, HAIR_R = np.array([0.0, 165.6, -0.8]), np.array([14.6, 15.2, 13.4])


def guide(px, py):
    """Camera depth of the guide ellipsoid under a pixel, or of its nearest limb."""
    a, b = at_depth(px, py, -40.0), at_depth(px, py, 40.0)
    o, d = (a - HAIR_C) / HAIR_R, (b - a) / HAIR_R
    A, B, K = d @ d, 2 * o @ d, o @ o - 1
    t = (-B + np.sqrt(max(B * B - 4 * A * K, 0))) / (2 * A)
    return -40.0 + 80.0 * t


def curl_points(F):
    px, dep, pin = {}, {}, set()
    for n, (x, y, k) in CURL.items():
        px[n] = (x, y); g = guide(x, y)
        dep[n] = (min(g, 2.0) if n in SIL else g) + k
    skin = {k: project(F.v[F.key[k]])[2] for k in ("h0", "h1", "h2", "s2", "s3", "s4", "h1'", "h2'", "e1'", "e2'", "e3'", "e4'")}
    ear = project(at_x(425, 200, -9.2))[2]
    for n, (x, y, k, up) in FRONT.items():
        px[n] = (x, y); dep[n] = (skin[k] if k else ear) + up; pin.add(n)
    return px, dep, pin


def hair(F):
    P = Part("Hair")
    px, dep, pin = curl_points(F)
    loop = SIL + list(FRONT)
    facets = {k: v.split() for k, v in FACET.items()}
    tris = sheet(px, loop, [list(e) for r in facets.values() for e in ring_edges(r)])
    tag = [next((r for r, ns in facets.items() if inside(np.mean([px[k] for k in t], 0), [px[k] for k in ns])), None) for t in tris]
    names = list(px); ix = {n: i for i, n in enumerate(names)}
    xy = np.array([px[n] for n in names], float); z0 = np.array([dep[n] for n in names])
    a, b = at_depth(*xy.T, -40.0), at_depth(*xy.T, 40.0)
    pos = lambda z: a + (b - a) * ((z + 40) / 80)[:, None]
    T = np.array([[ix[k] for k in t] for t in tris])
    n = kit.normals(pos(z0), T) @ kit.R
    T[n[:, 2] < 0] = T[n[:, 2] < 0][:, ::-1]
    col, cnt = kit.tones({i: p for i, p in enumerate(xy)}, T, lambda c: c[:, 0] - c[:, 2] < 30)
    lum = col @ [0.35, 0.5, 0.15]
    for r in facets:  # one tone per painted facet
        q = np.array([g == r for g in tag]) & (cnt > 0)
        if q.any():
            lum[q] = np.average(lum[q], weights=cnt[q])
    w = np.sqrt(np.minimum(cnt, 1500) / 150)
    sig = np.array([0.7 if n in SIL else 1.5 for n in names])
    z, _ = kit.relief(pos, z0, T, lum / 178.0, w, sig, steps=16, pin=np.array([n in pin for n in names]))
    v = dict(zip(names, pos(z)))
    for n in names:
        P.add(v[n], n)
    for t, g in zip(tris, tag):
        P.face(t, f"hair|{g}" if g else "hair")
    # hidden rim: far ear and nape
    hid = {}
    for n in ("H5", "E0", "Eb", "Ec", "Ee"):
        hid[n + "'"] = v[n] * [-1, 1, 1]
    hid["Ee'"] = np.array([5.4, v["Ee"][1] + 1.6, -4.6])
    hid["Y0"] = np.array([0.6, v["Ee"][1] + 1.2, -8.6])
    hid["Y1"] = np.array([-3.6, v["Ee"][1] + 1.0, -7.4])
    rim_b = ["H5'", "E0'", "Eb'", "Ec'", "Ee'", "Y0", "Y1"]
    # hidden curls: flat-topped boulders with sunk seams between them
    ax = -kit.R[:, 2]; ex = np.cross([0, 1, 0], ax); ex /= np.linalg.norm(ex); ey = np.cross(ax, ex)

    def chart(p):
        d = (np.asarray(p) - HAIR_C) / HAIR_R; d = d / np.linalg.norm(d)
        t = np.degrees(np.arccos(np.clip(d @ ax, -1, 1))); u = np.array([d @ ex, d @ ey])
        return tuple(t * u / max(np.linalg.norm(u), 1e-9))

    outline = [chart(v[n]) for n in SIL] + [chart(hid[n]) for n in rim_b] + [chart(v["Ee"])]
    pts, br = {}, []

    def polar(az, el, k):
        a_, e = np.radians([az, el])
        return HAIR_C + HAIR_R * k * [np.sin(a_) * np.cos(e), np.sin(e), np.cos(a_) * np.cos(e)]

    def clear(p, gap):
        q = np.array(chart(p)); o = np.array(outline)
        s, e = o, np.roll(o, -1, 0)
        t = np.clip(((q - s) * (e - s)).sum(1) / ((e - s) ** 2).sum(1), 0, 1)
        return inside(q, outline) and np.linalg.norm(s + (e - s) * t[:, None] - q, axis=1).min() > gap

    def apart(p):
        return all(np.linalg.norm(np.subtract(chart(p), chart(o))) > 9.5 for o in pts.values())

    for i, (az, el, r, spin) in enumerate(BOULDER):
        ring = []
        for j in range(5):
            t = np.radians(spin + 72 * j)
            p = polar(az + r * np.cos(t) / max(0.45, np.cos(np.radians(el))), el + r * np.sin(t), 1.0 + 0.012 * ((i * 3 + j * 5) % 5 - 2))
            if clear(p, 9) and apart(p):
                pts[f"k{i}{j}"] = p; ring.append(f"k{i}{j}")
        if len(ring) >= 4:
            br.append(ring + ring[:1])
    for i, (az, el) in enumerate(SEAM):
        p = polar(az, el, 0.885)
        if clear(p, 9) and apart(p):
            pts[f"s{i}"] = p
    painted = [CURL[n][:2] for n in SIL]
    for n, p in pts.items():  # hidden curls stay inside the painted outline and behind its limb
        u, w, dep_ = project(p)
        u = np.array([u, w])
        for _ in range(60):
            if inside(u + (u - [480, 140]) * 0.13, painted):
                break
            u = u + ([480, 140] - u) * 0.02
        pts[n] = at_depth(*u, min(dep_, -2.5))
    lp = SIL + rim_b + ["Ee"]
    uv = {n: chart(v[n] if n in v else hid[n]) for n in lp} | {n: chart(p) for n, p in pts.items()}
    for n, p in (hid | pts).items():
        P.add(p, n)
    for t in sheet(uv, lp, br):
        P.face(t, "hair")
    # inner cap, buried under the scalp
    rim = list(FRONT) + ["Ee_"][:0]
    ring = [P.key[n] for n in rim] + [P.key[n] for n in reversed(rim_b)]
    order = ["R5"] + rim + list(reversed(rim_b))
    c = np.array([0, 163.5, 1.0])
    inner = []
    for n in order:
        q = P.v[P.key[n]]
        k = 0.62 if n in ("R5", "f5", "f4", "f3", "f2", "f1") else 0.74
        p = c + (q - c) * k
        if q[1] > 163 and k > 0.7:  # tuck the front edge up under the curls
            p[1] = q[1] + 0.8
        inner.append(P.add(p))
    P.strip([P.key[n] for n in order], inner, "hair", True)
    P.fan(inner, "hair")
    return P


_A, _B, _C, _K = [(84, 40), (150, 42), (216, 38)], [(56, 2), (112, 2), (178, 2), (238, 0)], [(84, -36), (146, -36), (208, -36)], (150, 82)
BOULDER = [(*p, 23, 23 * i) for i, p in enumerate(_A + _B + _C)] + [(*_K, 14, 10)]


def _between(*ps):
    a = np.radians(np.array(ps, float))
    d = np.stack([np.sin(a[:, 0]) * np.cos(a[:, 1]), np.sin(a[:, 1]), np.cos(a[:, 0]) * np.cos(a[:, 1])], 1).sum(0)
    return np.degrees(np.arctan2(d[0], d[2])) % 360, np.degrees(np.arctan2(d[1], np.hypot(d[0], d[2])))


SEAM = [_between(r[i], _B[i], _B[i + 1]) for r in (_A, _C) for i in range(3)] + [_between(r[i], r[i + 1], _B[i + 1]) for r in (_A, _C) for i in range(2)] + [_between(_K, _A[i], _A[i + 1]) for i in range(2)]


def parts():
    F = face()
    out = [F, eyes(F), ears(), hair(F)]
    for p in out:
        p.v = [Q @ q for q in p.v]
    return out
