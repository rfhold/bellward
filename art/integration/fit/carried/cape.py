"""Write items/O01-O07.glb: the original bytes plus joints, weights and a skin. Geometry, materials and node names stay as they are.
Only faces hidden at rest change material (hidden()): leaves and slats slip over each other in motion, and their dark undersides looked like holes."""
import json, struct
import numpy as np
import base

JOINTS = ["Neck", "Chest", "Hips", "UpperArm.L", "UpperArm.R", "Apron.L", "Apron.R"]


def ramp(a, b, x): t = np.clip((x - a) / (b - a), 0, 1); return t * t * (3 - 2 * t)


# arm ramp start and end across, arm share at the hem, share of the hem that follows the legs, half width of the left to right blend
SHAPE = [0.02, 0.2825, 0.4, 0.0, 0.14]   # from tune_weights.py


def weights(p, c=None):
    """p: cape points from the Chest joint. Heights below are on the Reed Cutter, metres above the ground."""
    c = c or SHAPE; x, y, z = p[:, 0], p[:, 1] + 1.17, p[:, 2]; W = np.zeros((len(p), len(JOINTS)))
    neck = ramp(1.36, 1.44, y) * (1 - ramp(.215, .26, np.hypot(x, z - .03))); arm = ramp(c[0], c[1], np.abs(x)) * (c[2] + (.9 - c[2]) * ramp(.75, 1.1, y)) * (1 - .45 * ramp(1.42, 1.52, y)) * (1 - neck)
    chest = ramp(.93, 1.27, y); leg = (1 - ramp(.72, 1.0, y)) * c[3]; right = ramp(-c[4], c[4], -x); body = 1 - neck - arm
    W[:, 0] = neck; W[:, 1] = body * chest; low = body * (1 - chest); W[:, 2] = low * (1 - leg); W[:, 5] = low * leg * (1 - right); W[:, 6] = low * leg * right; W[:, 3] = arm * (x > 0); W[:, 4] = arm * (x <= 0)
    o = np.argsort(-W, 1)[:, :4]; w = np.take_along_axis(W, o, 1); w /= w.sum(1, keepdims=True); return o.astype(np.uint8), w.astype("<f4")


# dark material of a hidden face, and the tone it takes from the outside of the same leaf or slat
TONE = {"O01": {"Reed edge": "Reed shade"}, "O02": {"Leaf edge": "Leaf", "Leaf backing": "Leaf"}}


def hidden(i, node, v):
    """v: triangle corners from the Chest joint. True for undersides of leaves and slats and, on O02, for what lies under the collar."""
    if "ollar" in node or "clasp" in node: return np.zeros(len(v), bool)
    c = v.mean(1) + [0, 1.17, -.03]; n = np.cross(v[:, 1] - v[:, 0], v[:, 2] - v[:, 0]); n /= np.maximum(np.linalg.norm(n, axis=1, keepdims=True), 1e-12)
    out = np.stack([c[:, 0], 1.5 * np.maximum(c[:, 1] - 1.2, 0), c[:, 2]], 1); out /= np.linalg.norm(out, axis=1, keepdims=True); d = (n * out).sum(1)
    if node == "Backing": return (d > 0) & (c[:, 1] > 1.2) if i == "O02" else np.zeros(len(v), bool)
    return d < -.35 if i == "O01" else (d < -.35) & (c[:, 1] > 1.1) | (c[:, 1] > 1.42)


def face(g, p, node):
    """Normals for hidden faces, turned outward: the game draws both sides, and an inward normal shades the face black."""
    a = p["attributes"]; n = g.acc(a["NORMAL"]).astype("<f4"); c = g.acc(a["POSITION"]) + [0, 1.17, -.03]; out = np.stack([c[:, 0], 1.5 * np.maximum(c[:, 1] - 1.2, 0), c[:, 2]], 1)
    return np.where((n * out).sum(1, keepdims=True) < 0, -n, n).astype("<f4")


