"""Carry accepted armor from Reed Cutter's bones to the Ratcatcher's and pose it rigidly. Metres, glTF axes unless noted."""
import json
import struct
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
G = HERE.parents[1]
REED = G / "media/human-reed-cutter-rig-01.glb"
AX = np.array([[1, 0, 0], [0, 0, 1], [0, -1, 0]], float)  # Blender to glTF


def joints(path):
    """Rest joint positions, read from the inverse bind matrices."""
    b = Path(path).read_bytes()
    n = struct.unpack_from("<I", b, 12)[0]
    g, blob = json.loads(b[20 : 20 + n]), b[28 + n :]
    s = g["skins"][0]; a = g["accessors"][s["inverseBindMatrices"]]; v = g["bufferViews"][a["bufferView"]]
    m = np.frombuffer(blob, "<f4", a["count"] * 16, v.get("byteOffset", 0) + a.get("byteOffset", 0)).reshape(-1, 4, 4).astype(float)
    return {g["nodes"][j]["name"]: np.linalg.inv(m[i].T)[:3, 3] for i, j in enumerate(s["joints"])}


def euler(deg):
    """Blender XYZ euler, returned as a glTF-axis rotation."""
    x, y, z = np.radians(deg)
    X = np.array([[1, 0, 0], [0, np.cos(x), -np.sin(x)], [0, np.sin(x), np.cos(x)]])
    Y = np.array([[np.cos(y), 0, np.sin(y)], [0, 1, 0], [-np.sin(y), 0, np.cos(y)]])
    Z = np.array([[np.cos(z), -np.sin(z), 0], [np.sin(z), np.cos(z), 0], [0, 0, 1]])
    return AX @ Z @ Y @ X @ AX.T


def arc(a, b):
    a, b = a / np.linalg.norm(a), b / np.linalg.norm(b)
    v, c = np.cross(a, b), a @ b
    K = np.array([[0, -v[2], v[1]], [v[2], 0, -v[0]], [-v[1], v[0], 0]])
    return np.eye(3) + K + K @ K / (1 + c)


def mat(R=np.eye(3), t=(0, 0, 0), s=1.0):
    m = np.eye(4); m[:3, :3] = R * np.asarray(s); m[:3, 3] = t
    return m


# Changes on top of a plain bone-to-bone carry: scale (one number or x, y, z), offset in metres, yaw in degrees.
ADJUST = json.loads((HERE / "armor-fit.json").read_text()) if (HERE / "armor-fit.json").exists() else {}


def place(item, node, translation, new, old=None, plain=False):
    """Return (bone, 4x4 rest matrix in glTF axes) for one object of an armor GLB."""
    old = old or joints(REED)
    at = json.loads((G / f"models/{item}/item.json").read_text())["attach"]
    side = "L" if node.endswith(("L", ".L")) else "R" if node.endswith(("R", ".R")) else ""
    adj = {} if plain else dict(ADJUST.get(item, {}))
    if "L" in at and side:
        a = at[side]; bone = a["bone"]
        turn = a.get("rotation_blender_xyz_deg") or [0, 0, a["world_yaw_deg"]]
        R, p = euler(turn), AX @ np.array(a.get("position_blender") or a["world_position_blender"])
        kid = bone.replace("Shin", "Foot")
        if kid != bone:  # greaves lie along the shin
            R = arc(old[kid] - old[bone], new[kid] - new[bone]) @ R
        d = p - old[bone]
        if "Foot" in bone and "position_blender" in a:
            d[1] = -new[bone][1]  # soles stay on the ground
        local = np.zeros(3)
    else:
        bone = at["bone"]
        R, p = euler(at["rotation_blender_xyz_deg"]), np.array(at["position_gltf_world"])
        local = np.array(translation, float)
        if side and node.startswith("Pauldron"):
            bone = f"UpperArm.{side}"
            d = p + local - old[bone]; local = np.zeros(3)
            if not plain:
                adj = dict(ADJUST.get(item, {}).get("pauldron", {}))
        elif side and node.startswith("Under-sleeve") and not plain:  # sits on the arm, so it follows the shoulder, not the chest
            j = f"UpperArm.{side}"; adj = dict(ADJUST.get(item, {}).get("sleeve", {})); sx = 1 if side == "L" else -1
            o = np.array(adj.get("offset", (0, 0, 0))) * [sx, 1, 1]
            return bone, mat(np.diag(np.ones(3) * adj.get("scale", 1.0)), new[j] + o) @ mat(t=p - old[j])
        else:
            d = p - old[bone]
    s = -1 if side == "R" else 1
    o = np.array(adj.get("offset", (0, 0, 0)), float) * [s if side else 1, 1, 1]
    y = np.radians(adj.get("yaw", 0) * s)
    Y = np.array([[np.cos(y), 0, np.sin(y)], [0, 1, 0], [-np.sin(y), 0, np.cos(y)]])
    return bone, mat(Y @ R @ np.diag(np.ones(3) * adj.get("scale", 1.0)), new[bone] + d + o) @ mat(t=local)
