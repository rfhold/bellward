"""Shared data code for Part B: GLB reading, game poses and Keeper skinning. glTF axes, metres. Needs only numpy."""
import json, struct, sys
from pathlib import Path
import numpy as np

HERE = Path(__file__).resolve().parent
G = HERE.parents[2]
WORK = Path.home() / ".cache/bellward-art/fit-carried"
KEEPERS = ["reed-cutter", "potter", "drover", "ferryman", "ratcatcher", "hearth-keeper"]
TYPES = {"b": np.int8, "B": np.uint8, "H": np.uint16, "I": np.uint32, "f": np.float32}


class Glb:
    def __init__(self, path):
        b = Path(path).read_bytes(); n = struct.unpack_from("<I", b, 12)[0]
        self.path, self.j, self.bin = Path(path), json.loads(b[20:20 + n]), b[28 + n:]

    def acc(self, i):
        a = self.j["accessors"][i]; v = self.j["bufferViews"][a["bufferView"]]
        t = {5120: "i1", 5121: "u1", 5122: "<i2", 5123: "<u2", 5125: "<u4", 5126: "<f4"}[a["componentType"]]
        k = {"SCALAR": 1, "VEC2": 2, "VEC3": 3, "VEC4": 4, "MAT4": 16}[a["type"]]; w = np.dtype(t).itemsize * k
        s = v.get("byteStride", w); o = v.get("byteOffset", 0) + a.get("byteOffset", 0)
        d = np.frombuffer(self.bin, np.uint8, s * (a["count"] - 1) + w, o)
        d = np.lib.stride_tricks.as_strided(d, (a["count"], w), (s, 1)).copy()
        return d.view(t).reshape(a["count"], k) if k > 1 else d.view(t).reshape(-1)

    def world(self):
        """World matrix of every node."""
        n = self.j["nodes"]; par = {c: i for i, x in enumerate(n) for c in x.get("children", [])}; out = {}

        def get(i):
            if i not in out:
                x = n[i]
                if "matrix" in x: m = np.array(x["matrix"], float).reshape(4, 4).T
                else: m = trs(x.get("translation", (0, 0, 0)), x.get("rotation", (0, 0, 0, 1)), x.get("scale", (1, 1, 1)))
                out[i] = get(par[i]) @ m if i in par else m
            return out[i]
        return [get(i) for i in range(len(n))]

    def parts(self):
        """Every primitive: node index, name, world matrix, positions as stored, triangles, colour, joints and weights by name."""
        W = self.world(); r = []
        for i, x in enumerate(self.j["nodes"]):
            if "mesh" not in x: continue
            for p in self.j["meshes"][x["mesh"]]["primitives"]:
                a = p["attributes"]; m = self.j.get("materials", [{}])[p.get("material", 0)] if self.j.get("materials") else {}
                q = dict(node=i, name=x.get("name", ""), world=W[i], p=self.acc(a["POSITION"]).astype(float), f=self.acc(p["indices"]).astype(int).reshape(-1, 3), col=m.get("pbrMetallicRoughness", {}).get("baseColorFactor", [1, 1, 1, 1]), extras=p.get("extras", {}))
                if "JOINTS_0" in a:
                    names = [self.j["nodes"][k]["name"] for k in self.j["skins"][x["skin"]]["joints"]]
                    q.update(j=self.acc(a["JOINTS_0"]).astype(int), w=self.acc(a["WEIGHTS_0"]).astype(float), joints=names)
                r.append(q)
        return r


def quat(q):
    x, y, z, w = q
    return np.array([[1 - 2 * (y * y + z * z), 2 * (x * y - z * w), 2 * (x * z + y * w)], [2 * (x * y + z * w), 1 - 2 * (x * x + z * z), 2 * (y * z - x * w)], [2 * (x * z - y * w), 2 * (y * z + x * w), 1 - 2 * (x * x + y * y)]])


def trs(t, r, s):
    m = np.eye(4); m[:3, :3] = quat(r) * np.asarray(s, float); m[:3, 3] = t
    return m


def unit(v):
    v = np.asarray(v, float); return v / np.linalg.norm(v)