def write(i):
    g = base.Glb(base.G / f"models/{i}/{i}.glb"); j = json.loads(json.dumps(g.j)); b = bytearray(g.bin[: j["buffers"][0]["byteLength"]]); at = base.Human("reed-cutter").at

    def add(d, kind, comp, target=None):
        while len(b) % 4: b.append(0)
        v = dict(buffer=0, byteOffset=len(b), byteLength=d.nbytes); v.update({"target": target} if target else {}); b.extend(d.tobytes()); j["bufferViews"].append(v); j["accessors"].append(dict(bufferView=len(j["bufferViews"]) - 1, componentType=comp, count=len(d), type=kind)); return len(j["accessors"]) - 1
    stiff = {"O05": "Claw", "O06": "Knot", "O07": "Silver"}.get(i)
    rigid = {n["mesh"] for n in j["nodes"] if stiff and n["name"].startswith(stiff)}
    for index, m in enumerate(j["meshes"]):
        points = [g.acc(p["attributes"]["POSITION"]).astype(float) for p in m["primitives"]]
        if index in rigid:
            center = np.concatenate(points).mean(0)
            points = [np.repeat(center[None], len(v), 0) for v in points]
        for p, v in zip(m["primitives"], points):
            J, w = weights(v)
            p["attributes"].update(JOINTS_0=add(J, "VEC4", 5121, 34962), WEIGHTS_0=add(w, "VEC4", 5126, 34962))
    names = [m["name"] for m in j["materials"]]; turned = 0
    for n in j["nodes"]:
        P = j["meshes"][n["mesh"]]["primitives"] if "mesh" in n else []
        for p in list(P):
            to = TONE.get(i, {}).get(names[p["material"]])
            if not to: continue
            f = g.acc(p["indices"]).reshape(-1, 3); h = hidden(i, n["name"], g.acc(p["attributes"]["POSITION"]).astype(float)[f]); turned += int(h.sum())
            if h.any(): P.append({**p, "attributes": {**p["attributes"], "NORMAL": add(face(g, p, n["name"]), "VEC3", 5126, 34962)}, "material": names.index(to), "indices": add(f[h].astype("<u2").ravel(), "SCALAR", 5123, 34963)})
            if h.all(): P.remove(p)
            elif h.any(): p["indices"] = add(f[~h].astype("<u2").ravel(), "SCALAR", 5123, 34963)
    if turned: print(i, "hidden faces in the outer tone", turned)
    first = len(j["nodes"]); T = np.array([at[n] - at["Chest"] for n in JOINTS])
    for n in j["nodes"]:
        assert not {"translation", "rotation", "scale", "matrix", "children"} & set(n), i
        if "mesh" in n: n["skin"] = 0
    inv = np.array([np.eye(4)] * len(JOINTS), "<f4"); inv[:, 3, :3] = -T
    j["nodes"] += [dict(name=n, translation=[round(float(v), 6) for v in t]) for n, t in zip(JOINTS, T)]; ids = list(range(first, first + len(JOINTS))); j["skins"] = [dict(joints=ids, inverseBindMatrices=add(inv.reshape(-1, 16), "MAT4", 5126))]; j["scenes"][j.get("scene", 0)]["nodes"] += ids
    while len(b) % 4: b.append(0)
    j["buffers"][0]["byteLength"] = len(b); t = json.dumps(j, separators=(",", ":")).encode(); t += b" " * (-len(t) % 4)
    (base.HERE / "items").mkdir(exist_ok=True); (base.HERE / f"items/{i}.glb").write_bytes(struct.pack("<4sII", b"glTF", 2, 28 + len(t) + len(b)) + struct.pack("<I4s", len(t), b"JSON") + t + struct.pack("<I4s", len(b), b"BIN\0") + b)


if __name__ == "__main__":
    for i in ("O01", "O02", "O03", "O04", "O05", "O06", "O07"): write(i)
