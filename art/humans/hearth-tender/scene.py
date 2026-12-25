"""Build hearth-tender.blend: separate named parts, armature, six actions, packed atlas."""
import sys
from pathlib import Path

import bpy
import numpy as np
from mathutils import Matrix, Quaternion, Vector

HERE = Path(__file__).resolve().parent
tmp = Path(sys.argv[sys.argv.index("--") + 1])
d = np.load(tmp / "rigged.npz")
AX = Matrix(((1, 0, 0), (0, 0, -1), (0, 1, 0)))  # glTF to Blender axes
swap = lambda v: np.stack([v[..., 0], -v[..., 2], v[..., 1]], -1) * 0.01

bpy.ops.wm.read_factory_settings(use_empty=True)
scene = bpy.context.scene
scene.render.fps = 30
scene.frame_start, scene.frame_end = 0, 120
im = bpy.data.images.load(str(tmp / "atlas.png")); im.name = "Hearth Tender atlas"; im.alpha_mode = "CHANNEL_PACKED"; im.pack()
im.filepath = "//hearth-tender-atlas.png"
mat = bpy.data.materials.new("Painted linen and leather")
if hasattr(mat, "use_nodes") and not mat.node_tree:
    mat.use_nodes = True
nt = mat.node_tree
bs = next(n for n in nt.nodes if n.type == "BSDF_PRINCIPLED")
tx = nt.nodes.new("ShaderNodeTexImage"); tx.image = im
nt.links.new(tx.outputs["Color"], bs.inputs["Base Color"])
bs.inputs["Roughness"].default_value = 0.95
names = [str(n) for n in d["names"]]
parent = dict(zip(names, map(str, d["parent"])))
J = dict(zip(names, swap(d["joints"])))
arm = bpy.data.armatures.new("Hearth Tender rig")
rig = bpy.data.objects.new("Hearth Tender rig", arm)
body = bpy.data.collections.new("Hearth Tender"); scene.collection.children.link(body)
hide = bpy.data.collections.new("Hideable headwear"); body.children.link(hide)
close = bpy.data.collections.new("Fitted clothes"); body.children.link(close); close.hide_render = True
body.objects.link(rig)
bpy.context.view_layer.objects.active = rig
bpy.ops.object.mode_set(mode="EDIT")
aim = {"Hips": "Spine", "Spine": "Chest", "Chest": "Neck", "Neck": "Head"}
for a, b in (("Thigh", "Shin"), ("Shin", "Foot"), ("UpperArm", "Forearm"), ("Forearm", "Hand")):
    for s in (".L", ".R"):
        aim[a + s] = b + s
for n in names:
    e = arm.edit_bones.new(n)
    e.head = J[n]
    if n in aim:
        e.tail = J[aim[n]]
    elif n == "Head":
        e.tail = Vector(J[n]) + Vector((0, 0, 0.2))
    elif n.startswith("Foot"):
        e.tail = Vector(J[n]) + Vector((0, -0.12, -0.06))
    elif n[:4] in ("Hand", "Apro", "Skir"):
        e.tail = Vector(J[n]) + Vector((0, -0.02 if n[0] == "A" else 0.02 if n[0] == "S" else 0, -0.1 if n[0] == "H" else -0.35))
    else:
        e.tail = Vector(J[n]) + Vector((0, -0.03, 0))
    if parent[n]:
        e.parent = arm.edit_bones[parent[n]]
bpy.ops.object.mode_set(mode="OBJECT")
v, f = swap(d["v"]), d["f"]
for name in dict.fromkeys(map(str, d["part"])):
    fi = np.where(d["part"] == name)[0]
    used = np.unique(f[fi])
    re = np.full(len(v), -1); re[used] = np.arange(len(used))
    me = bpy.data.meshes.new(name)
    me.from_pydata(v[used].tolist(), [], re[f[fi]].tolist())
    uv = me.uv_layers.new(name="UVMap")
    q = d["uv"][fi].reshape(-1, 2).copy(); q[:, 1] = 1 - q[:, 1]
    uv.data.foreach_set("uv", q.ravel())
    me.materials.append(mat); me.shade_smooth(); me.update()
    me.normals_split_custom_set((np.repeat(swap(d["nrm"][fi]), 3, 0) * 100).tolist())
    ob = bpy.data.objects.new(name, me)
    (hide if name == "Hair" else close if name.startswith("Fit ") or name == "Tucked skirt" else body).objects.link(ob)
    for k, n in enumerate(names):
        w = np.where(d["j"][used] == k, d["w"][used], 0).sum(1)
        ids = np.where(w > 0)[0]
        if len(ids):
            g = ob.vertex_groups.new(name=n)
            for i in ids:
                g.add([int(i)], float(w[i]), "REPLACE")
    ob.parent = rig
    ob.modifiers.new("Rig", "ARMATURE").object = rig
rig.animation_data_create()
rest = {b.name: b.matrix_local.to_3x3() for b in arm.bones}
for pb in rig.pose.bones:
    pb.rotation_mode = "QUATERNION"
clips = {}
for k in d.files:
    if "|" in k:
        t, n, p = k.split("|"); clips.setdefault(t, []).append((n, p, d[k]))
for title, chans in clips.items():
    act = bpy.data.actions.new(title); act.use_fake_user = True
    rig.animation_data.action = act
    for n, p, val in chans:
        pb = rig.pose.bones[n]; B = rest[n]; Bi = B.inverted(); prev = None
        for i, q in enumerate(val):
            if p == "rotation":
                M = AX @ Quaternion((q[3], q[0], q[1], q[2])).to_matrix() @ AX.transposed()
                r = (Bi @ M @ B).to_quaternion()
                if prev and prev.dot(r) < 0:
                    r.negate()
                prev = pb.rotation_quaternion = r
                pb.keyframe_insert("rotation_quaternion", frame=i, group=n)
            else:
                pb.location = Bi @ (Vector(swap(q[None] * 100)[0]) - Vector(J[n]))
                pb.keyframe_insert("location", frame=i, group=n)
    curves = act.fcurves if hasattr(act, "fcurves") else [c for l in act.layers for s in l.strips for b in s.channelbags for c in b.fcurves]
    for c in curves:
        for kp in c.keyframe_points:
            kp.interpolation = "LINEAR"
rig.animation_data.action = bpy.data.actions["Standing"]
scene.frame_set(0)
rig.show_in_front = True
bpy.context.view_layer.layer_collection.children[body.name].children[close.name].hide_viewport = True
bpy.context.preferences.filepaths.save_version = 0
bpy.ops.wm.save_as_mainfile(filepath=str(HERE / "hearth-tender.blend"), compress=True)
print("saved blend", [o.name for o in body.all_objects], [a.name for a in bpy.data.actions])
