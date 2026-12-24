"""Write tests/placement-samples.json: item corners placed by the fitting stage's own Python formula.

    uv run --offline --with numpy python tools/sample_placements.py G     # G: the Bellward model project

It reads fit.json and the GLBs straight from G and shares no code with bring_in_models.py or src/keeper/models.rs.
Aimed samples come from aim.py itself. Each sample: item, keeper, state, pose, corner index in file order, x, y, z.
"""
import json, struct, sys
from pathlib import Path
import numpy as np

HERE = Path(__file__).resolve().parents[1] / "tests"
G = Path(sys.argv[1]).resolve()
FIT = G / "integration/fit"
sys.path.insert(0, str(FIT / "carried"))
import aim

KEEPERS = ["reed-cutter", "potter", "drover", "ferryman", "ratcatcher", "hearth-keeper"]
TYPES = {5120: "i1", 5121: "u1", 5123: "<u2", 5125: "<u4", 5126: "<f4"}
WIDTH = {"SCALAR": 1, "VEC2": 2, "VEC3": 3, "VEC4": 4, "MAT4": 16}


def glb(path):
    b = path.read_bytes()
    n = struct.unpack_from("<I", b, 12)[0]
    return json.loads(b[20:20 + n]), b[28 + n:]


def read(g, b, i):
    a = g["accessors"][i]
    v = g["bufferViews"][a["bufferView"]]
    n = WIDTH[a["type"]]
    at = v.get("byteOffset", 0) + a.get("byteOffset", 0)
    return np.frombuffer(b, TYPES[a["componentType"]], n * a["count"], at).reshape(-1, n).astype(float)


def matrix(n):
    x, y, z, w = n.get("rotation", (0, 0, 0, 1))
    m = np.eye(4)
    m[:3, :3] = np.array([[1 - 2 * (y * y + z * z), 2 * (x * y - w * z), 2 * (x * z + w * y)],
                          [2 * (x * y + w * z), 1 - 2 * (x * x + z * z), 2 * (y * z - w * x)],
                          [2 * (x * z - w * y), 2 * (y * z + w * x), 1 - 2 * (x * x + y * y)]]) * n.get("scale", (1, 1, 1))
    m[:3, 3] = n.get("translation", (0, 0, 0))
    return m


class Pose:
    def __init__(self, g, b, clip, share):
        nodes = json.loads(json.dumps(g["nodes"]))
        skin = g["skins"][0]
        inverse = read(g, b, skin["inverseBindMatrices"]).reshape(-1, 4, 4).transpose(0, 2, 1)
        action = next(a for a in g["animations"] if a["name"].startswith(clip))
        for c in action["channels"]:
            keys = read(g, b, action["samplers"][c["sampler"]]["output"])
            nodes[c["target"]["node"]][c["target"]["path"]] = keys[int(share * len(keys))].tolist()
        parent = {c: i for i, n in enumerate(nodes) for c in n.get("children", [])}
        world = lambda i: (world(parent[i]) if i in parent else np.eye(4)) @ matrix(nodes[i])
        self.joints = [nodes[j]["name"] for j in skin["joints"]]
        self.D = np.array([world(j) @ inverse[k] for k, j in enumerate(skin["joints"])])


def place(name, parts, pose, D):
    """Every corner of the item, copy after copy for rigid parts that repeat."""
    for path in (FIT / f"armor/items/{name}.glb", FIT / f"carried/items/{name}.glb", G / f"models/{name}/{name}.glb"):
        if path.exists():
            break
    g, b = glb(path)
    joints = [g["nodes"][j]["name"] for j in g["skins"][0]["joints"]] if g.get("skins") else None
    out = []
    for node in g["nodes"]:
        if "mesh" not in node:
            continue
        for prim in g["meshes"][node["mesh"]]["primitives"]:
            at = prim["attributes"]
            v = read(g, b, at["POSITION"])
            v = np.c_[v, np.ones(len(v))]
            p = np.zeros((len(v), 3))
            if joints:
                index, weight = read(g, b, at["JOINTS_0"]), read(g, b, at["WEIGHTS_0"])
                weight /= weight.sum(1, keepdims=True)
            for q in parts:
                if q["nodes"] != "all" and node["name"] not in q["nodes"]:
                    continue
                w = np.ones(len(v))
                if joints:
                    w = np.where(index == joints.index(q["bone"]), weight, 0).sum(1)
                r = v @ np.array(q["matrix"]).reshape(4, 4)
                bone = D[pose.joints.index(q["bone"])]
                if q.get("mix"):
                    # Rest place of the joint, carried by its own matrix; turned like the chest.
                    chest = D[pose.joints.index(q["toward"])].copy()
                    rest = pose.rest[pose.joints.index(q["bone"])]
                    chest[:3, 3] = bone[:3, :3] @ rest + bone[:3, 3] - chest[:3, :3] @ rest
                    bone = chest
                if "flex" in q:
                    f = q["flex"]
                    t = np.clip((r[:, 1] - f["from"]) / (f["to"] - f["from"]), 0, 1)
                    t = t * t * (3 - 2 * t)
                    p += (r @ D[pose.joints.index(f["other"])].T)[:, :3] * (w * t)[:, None]
                    w = w * (1 - t)
                p += (r @ bone.T)[:, :3] * w[:, None]
            out.append(p)
    return np.concatenate(out)


rows = {}
for part in ("armor", "carried"):
    for k, items in json.loads((FIT / part / "fit.json").read_text()).items():
        rows.setdefault(k, {}).update(items)
bones, samples, aimed = {}, [], []
pick = np.random.default_rng(7)
for k, keeper in enumerate(KEEPERS):
    g, b = glb(G / f"keeper-remake/final/{keeper}/{keeper}.glb")
    for clip, share in (("Walking", 0.4), ("Running", 0.2)):
        pose = Pose(g, b, clip, share)
        pose.rest = -read(g, b, g["skins"][0]["inverseBindMatrices"]).reshape(-1, 4, 4)[:, 3, :3]
        bones[f"{k} {clip}"] = np.round(pose.D.transpose(0, 2, 1).reshape(-1, 16), 7).tolist()
        grip = {s: rows[keeper][i]["grip"] for s, i in (("off", "C01"), ("main", "A01"))}
        palms = {s: (pose.D[pose.joints.index(v["bone"])] @ [*v["palm"], 1])[:3] for s, v in grip.items()}
        for name, row in rows[keeper].items():
            for state, r in {"": row, **row.get("states", {})}.items():
                if name[0] == "D" and state != "nocked":
                    r = {"parts": r["parts"][:1]}     # the first of three arrows
                p = place(name, r["parts"], pose, pose.D)
                for i in pick.integers(len(p), size=3):
                    samples.append([name, k, state, clip, int(i), *np.round(p[i], 6).tolist()])
            for state, spec in aim.AIMS.get(name[0], {}).items():
                r = row["states"][state] if state in row.get("states", {}) else row
                r = {**row, **r}
                turn = aim.turned(pose, pose.D, r["grip"], spec, (palms["main"], palms["off"]))
                p = place(name, r["parts"], pose, aim.apply(pose.D, pose.joints.index(r["grip"]["bone"]), turn))
                for i in pick.integers(len(p), size=3):
                    aimed.append([name, k, state, clip, int(i), *np.round(p[i], 6).tolist()])
file = HERE / "placement-samples.json"
file.write_text(json.dumps({"bones": bones, "samples": samples, "aimed": aimed}, separators=(",", ":")) + "\n")
print(len(samples), "placed and", len(aimed), "aimed samples,", file.stat().st_size // 1024, "KB")
