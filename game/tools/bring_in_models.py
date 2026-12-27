#!/usr/bin/env python3
"""Rebuild assets/humans, assets/items (with its CATALOG.md) and assets/placements.json from the models built in ../art.

    python3 tools/bring_in_models.py [ART]
    python3 tools/bring_in_models.py [ART] --only ID [ID ...]

ART defaults to the folder art beside this one. Run its build.sh first.
If a built model is missing, nothing is changed.
With --only, just the named items are brought in, new or changed. Nothing else has to be built, and every other entry
stays byte for byte. Items that are worn or held need their row in a fit.json, such as `place.py I03` writes.
placements.json holds, for each item, its `slots` and, for each human and state, one matrix per slot.
A slot is a group of nodes (and one joint, if the item has a skin) that always moves as one.
"""
import argparse, json, shutil, struct, sys
from pathlib import Path

HERE = Path(__file__).resolve().parents[1]
ASKED = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
ASKED.add_argument("art", nargs="?", type=Path, default=HERE.parent / "art", metavar="ART")
ASKED.add_argument("--only", nargs="+", metavar="ID")
ASKED = ASKED.parse_args()
SOURCE = ASKED.art
FIT = SOURCE / "integration/fit"
HUMANS = ["reed-cutter", "potter", "drover", "ferryman", "ratcatcher", "hearth-tender"]

# Copies that the fit changed. They replace the item from models/.
FITTED = {"armor": ["K06", "K07", "K08", "K10", "L06", "L07"], "carried": ["O01", "O02", "O03", "O04", "O05", "O06", "O07"]}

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


HUMAN_FILES, ITEM_FILES = HERE / "assets/humans", HERE / "assets/items"
PLACEMENTS, CATALOG = HERE / "assets/placements.json", ITEM_FILES / "CATALOG.md"


def missing(names):
    """Built files of these items that are not there."""
    needed = [SOURCE / f"models/{name}/{name}.glb" for name in names]
    needed += [FIT / f"{part}/items/{name}.glb" for part, fitted in FITTED.items() for name in fitted if name in names]
    return [path for path in needed if not path.is_file()]


def stop(gone):
    sys.exit(f"{len(gone)} built files are missing in {SOURCE}, first {gone[0].relative_to(SOURCE)}. Run art/build.sh first.")


def fit_rows(part):
    """The rows of one fit.json by human. None if it is not built."""
    file = FIT / part / "fit.json"
    return json.loads(file.read_text()) if file.is_file() else dict.fromkeys(HUMANS, {})


def facts(name):
    return json.loads((SOURCE / f"models/{name}/item.json").read_text())


def bring(names, joints):
    """Copies the models of these items and returns their entries for placements.json."""
    fits = [fit_rows("armor"), fit_rows("carried")]
    rows = {name: [fit[k][name] for fit in fits for k in HUMANS if name in fit[k]] for name in names}
    for name in names:
        if len(rows[name]) != (len(HUMANS) if facts(name)["attach"] else 0):
            sys.exit(f"{name} has {len(rows[name])} rows in the fits. Fit it first, see art/integration/fit.")
    out = {}
    for name in names:
        path = SOURCE / f"models/{name}/{name}.glb"
        for better in (FIT / f"armor/items/{name}.glb", FIT / f"carried/items/{name}.glb"):
            path = better if better.exists() else path
        shutil.copyfile(path, ITEM_FILES / f"{name}.glb")
        slot, places = slots(header(path), rows[name], joints)
        out[name] = {"slots": slot, "fits": places}
    return out


def catalog_row(name):
    r = facts(name)
    return f"| {r['id']} | {r['name']} | {SLOTS.get(r['slot'], r['slot'])} |\n"


def joint_names():
    gltf = header(HUMAN_FILES / "reed-cutter.glb")
    return [gltf["nodes"][j]["name"] for j in gltf["skins"][0]["joints"]]


def packed(placements):
    return json.dumps(placements, separators=(",", ":")) + "\n"


def everything():
    names = [path.parent.name for path in sorted((SOURCE / "models").glob("???/item.json"))]
    needed = [SOURCE / f"humans/{name}/{name}.glb" for name in HUMANS] + [FIT / "armor/fit.json", FIT / "carried/fit.json"]
    if gone := missing(names) + [path for path in needed if not path.is_file()]:
        stop(gone)
    ITEM_FILES.mkdir(exist_ok=True)
    for name in HUMANS:
        shutil.copyfile(SOURCE / f"humans/{name}/{name}.glb", HUMAN_FILES / f"{name}.glb")
    out = {"aims": json.loads((FIT / "carried/aims.json").read_text()), "items": bring(names, joint_names())}
    CATALOG.write_text("# Items\n\nWritten by `tools/bring_in_models.py`. Rules and numbers are in `src/sim/items.rs`.\n\n"
        "| Model | Name | Slot |\n| --- | --- | --- |\n" + "".join(map(catalog_row, names)))
    PLACEMENTS.write_text(packed(out))
    print(f"{len(HUMANS)} humans, {len(names)} items, {PLACEMENTS.stat().st_size // 1024} KB of placements")


def only(names):
    if gone := missing(names):
        stop(gone)
    text = PLACEMENTS.read_text()
    out = json.loads(text)
    if packed(out) != text:
        sys.exit("placements.json was not written by this script. Bring in everything.")
    if out["aims"] != json.loads((FIT / "carried/aims.json").read_text()):
        sys.exit("aims.json has changed, which touches other items too. Bring in everything.")
    out["items"] = dict(sorted({**out["items"], **bring(names, joint_names())}.items()))
    lines = CATALOG.read_text().splitlines(keepends=True)
    head = next(i for i, line in enumerate(lines) if line.startswith("| ---")) + 1
    rows = {line.split("|")[1].strip(): line for line in lines[head:]}
    CATALOG.write_text("".join(lines[:head] + [row for _, row in sorted({**rows, **{n: catalog_row(n) for n in names}}.items())]))
    PLACEMENTS.write_text(packed(out))
    print(f"{len(names)} of {len(out['items'])} items, {PLACEMENTS.stat().st_size // 1024} KB of placements")


if __name__ == "__main__":
    only(sorted(set(ASKED.only))) if ASKED.only else everything()