def arc(a, b):
    """Shortest turn from a to b as a matrix."""
    a, b = unit(a), unit(b); v, c = np.cross(a, b), a @ b
    K = np.array([[0, -v[2], v[1]], [v[2], 0, -v[0]], [-v[1], v[0], 0]])
    return np.eye(3) + K + K @ K / max(1 + c, 1e-9)


def turn(axis, deg):
    x, y, z = unit(axis) * np.sin(np.radians(deg) / 2); return quat((x, y, z, np.cos(np.radians(deg) / 2)))


def between(A, B, t):
    """Turn a share t of the way from rotation A to B, as glam's slerp does."""
    D = B @ A.T; c = np.clip((np.trace(D) - 1) / 2, -1, 1); an = np.arccos(c)
    if an < 1e-7: return A
    ax = np.array([D[2, 1] - D[1, 2], D[0, 2] - D[2, 0], D[1, 0] - D[0, 1]])
    return turn(ax, np.degrees(an) * t) @ A


def basis(side, up):
    y = unit(up); z = unit(np.cross(side, y)); return np.stack([np.cross(y, z), y, z], 1)


def palette(b, p):
    """The 30 bone matrices of src/keeper.rs, Rig::palette, for a living Keeper on land. b: rest joints, p: 17 posed joints."""
    b, p = np.asarray(b, float), np.asarray(p, float)
    hips = basis(p[11] - p[5], p[2] - p[0]); chest = basis(p[14] - p[8], p[3] - p[2]); rot = [chest] * 17
    rot[0] = hips; rot[1] = between(hips, chest, .47)
    for i in (5, 6, 8, 9, 11, 12, 14, 15):
        base = hips if i in (5, 6, 11, 12) else chest; rot[i] = arc(base @ unit(b[i + 1] - b[i]), p[i + 1] - p[i]) @ base
    for i in (7, 13):
        f = hips[:, 2]; rot[i] = between(turn((0, 1, 0), np.degrees(np.arctan2(f[0], f[2]))), rot[i - 1], np.clip(p[i][1] * 2 - .18, 0, 1))
    rot[10], rot[16] = rot[9], rot[15]; out = []
    for i in range(30):
        if i < 17: j, q = i, rot[i]
        elif i < 21: j = 11 if i < 19 else 5; q = between(hips, rot[j], .77 if i % 2 else .56)
        else: j, q = 4, rot[4]
        m = np.eye(4); m[:3, :3] = q; m[:3, 3] = p[j] - q @ b[j]; out.append(m)
    return np.array(out)


