#!/usr/bin/env python3
"""Rebuild assets/humans, assets/items (with its CATALOG.md) and assets/placements.json from the models built in ../art.

    python3 tools/bring_in_models.py [ART]

ART defaults to the folder art beside this one. Run its build.sh first.
If a built model is missing, nothing is changed.
placements.json holds, for each item, its `slots` and, for each human and state, one matrix per slot.
A slot is a group of nodes (and one joint, if the item has a skin) that always moves as one.
"""
import json, math, shutil, struct, sys
from pathlib import Path

HERE = Path(__file__).resolve().parents[1]
SOURCE = Path(sys.argv[1]) if len(sys.argv) > 1 else HERE.parent / "art"
FIT = SOURCE / "integration/fit"
HUMANS = ["reed-cutter", "potter", "drover", "ferryman", "ratcatcher", "hearth-tender"]

# Copies that the fit changed. They replace the item from models/.
FITTED = {"armor": ["K06", "K07", "L06", "L07"], "carried": ["O01", "O02", "O03", "O04"]}

SLOTS = {"main_or_off_hand": "Main or off", "Main + off": "Both hands"}


def header(path):
    data = path.read_bytes()
    return json.loads(data[20:20 + struct.unpack_from("<I", data, 12)[0]])


def times(a, b):
    return [sum(a[r + 4 * k] * b[k + 4 * c] for k in range(4)) for c in range(4) for r in range(4)]


def local(node):
    x, y, z, w = node.get("rotation", (0, 0, 0, 1))
    s, t = node.get("scale", (1, 1, 1)), node.get("translation", (0, 0, 0))
    turn = [1 - 2 * (y * y + z * z), 2 * (x * y + w * z), 2 * (x * z - w * y),
            2 * (x * y - w * z), 1 - 2 * (x * x + z * z), 2 * (y * z + w * x),
            2 * (x * z + w * y), 2 * (y * z - w * x), 1 - 2 * (x * x + y * y)]
    return [v for c in range(3) for v in (*(turn[3 * c + r] * s[c] for r in range(3)), 0)] + [*t, 1]


def own_places(gltf):
    """World matrix of each node with a mesh. A skinned item is stored in place."""
    nodes = gltf["nodes"]
    parent = {c: i for i, n in enumerate(nodes) for c in n.get("children", [])}

    def world(i):
        m = local(nodes[i])
        return times(world(parent[i]), m) if i in parent else m

    still = [float(i % 5 == 0) for i in range(16)]
    return {n["name"]: still if gltf.get("skins") else world(i) for i, n in enumerate(nodes) if "mesh" in n}


def bone_of(part, joints):
    """Joint index. 30 and 31 are the shoulders, which keep their place but turn with the chest."""
    if not part.get("mix"):
        return joints.index(part["bone"])
    assert (part["mix"], part["toward"]) == (1, "Chest"), part
    return 30 + ["UpperArm.R", "UpperArm.L"].index(part["bone"])


def matrix(part):
    if "matrix" not in part:
        return None
    return [round(v, 6) for v in part["matrix"]]


