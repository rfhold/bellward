"""Pack the joined, skinned and animated GLB in the layout that src/character/models.rs reads."""
import copy
import io
import json
import struct
import sys
from pathlib import Path

import numpy as np
from PIL import Image
from scipy.spatial.transform import Rotation

from action import motion
from paint import atlas
from rig import Body
import fitted

HERE = Path(__file__).resolve().parent
# region -> loose parts, in index order; hair ends the loose block, fitted ranges follow it
LOOSE = dict(
    base=["Head", "Eyes", "Ears", "Arms", "Wrist cap"], torso=["Tunic", "Bell", "Belt", "Buckle"], skirt=["Skirt", "Belt tail"],
    hands=["Thumbs", "Wrist"], legs=["Breeches", "Shins"], feet=["Boots"], hair=["Hair"],
)
FITTED = ["torso", "skirt", "legs"]


def join(b):
    """Append the fitted clothes to the rigged loose body."""
    v, f, m, n, nrm, tone = fitted.build()
    j, w = fitted.weights(b, v, np.array([n[np.where((f == i).any(1))[0][0]] if (f == i).any() else "Fit torso" for i in range(len(v))]))
    vp = np.empty(len(v), n.dtype); vp[f] = n[:, None]
    colour = {k: b.base[b.mat == k][0] for k in np.unique(b.mat)}
    b.f = np.r_[b.f, f + len(b.v)]; b.v = np.r_[b.v, v]
    b.mat = np.r_[b.mat, m]; b.fpart = np.r_[b.fpart, n]; b.part = np.r_[b.part, vp]
    b.nrm = np.r_[b.nrm, nrm]; b.base = np.r_[b.base, [colour[k] for k in m]]; b.tint = np.r_[b.tint, tone]
    b.j = np.r_[b.j, j]; b.w = np.r_[b.w, w]


def approved(b):
    """The loose body with the approved curls. The fall settles on the head, so new curls would shift that clip."""
    a, h, q = copy.copy(b), np.load(HERE / "approved-hair.npz"), b.part != "Hair"
    a.v, a.j, a.w = (np.concatenate([x[q], h[k]]) for x, k in ((b.v, "v"), (b.j, "j"), (b.w, "w")))
    a.part = np.r_[b.part[q], ["Hair"] * len(h["v"])]; a.main = np.r_[b.main[q], np.ones(len(h["v"]), bool)]
    return a


