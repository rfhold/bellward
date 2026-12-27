"""Turning a held item about its grip, for states where the game sets the direction itself. Reference code for stage 2R.

p = T(palm) * Q * T(-palm) * bone * matrix * v,  Q = target * (bone rotation * turn)^T,  palm = bone * grip.palm
`turn` holds where the item's X, Y and Z axes point in the rest pose. `target` holds where they should point now."""
import json
import numpy as np
import base
from hold import frame

AIMS = json.loads((base.HERE / "aims.json").read_text())


def family(i):
    """The letter whose rules an item follows. The one-handed tools, I11 to I30, are held like knives."""
    if i in ("A07", "A08"): return "M"
    return "B" if "I11" <= i <= "I30" else i[0]


def direction(spec, fwd, out, up, main, off):
    """spec: weights on forward, out, up, and `hands`, the line from the off palm to the main palm."""
    v = spec.get("forward", 0) * fwd + spec.get("out", 0) * out + spec.get("up", 0) * up
    if "hands" in spec: d = main - off; v = v + spec["hands"] * d / max(np.linalg.norm(d), 1e-6)
    return v


def turned(k, D, grip, spec, palms):
    """4x4 to put in front of the bone matrix. palms: world points for the main (right) and off (left) hand."""
    b = k.joints.index(grip["bone"]); R = D[b][:3, :3]; p = R @ np.array(grip["palm"]) + D[b][:3, 3]; fwd, up = np.array([0, 0, 1.]), np.array([0, 1., 0]); out = np.array([1. if grip["bone"].endswith("L") else -1, 0, 0])
    Y = direction(spec["Y"], fwd, out, up, *palms); other = {a: direction(spec[a], fwd, out, up, *palms) for a in "XZ" if a in spec}
    if "low" in spec:   # a hand near the ground: lay the bow over so its string stays above the grass
        t = np.clip((.8 - p[1]) / .3, 0, 1)
        for a, s in spec["low"].items(): other[a] = other[a] * (1 - t) + direction(s, fwd, out, up, *palms) * t
    if "reach" in spec:   # a staff that would go into the ground leans until its foot rests on it
        Y = Y / np.linalg.norm(Y); h = np.clip(p[1] / spec["reach"], .1, 1)
        if Y[1] > h: s = np.hypot(Y[0], Y[2]); Y = np.array([Y[0] / s * np.sqrt(1 - h * h), h, Y[2] / s * np.sqrt(1 - h * h)]) if s > 1e-6 else np.array([0, h, np.sqrt(1 - h * h)])
    if "bit" in spec: other = {"X": -np.cross(np.array([1., 0, 0]), Y)}   # axe: the cutting edge, the item's -X, leads the swing
    Q = frame(Y, **other) @ (R @ np.array(grip["turn"]).reshape(3, 3).T).T; m = np.eye(4); m[:3, :3] = Q; m[:3, 3] = p - Q @ p; return m


def apply(D, b, m): E = D.copy(); E[b] = m @ D[b]; return E
