"""Blender side of armor.py: import items and move them with the posed bones.

Plates are parented rigidly. SOFT items are one piece across several joints, so they are previewed with skin weights:
jerkin and trousers borrow the nearest fitted clothes' weights, bent boots change from foot to shin round the ankle.
"""
import bpy
import numpy as np
from mathutils import Matrix, kdtree

import armor

AX4 = np.eye(4); AX4[:3, :3] = armor.AX.T  # glTF to Blender
CLOTH = {"K07", "L07"}


def ease(a, b, x):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


class Worn:
    def __init__(self, items, rig, new, plain=False, bend=(), skin=None):
        """bend: boots that flex at the ankle. skin: (points, weights by bone name) of the fitted clothes."""
        self.rig, self.obs, self.soft = rig, [], {}
        old = armor.joints(armor.REED)
        for it in items:
            before = set(bpy.data.objects)
            bpy.ops.import_scene.gltf(filepath=str(armor.G / f"models/{it}/{it}.glb"))
            for o in [o for o in bpy.data.objects if o not in before]:
                if o.type != "MESH":
                    continue
                name = o.name.rsplit(".0", 1)[0] if ".0" in o.name else o.name
                bone, M = armor.place(it, name, np.array(o.matrix_world.translation) @ armor.AX.T, new, old, plain)
                M = AX4 @ M @ AX4.T
                o.parent = None
                self.obs.append((it, name, o, bone, Matrix(M.tolist())))
                if it in CLOTH and skin is not None or it in bend:
                    co = np.array([v.co[:] for v in o.data.vertices]) @ M[:3, :3].T + M[:3, 3]
                    self.soft[o.name] = (co, self.weigh(co, it, bone, skin))
        self.pose()

    def weigh(self, co, it, bone, skin):
        names = [b.name for b in self.rig.data.bones]
        W = np.zeros((len(co), len(names)))
        if it not in CLOTH:
            f = 1 - ease(0.07, 0.17, co[:, 2])
            W[:, names.index(bone)] = f; W[:, names.index(bone.replace("Foot", "Shin"))] = 1 - f
            return W
        p, w = skin[it]
        t = kdtree.KDTree(len(p))
        for i, q in enumerate(p):
            t.insert(q, i)
        t.balance()
        for i, q in enumerate(co):
            for _, k, d in t.find_n(q, 6):
                W[i] += w[k] / (d + 0.01) ** 2
        return W / W.sum(1, keepdims=True)

    def deltas(self):
        m = np.array(self.rig.matrix_world)
        return np.array([m @ np.array(self.rig.pose.bones[b.name].matrix) @ np.linalg.inv(np.array(b.matrix_local)) @ np.linalg.inv(m) for b in self.rig.data.bones])

    def at(self, o, pts):
        """Object-space points of a rigid piece or rest-space points of a soft one, moved to the current pose."""
        i = next(i for i, x in enumerate(self.obs) if x[2] == o); it, _, _, bone, M = self.obs[i]
        m = np.array(M); pts = np.asarray(pts, float) @ m[:3, :3].T + m[:3, 3]
        if o.name in self.soft and it not in CLOTH:
            W = self.weigh(pts, it, bone, None)
        else:
            names = [b.name for b in self.rig.data.bones]; W = np.zeros((len(pts), len(names))); W[:, names.index(bone)] = 1
        return self.move(pts, W)

    def move(self, p, W):
        D = np.einsum("nb,bij->nij", W, self.deltas())
        return np.einsum("nij,nj->ni", D[:, :3, :3], p) + D[:, :3, 3]

    def pose(self):
        bpy.context.view_layer.update()
        for _, _, o, bone, M in self.obs:
            if o.name in self.soft:
                o.matrix_world = Matrix.Identity(4)
                o.data.vertices.foreach_set("co", self.move(*self.soft[o.name]).astype("f4").ravel())
                if o.data.has_custom_normals:
                    with bpy.context.temp_override(object=o, active_object=o, mesh=o.data):
                        bpy.ops.mesh.customdata_custom_splitnormals_clear()
                    o.data.shade_flat()
                o.data.update()
            else:
                p = self.rig.pose.bones[bone]
                o.matrix_world = self.rig.matrix_world @ p.matrix @ p.bone.matrix_local.inverted() @ M
        bpy.context.view_layer.update()


def skin(tmp, rig):
    """Fitted-clothes vertices (Blender world) and dense weights for the cloth items."""
    d = np.load(f"{tmp}/rigged.npz")
    names = [b.name for b in rig.data.bones]; order = [names.index(str(n)) for n in d["names"]]
    W = np.zeros((len(d["v"]), len(names)))
    for k in range(4):
        np.add.at(W, (np.arange(len(W)), np.array(order)[d["j"][:, k]]), d["w"][:, k])
    p = d["v"][:, [0, 2, 1]] * [0.01, -0.01, 0.01]
    use = {"K07": ["Fit torso", "Fit sleeves", "Fit skirt"], "L07": ["Fit legs", "Tucked skirt"]}
    return {k: (p[np.isin(d["vpart"], v)], W[np.isin(d["vpart"], v)]) for k, v in use.items()}