def main(src):
    b = Body(src)
    clips = motion(approved(b))  # solved on the approved shape alone, so every curve stays as approved
    fitted.wrist(b)
    join(b)
    image, uv = atlas(b)
    order, regions = [], {}
    count = lambda: 3 * sum(map(len, order))
    for r, names in LOOSE.items():
        a = count(); order += [np.where(b.fpart == k)[0] for k in names]
        regions[r] = {"loose": [a, count() - a]}
    for r in FITTED:
        a = count(); order += [np.where(b.fpart == k)[0] for k in fitted.REGION if fitted.REGION[k] == r]
        regions[r]["fitted"] = [a, count() - a]
    for k, (r, state) in fitted.THIRD.items():
        a = count(); order.append(np.where(b.fpart == k)[0]); regions[r][state] = [a, count() - a]
    for r in ("feet", "hands", "hair"):  # covered whole by boots, gloves or a helmet
        regions[r]["fitted"] = [count(), 0]
    order = np.concatenate(order)
    assert len(order) == len(b.f) == len(set(order))
    f = b.f[order]
    pos = b.v[f].reshape(-1, 3) * 0.01
    n = np.cross(b.v[f[:, 1]] - b.v[f[:, 0]], b.v[f[:, 2]] - b.v[f[:, 0]])
    area = np.linalg.norm(n, axis=1)
    assert area.min() > 1e-6, ("degenerate", b.fpart[order][area < 1e-6])
    nrm = np.repeat(b.nrm[order], 3, 0)  # one normal per painted plane
    idx = np.arange(len(pos), dtype="<u4")
    start, count = regions["hair"]["loose"]
    data = {"asset": {"version": "2.0", "generator": "Game Studio / Bellward humans"}, "bufferViews": [], "accessors": []}
    blob = bytearray()

    def view(raw, target=None):
        w = {"buffer": 0, "byteOffset": len(blob), "byteLength": len(raw)}
        if target:
            w["target"] = target
        data["bufferViews"].append(w)
        blob.extend(raw); blob.extend(b"\0" * (-len(blob) % 4))
        return len(data["bufferViews"]) - 1

    def add(arr, kind, comp=5126, bounds=False, target=None):
        arr = np.ascontiguousarray(arr, {5126: "<f4", 5123: "<u2", 5125: "<u4"}[comp])
        a = {"bufferView": view(arr.tobytes(), target), "byteOffset": 0, "componentType": comp, "type": kind, "count": len(arr)}
        if bounds:
            q = arr.reshape(len(arr), -1)
            a.update(min=q.min(0).tolist(), max=q.max(0).tolist())
        data["accessors"].append(a)
        return len(data["accessors"]) - 1

    png = io.BytesIO(); Image.fromarray(image).save(png, "PNG", optimize=True)
    corner = f.reshape(-1)
    attr = {
        "POSITION": add(pos, "VEC3", bounds=True, target=34962), "NORMAL": add(nrm, "VEC3", target=34962), "TEXCOORD_0": add(uv[order].reshape(-1, 2), "VEC2", target=34962),
        "JOINTS_0": add(b.j[corner], "VEC4", 5123, target=34962), "WEIGHTS_0": add(b.w[corner], "VEC4", target=34962),
    }
    prim = {"attributes": attr, "indices": add(idx, "SCALAR", 5125, bounds=True, target=34963), "mode": 4, "material": 0}
    data["meshes"] = [{"name": "Hearth Tender", "extras": {"hair_index_start": start, "hair_index_count": count, "regions": regions}, "primitives": [prim]}]
    data["images"] = [{"bufferView": view(png.getvalue()), "mimeType": "image/png"}]
    data["textures"] = [{"source": 0}]
    data["materials"] = [{"pbrMetallicRoughness": {"baseColorTexture": {"index": 0}, "roughnessFactor": 0.95, "metallicFactor": 0.0}, "alphaMode": "OPAQUE", "doubleSided": False, "name": "Painted linen and leather"}]
    names = list(b.joints)
    ids = {k: i for i, k in enumerate(names)}
    inv, nodes = [], []
    for k in names:
        p = b.parent[k]; x = b.joints[k] * 0.01
        m = np.eye(4); m[3, :3] = -x; inv.append(m)
        node = {"name": k, "translation": (x - (b.joints[p] * 0.01 if p else 0)).tolist()}
        kids = [ids[c] for c, q in b.parent.items() if q == k]
        if kids:
            node["children"] = kids
        nodes.append(node)
    data["nodes"] = nodes + [{"name": "Hearth Tender", "mesh": 0, "skin": 0}]
    data["scenes"] = [{"name": "Hearth Tender", "nodes": [0, len(names)]}]; data["scene"] = 0
    data["skins"] = [{"name": "Hearth Tender rig", "joints": list(range(len(names))), "skeleton": 0, "inverseBindMatrices": add(np.array(inv), "MAT4")}]
    data["animations"] = []
    curves = {}
    for title, frames in clips.items():
        t = add(np.arange(len(frames))[:, None] / 30.0, "SCALAR", bounds=True)
        ch, sa = [], []
        for k in names:
            if k not in frames[0]:
                continue
            q = Rotation.from_matrix(np.stack([g[k][0] for g in frames])).as_quat()
            for i in range(1, len(q)):
                if q[i] @ q[i - 1] < 0:
                    q[i] *= -1
            outs = [("rotation", q, "VEC4")]
            if k == "Hips":
                outs.append(("translation", np.array([g[k][1] for g in frames]) * 0.01, "VEC3"))
            for path, o, kind in outs:
                curves[f"{title}|{k}|{path}"] = o
                ch.append({"sampler": len(sa), "target": {"node": ids[k], "path": path}})
                sa.append({"input": t, "output": add(o, kind), "interpolation": "LINEAR"})
        data["animations"].append({"name": title, "channels": ch, "samplers": sa})
    data["buffers"] = [{"byteLength": len(blob)}]
    text = json.dumps(data, separators=(",", ":"), allow_nan=False).encode()
    text += b" " * (-len(text) % 4)
    out = HERE / "hearth-tender.glb"
    out.write_bytes(struct.pack("<4sIII4s", b"glTF", 2, 28 + len(text) + len(blob), len(text), b"JSON") + text + struct.pack("<I4s", len(blob), b"BIN\0") + blob)
    print("saved", out, out.stat().st_size, "triangles", len(f), "hair_index_start", start, "hair_index_count", count, "regions", regions, "largest weight dropped", b.dropped.max().round(4))
    tmp = Path(src).parent
    Image.fromarray(image).save(tmp / "atlas.png")
    np.savez(tmp / "rigged.npz", order=order, m=b.mat, v=b.v, f=b.f, nrm=b.nrm, part=b.fpart, vpart=b.part, uv=uv, j=b.j, w=b.w, names=np.array(names), parent=np.array([b.parent[k] or "" for k in names]), joints=np.array([b.joints[k] for k in names]), **curves)


if __name__ == "__main__":
    main(sys.argv[1])