def slots(gltf, rows, joints):
    """Returns the slots of one item and the fits per human and state."""
    places = own_places(gltf)
    skin = gltf.get("skins")
    names = [gltf["nodes"][j]["name"] for j in skin[0]["joints"]] if skin else [None]
    keys = [(node, joint) for node in places for joint in names]
    states = [{"": row, **row.get("states", {})} for row in rows]

    def covering(parts, node, joint):
        return [p for p in parts if (p["nodes"] == "all" or node in p["nodes"]) and joint in (None, p["bone"])]

    def entry(part):
        out = {"bone": bone_of(part, joints), "matrix": matrix(part)}
        if "flex" in part:
            f = part["flex"]
            out["flex"] = [joints.index(f["other"]), f["from"], f["to"]]
        return out

    groups = {}
    for node, joint in keys:
        fits = [{s: [entry(p) for p in covering(v["parts"], node, joint)] for s, v in human.items()} for human in states]
        if rows and not any(e for human in fits for e in human.values()):
            assert joint, f"{node} has no placement"
            continue
        role = [node] if node == "String" else []
        signature = json.dumps([fits, places[node], role])
        groups.setdefault(signature, (fits, places[node], []))[2].append([node, joint])
    out = []
    for fits, place, members in groups.values():
        slot = {"covers": members, "own": [round(v, 6) for v in place]}
        if any(e["bone"] >= 30 for k in fits for v in k.values() for e in v):
            slot["pauldron"] = True
        out.append(slot)
    poses = []
    for k, human in enumerate(states):
        poses.append({})
        for state, row in human.items():
            per_slot = [fits[k][state] for fits, _, _ in groups.values()]
            copies = len(per_slot[0])
            assert all(len(s) == copies for s in per_slot), "a copy misses a node"
            pose = {"copies": [[s[c] for s in per_slot] for c in range(copies)]}
            if "grip" in row:
                pose["grip"] = {"palm": row["grip"]["palm"], "turn": row["grip"]["turn"]}
            poses[-1][state] = pose
    return out, poses


def missing():
    """Built files that are not there."""
    needed = [SOURCE / f"humans/{name}/{name}.glb" for name in HUMANS]
    needed += [path.parent / f"{path.parent.name}.glb" for path in sorted((SOURCE / "models").glob("???/item.json"))]
    needed += [FIT / f"{part}/items/{name}.glb" for part, names in FITTED.items() for name in names]
    needed += [FIT / "armor/fit.json", FIT / "carried/fit.json"]
    return [path for path in needed if not path.is_file()]


def main():
    if gone := missing():
        sys.exit(f"{len(gone)} built files are missing in {SOURCE}, first {gone[0].relative_to(SOURCE)}. Run art/build.sh first.")
    humans, items = HERE / "assets/humans", HERE / "assets/items"
    items.mkdir(exist_ok=True)
    for name in HUMANS:
        shutil.copyfile(SOURCE / f"humans/{name}/{name}.glb", humans / f"{name}.glb")
    gltf = header(humans / "reed-cutter.glb")
    joints = [gltf["nodes"][j]["name"] for j in gltf["skins"][0]["joints"]]
    armor = json.loads((FIT / "armor/fit.json").read_text())
    carried = json.loads((FIT / "carried/fit.json").read_text())
    out = {"aims": json.loads((FIT / "carried/aims.json").read_text()), "items": {}}
    for path in sorted((SOURCE / "models").glob("???/???.glb")):
        name = path.stem
        for better in (FIT / f"armor/items/{name}.glb", FIT / f"carried/items/{name}.glb"):
            path = better if better.exists() else path
        shutil.copyfile(path, items / f"{name}.glb")
        rows = [fit[k][name] for fit in (armor, carried) for k in HUMANS if name in fit[k]]
        assert len(rows) in (0, 6), name
        slot, fits = slots(header(path), rows, joints)
        out["items"][name] = {"slots": slot, "fits": fits}
    rows = [json.loads((SOURCE / f"models/{name}/item.json").read_text()) for name in out["items"]]
    (items / "CATALOG.md").write_text("# Items\n\nWritten by `tools/bring_in_models.py`. Rules and numbers are in `src/sim/items.rs`.\n\n"
        "| Model | Name | Slot |\n| --- | --- | --- |\n" + "".join(f"| {r['id']} | {r['name']} | {SLOTS.get(r['slot'], r['slot'])} |\n" for r in rows))
    file = HERE / "assets/placements.json"
    file.write_text(json.dumps(out, separators=(",", ":")) + "\n")
    print(f"{len(HUMANS)} humans, {len(out['items'])} items, {file.stat().st_size // 1024} KB of placements")


main()