class Keeper:
    def __init__(self, name):
        self.name = name; self.glb = g = Glb(G / f"keeper-remake/final/{name}/{name}.glb"); s = g.j["skins"][0]
        self.joints = [g.j["nodes"][j]["name"] for j in s["joints"]]; self.inv = g.acc(s["inverseBindMatrices"]).reshape(-1, 4, 4).transpose(0, 2, 1).astype(float)
        self.rest = -self.inv[:, :3, 3]; self.at = dict(zip(self.joints, self.rest)); m = g.j["meshes"][0]; pr = m["primitives"][0]; a = pr["attributes"]
        self.p = g.acc(a["POSITION"]).astype(float); self.uv = g.acc(a["TEXCOORD_0"]).astype(float); self.f = g.acc(pr["indices"]).astype(int).reshape(-1, 3)
        self.j, self.w = g.acc(a["JOINTS_0"]).astype(int), g.acc(a["WEIGHTS_0"]).astype(float); self.regions = m["extras"]["regions"]; self.clips = {x["name"].split("_")[0]: x for x in g.j["animations"]}
        self.poses = json.loads((HERE / "poses.json").read_text())

    def png(self):
        v = self.glb.j["bufferViews"][self.glb.j["images"][0]["bufferView"]]; o = v.get("byteOffset", 0); return self.glb.bin[o:o + v["byteLength"]]

    def faces(self, **state):
        """Triangle numbers for one choice of region states; the default is loose everywhere."""
        out = []
        for r, q in self.regions.items():
            k = state.get(r, "loose")
            if k in (None, "empty") or k not in q: 
                if r != "base": continue
                k = "loose"
            i, n = q[k]; out += range(i // 3, (i + n) // 3)
        return np.array(sorted(out))

    def clip(self, name, u):
        x = self.clips[name]; g = self.glb; loc = {}
        for c in x["channels"]:
            s = x["samplers"][c["sampler"]]; t, v = g.acc(s["input"]), g.acc(s["output"]).astype(float); q = t[0] + (t[-1] - t[0]) * u
            i = int(np.clip(np.searchsorted(t, q) - 1, 0, len(t) - 2)); k = np.clip((q - t[i]) / (t[i + 1] - t[i]), 0, 1); a, b = v[i], v[i + 1]
            if c["target"]["path"] == "rotation" and a @ b < 0: b = -b
            r = a * (1 - k) + b * k; loc.setdefault(c["target"]["node"], {})[c["target"]["path"]] = unit(r) if c["target"]["path"] == "rotation" else r
        n = g.j["nodes"]; par = {c: i for i, y in enumerate(n) for c in y.get("children", [])}; W = {}

        def get(i):
            if i not in W:
                y, l = n[i], loc.get(i, {}); m = trs(l.get("translation", y.get("translation", (0, 0, 0))), l.get("rotation", y.get("rotation", (0, 0, 0, 1))), l.get("scale", y.get("scale", (1, 1, 1)))); W[i] = get(par[i]) @ m if i in par else m
            return W[i]
        return np.array([get(j) @ self.inv[k] for k, j in enumerate(g.j["skins"][0]["joints"])])

    def pose(self, name):
        """rest, a game pose from poses.json, or CLIP@share, such as Walking@0.25."""
        if name == "rest": return np.array([np.eye(4)] * 30)
        if "@" in name: c, u = name.split("@"); return self.clip(c, float(u))
        return palette(self.rest, self.poses[name])

    def skin(self, D, p=None, j=None, w=None):
        p, j, w = (self.p, self.j, self.w) if p is None else (p, j, w); w = w / w.sum(1, keepdims=True)
        return np.einsum("vk,vkab,vb->va", w, D[j][:, :, :3, :], np.c_[p, np.ones(len(p))])


def flat(m): return [round(float(x), 6) for x in np.asarray(m).T.reshape(-1)]
def unflat(a): return np.array(a, float).reshape(4, 4).T


def item_file(i):
    f = HERE / f"items/{i}.glb"; return f if f.exists() else G / f"models/{i}/{i}.glb"


def carry(k, item, parts):
    """Rest-space pieces of one item from fit parts. Each piece: points (n, joints, 3), joint numbers, weights, triangles, colour."""
    out = []
    for q in item.parts():
        mine = [x for x in parts if x["nodes"] == "all" or q["name"] in x["nodes"]]
        if not mine: continue
        P = np.c_[q["p"], np.ones(len(q["p"]))]
        if "j" in q:
            M = {x["bone"]: unflat(x["matrix"]) for x in mine}; T = np.array([M.get(n, np.full((4, 4), np.nan)) for n in q["joints"]]); w = q["w"]
            pts = np.einsum("vkab,vb->vka", T[q["j"]], P)[:, :, :3]; pts[w <= 0] = 0; J = np.array([k.joints.index(n) for n in q["joints"]])[q["j"]]
        else:
            for x in mine: out.append(dict(name=q["name"], pts=(P @ unflat(x["matrix"]).T)[:, None, :3], j=np.full((len(P), 1), k.joints.index(x["bone"])), w=np.ones((len(P), 1)), f=q["f"], col=q["col"], extras=q["extras"]))
            continue
        out.append(dict(name=q["name"], pts=pts, j=J, w=w, f=q["f"], col=q["col"], extras=q["extras"]))
    return out


def posed(D, piece):
    w = piece["w"] / piece["w"].sum(1, keepdims=True)
    return np.einsum("vk,vkab,vkb->va", w, D[piece["j"]][:, :, :3, :], np.concatenate([piece["pts"], np.ones(piece["pts"].shape[:2] + (1,))], 2))


# --- armour used only as a test shape -------------------------------------------------------------------------------
def armor_module(k):
    import importlib.util
    f = G / f"keeper-remake/final/{k.name}/armor.py"; s = importlib.util.spec_from_file_location("armor_" + k.name.replace("-", "_"), f); m = importlib.util.module_from_spec(s); s.loader.exec_module(m); return m


def blend(k, ps, parts):
    """Part A's `mix`: a share of a plate that follows the bone's parent instead."""
    n = k.glb.j["nodes"]; up = {n[c]["name"]: x["name"] for x in n for c in x.get("children", [])}
    for x in ps:
        q = next((q for q in parts if q.get("mix") and q["nodes"] != "all" and x["name"] in q["nodes"]), None)
        if q and q["bone"] in up: x["pts"] = np.concatenate([x["pts"]] * 2, 1); x["w"] = np.c_[x["w"] * (1 - q["mix"]), x["w"] * q["mix"]]; x["j"] = np.c_[x["j"], np.full_like(x["j"], k.joints.index(up[q["bone"]]))]
    return ps


def armor(k, item):
    """Pieces of a glove, helmet, cuirass or K07 in its current accepted or provisional place."""
    A = HERE / "test-armor/fit.json"   # Part A's rows as they stood when these items were fitted
    if A.exists():
        d = json.loads(A.read_text()).get(k.name, {}).get(item)
        if d and d.get("parts"):
            f = HERE / f"test-armor/{item}.glb"; return blend(k, carry(k, Glb(f if f.exists() else G / f"models/{item}/{item}.glb"), d["parts"]), d["parts"])
    g = Glb(G / f"models/{item}/{item}.glb"); mod = armor_module(k); out = []
    if item in ("K01", "K02", "K03", "K04", "K05"): return cuirass(k, g, item, mod)
    old = mod.joints(mod.REED)
    for q in g.parts():
        name = q["name"]; bone, M = mod.place(item, name, q["world"][:3, 3], k.at, old); L = np.eye(4); L[:3, :3] = q["world"][:3, :3]
        pts = (np.c_[q["p"], np.ones(len(q["p"]))] @ (M @ L).T)[:, None, :3]; out.append(dict(name=name, pts=pts, j=np.full((len(pts), 1), k.joints.index(bone)), w=np.ones((len(pts), 1)), f=q["f"], col=q["col"], extras=q["extras"]))
    return out


def cuirass(k, g, item, mod):
    """worn.py's carry. The Ferryman uses fits.json; the others use a share of that row, set by their own K07 width."""
    row = json.loads((G / "models/_groups/cuirasses/fits.json").read_text())[item]; rig = json.loads((G / "models/_groups/cuirasses/rig.json").read_text())["bones"]
    old = {b: np.array([d["matrix"][0][3], d["matrix"][2][3], -d["matrix"][1][3]]) for b, d in rig.items()}
    s7 = np.max(json.loads((G / f"keeper-remake/final/{k.name}/armor-fit.json").read_text())["K07"]["scale"]); s = np.clip((s7 - 1.04) / .26, 0, 1.4) if k.name != "ferryman" else 1.0
    if k.name == "hearth-keeper": s = 1.0
    out = []
    for q in g.parts():
        if "j" not in q: continue
        T = []
        for b in q["joints"]:
            pa = q["name"].startswith("Pauldron"); r = row["Pauldron" if pa else b.split(".")[0]]; sg = -1 if b.endswith("R") else 1; sc = 1 + (np.array(r["scale"]) - 1) * s; o = np.array(r["offset"]) * s
            M = np.eye(4)
            if b == "Chest" or pa: M[:3, :3] = np.diag([sc[0], sc[2], sc[1]]); M[:3, 3] = k.at[b] + [o[0] * (1 if b == "Chest" else sg), o[2], -o[1]] + M[:3, :3] @ (old["Chest"] - old[b])
            else:
                kid = {"U": "Forearm", "F": "Hand"}[b[0]] + b[-2:]; a, c = old[kid] - old[b], k.at[kid] - k.at[b]
                M[:3, :3] = arc(a, c) @ np.diag([sc[0], np.linalg.norm(c) / np.linalg.norm(a), sc[1]]); M[:3, 3] = k.at[b] + [sg * o[0], o[2], -o[1]] + M[:3, :3] @ (old["Chest"] - old[b])
            T.append(M)
        P = np.c_[q["p"], np.ones(len(q["p"]))]; pts = np.einsum("vkab,vb->vka", np.array(T)[q["j"]], P)[:, :, :3]
        out.append(dict(name=q["name"], pts=pts, j=np.array([k.joints.index(b) for b in q["joints"]])[q["j"]], w=q["w"], f=q["f"], col=q["col"], extras=q["extras"]))
    return out
