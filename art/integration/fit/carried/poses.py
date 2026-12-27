"""Which placement each pose uses in the checks and pictures."""
import numpy as np
import aim, base, hold
MOVE = ["rest", "idle 0", "idle 40", "walk 0", "walk 2", "walk 4", "walk 6", "run 0", "run 2", "run 4", "run 6", "pickup"]
CLIPS = ["Standing@0.3", "Walking@0.0", "Walking@0.25", "Walking@0.5", "Walking@0.75", "Running@0.25", "Running@0.75", "Crouching@0.5", "Jumping@0.3", "Jumping@0.6"]
CASTS = ["cast forward", "cast beam", "cast raised", "cast vortex", "cast shield", "cast inferno"]
ACT = {"A": ("strike", ["sword windup", "sword reach", "sword follow"]), "B": ("strike", ["knife stab", "knife slash", "knife slash end"]), "C": ("draw", ["bow nock", "bow half", "bow draw"]), "D": ("nocked", ["bow half", "bow draw"]), "E": ("strike", ["staff load", "staff cut", "staff follow"]),
       "F": ("strike", ["wand load", "wand reach"]), "H": ("carry", ["block"]), "G": ("use", ["cast beam", "cast forward"]), "I": ("strike", ["axe load", "axe hit", "axe follow"])}
ACT["M"] = ACT["I"]


def palms(k, D):
    r = []
    for s in "RL": b = k.joints.index("Hand." + s); r.append((D[b] @ [*hold.hand(k, s)["palm"], 1])[:3])
    return r


def row(fit, k, i, state): r = fit[k.name][i]; return r if state == "carry" else r["states"][state]


def place(fit, k, i, state, pose, aimed=True):
    """Posed matrices for an item: the human's own, or turned about the grip where aims.json has a rule."""
    D = k.pose(pose); q = row(fit, k, i, state); rule = aim.AIMS.get(aim.family(i), {}).get("block" if pose == "block" else state.replace("left ", ""))
    if not aimed or not rule or "grip" not in q: return D, D, q["parts"]
    return D, aim.apply(D, k.joints.index(q["grip"]["bone"]), aim.turned(k, D, q["grip"], rule, palms(k, D))), q["parts"]
