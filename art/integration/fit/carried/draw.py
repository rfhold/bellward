"""Blender side: build figures from base.py data and render them. Import inside Blender only."""
import math, sys
import bpy, numpy as np
from mathutils import Vector
import base

MAT, IMG = {}, {}


def start(samples=20, threads=3):
    bpy.ops.wm.read_factory_settings(use_empty=True); s = bpy.context.scene; r = s.render; r.engine = "CYCLES"; s.cycles.samples = samples; s.cycles.use_denoising = False
    s.cycles.max_bounces = 3; r.threads_mode = "FIXED"; r.threads = threads; s.view_settings.view_transform = "Standard"; r.image_settings.file_format = "JPEG"; r.image_settings.quality = 92
    s.world = bpy.data.worlds.new("w"); s.world.use_nodes = True; g = s.world.node_tree.nodes["Background"].inputs; g[0].default_value = (.32, .35, .37, 1); g[1].default_value = .95
    c = bpy.data.objects.new("c", bpy.data.cameras.new("c")); s.collection.objects.link(c); s.camera = c; c.data.type = "ORTHO"; c.data.clip_end = 200
    l = bpy.data.objects.new("l", bpy.data.lights.new("l", "SUN")); l.data.energy = 2.9; l.data.angle = .05; l.parent = c; l.rotation_euler = Vector((.6, -.75, -.5)).to_track_quat("-Z", "Y").to_euler(); s.collection.objects.link(l); MAT.clear(); IMG.clear()


def material(key, col=None, img=None):
    if key in MAT: return MAT[key]
    m = bpy.data.materials.new(str(key)); m.use_nodes = True; n = m.node_tree.nodes; b = n["Principled BSDF"]; b.inputs["Roughness"].default_value = .75; b.inputs["Specular IOR Level"].default_value = .2
    if img is not None:
        f = base.WORK / f"{key}.png"
        if not f.exists(): f.write_bytes(img)
        t = n.new("ShaderNodeTexImage"); t.image = bpy.data.images.load(str(f)); t.image.alpha_mode = "CHANNEL_PACKED"; m.node_tree.links.new(t.outputs["Color"], b.inputs["Base Color"])
    else: b.inputs["Base Color"].default_value = (*col[:3], 1)
    MAT[key] = m; return m


def mesh(p, f, mat, uv=None, at=(0, 0, 0), yaw=0.):
    """glTF points, turned about the vertical by yaw degrees, moved to Blender position at."""
    c, s = math.cos(math.radians(yaw)), math.sin(math.radians(yaw)); q = np.stack([p[:, 0], -p[:, 2], p[:, 1]], 1); q = np.stack([q[:, 0] * c - q[:, 1] * s, q[:, 0] * s + q[:, 1] * c, q[:, 2]], 1) + np.asarray(at)
    me = bpy.data.meshes.new("m"); me.from_pydata(q.tolist(), [], np.asarray(f).tolist()); me.materials.append(mat)
    if uv is not None:
        u = me.uv_layers.new(name="u"); co = uv[np.array([l.vertex_index for l in me.loops])]; u.data.foreach_set("uv", np.c_[co[:, 0], 1 - co[:, 1]].astype("f4").ravel())
    o = bpy.data.objects.new("m", me); bpy.context.scene.collection.objects.link(o); return o


def keeper(k, D, tri, at=(0, 0, 0), yaw=0.): return mesh(k.skin(D), k.f[tri], material(k.name, img=k.png()), k.uv, at, yaw)


def pieces(D, ps, at=(0, 0, 0), yaw=0., tint=None): return [mesh(base.posed(D, x), x["f"], material(tuple(round(v, 4) for v in (tint or x["col"])), tint or x["col"]), None, at, yaw) for x in ps]


def shot(path, az, el, at, height, w, h):
    s = bpy.context.scene; c = s.camera; a, e = math.radians(az), math.radians(el); d = Vector((math.sin(a) * math.cos(e), -math.cos(a) * math.cos(e), math.sin(e)))
    c.location = Vector(at) + d * 40; c.rotation_euler = (-d).to_track_quat("-Z", "Y").to_euler(); c.data.sensor_fit = "VERTICAL"; c.data.ortho_scale = height; s.render.resolution_x, s.render.resolution_y = w, h; s.render.resolution_percentage = 100; s.render.filepath = str(path); bpy.ops.render.render(write_still=True)


def label(text, at, size=.07):
    c = bpy.data.curves.new("t", "FONT"); c.body = text; c.size = size; c.align_x = "CENTER"; o = bpy.data.objects.new("t", c); o.location = at; o.rotation_euler = (math.pi / 2, 0, 0); m = material("ink", (.01, .01, .01)); c.materials.append(m); bpy.context.scene.collection.objects.link(o); return o


def args(): return sys.argv[sys.argv.index("--") + 1:]
