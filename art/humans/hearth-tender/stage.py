"""Render stage for exported GLBs: one matched camera and one light rig for every model."""
import sys
from pathlib import Path

import bpy
import numpy as np
from mathutils import Matrix, Vector

sys.path.insert(0, str(Path(__file__).resolve().parent))
import kit

B = np.array([[1, 0, 0], [0, 0, -1], [0, 1, 0]])


def ranges(mesh):
    return {k: {t: tuple(r) for t, r in v.items()} for k, v in mesh.data["regions"].to_dict().items()} if hasattr(mesh.data.get("regions"), "to_dict") else {}


def show(mesh, fit=(), hide=()):
    """Keep only the drawn index ranges: loose everywhere except the regions named in fit; hide drops a region."""
    import bmesh

    keep = np.zeros(len(mesh.data.polygons), bool)
    for k, v in ranges(mesh).items():
        if k in hide:
            continue
        want = {x.split(":")[0]: (x.split(":") + ["fitted"])[1] for x in fit}
        a, n = v[want.get(k, "loose")]
        keep[a // 3 : (a + n) // 3] = True
    bm = bmesh.new(); bm.from_mesh(mesh.data); bm.faces.ensure_lookup_table()
    bmesh.ops.delete(bm, geom=[f for f, k in zip(bm.faces, keep) if not k], context="FACES")
    bm.to_mesh(mesh.data); bm.free()


def packed(mesh):
    """Alpha is dye amount, not opacity. Blender must not multiply it into the colour."""
    im = next(n.image for n in mesh.data.materials[0].node_tree.nodes if n.type == "TEX_IMAGE")
    im.alpha_mode = "CHANNEL_PACKED"
    return im


def dye(mesh, colour):
    """Preview the alpha contract: mix(texture, dye * texture brightness / cloth brightness, alpha). colour is sRGB 0-255."""
    im = packed(mesh); nt = mesh.data.materials[0].node_tree
    a = np.empty(len(im.pixels), "f4"); im.pixels.foreach_get(a); a = a.reshape(-1, 4)
    lin = lambda c: np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4)
    ref = float(np.median(lin(a[a[:, 3] > 0.99][:, :3]) @ [0.2126, 0.7152, 0.0722]))
    tx = next(n for n in nt.nodes if n.type == "TEX_IMAGE"); bs = next(n for n in nt.nodes if n.type == "BSDF_PRINCIPLED")
    bw = nt.nodes.new("ShaderNodeRGBToBW"); k = nt.nodes.new("ShaderNodeMath"); k.operation = "DIVIDE"; k.inputs[1].default_value = ref
    m = nt.nodes.new("ShaderNodeVectorMath"); m.operation = "SCALE"; m.inputs[0].default_value = lin(np.array(colour) / 255.0)
    x = nt.nodes.new("ShaderNodeMix"); x.data_type = "RGBA"
    s = [i for i in x.inputs if i.enabled]
    nt.links.new(tx.outputs["Color"], bw.inputs[0]); nt.links.new(bw.outputs[0], k.inputs[0]); nt.links.new(k.outputs[0], m.inputs["Scale"])
    nt.links.new(tx.outputs["Alpha"], s[0]); nt.links.new(tx.outputs["Color"], s[1]); nt.links.new(m.outputs[0], s[2])
    nt.links.new(next(o for o in x.outputs if o.enabled), bs.inputs["Base Color"])


def load(path, grey=False, hair=True, fit=(), hide=(), raw=False):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    s = bpy.context.scene
    s.render.fps = 30
    bpy.ops.import_scene.gltf(filepath=str(path))
    rig = next(o for o in s.objects if o.type == "ARMATURE")
    mesh = next(o for o in s.objects if o.type == "MESH" and o.find_armature() == rig)
    packed(mesh)
    if raw:
        pass
    elif ranges(mesh):
        show(mesh, tuple(fit) + (() if hair else ("hair",)), hide)
    elif not hair:
        a, n = mesh.data["hair_index_start"] // 3, mesh.data["hair_index_count"] // 3
        import bmesh

        bm = bmesh.new(); bm.from_mesh(mesh.data); bm.faces.ensure_lookup_table()
        bmesh.ops.delete(bm, geom=bm.faces[a : a + n], context="FACES")
        bm.to_mesh(mesh.data); bm.free()
    if grey:
        m = bpy.data.materials.new("grey"); m.diffuse_color = (0.5, 0.5, 0.5, 1)
        next(n for n in m.node_tree.nodes if n.type == "BSDF_PRINCIPLED").inputs["Base Color"].default_value = (0.42, 0.42, 0.42, 1)
        next(n for n in m.node_tree.nodes if n.type == "BSDF_PRINCIPLED").inputs["Roughness"].default_value = 1
        mesh.data.materials[0] = m
    else:
        for n in mesh.data.materials[0].node_tree.nodes:
            if n.type == "BSDF_PRINCIPLED":
                n.inputs["Roughness"].default_value = 1
                n.inputs["Specular IOR Level"].default_value = 0
    return (s, rig, mesh) + light(s)[1:]


def light(s):
    s.render.engine = "CYCLES"; s.cycles.device = "CPU"; s.cycles.samples = 20; s.cycles.use_denoising = False
    s.cycles.max_bounces = 2; s.render.threads_mode = "FIXED"; s.render.threads = 2
    s.view_settings.view_transform = "Standard"
    s.render.film_transparent = True
    w = bpy.data.worlds.new("w"); s.world = w
    bg = next((n for n in w.node_tree.nodes if n.type == "BACKGROUND"), None)
    bg.inputs[0].default_value = (1, 1, 1, 1); bg.inputs[1].default_value = 0.32
    sun = bpy.data.lights.new("key", "SUN"); sun.energy = 2.4; sun.angle = 0.12
    so = bpy.data.objects.new("key", sun); s.collection.objects.link(so)
    cam = bpy.data.objects.new("cam", bpy.data.cameras.new("cam")); s.collection.objects.link(cam); s.camera = cam
    bpy.ops.mesh.primitive_plane_add(size=12); bpy.context.object.is_shadow_catcher = True
    return s, cam, so


def aim_light(so, R):
    d = Vector(B @ R @ kit.KEY)
    so.rotation_euler = d.to_track_quat("Z", "Y").to_euler()


def match(s, cam, so, box, scale=1.0):
    """Painting camera, cropped to a pixel box."""
    x0, y0, x1, y1 = box
    F = kit.SIZE / kit.INVD
    pos = (np.array([0, 0, 1 / kit.INVD]) @ kit.R.T - kit.CENTER) * kit.RATIO * 0.01
    M = np.eye(4); M[:3, :3] = B @ kit.R; M[:3, 3] = B @ pos
    cam.matrix_world = Matrix(M.tolist())
    W, H = x1 - x0, y1 - y0
    m = max(W, H)
    c = cam.data; c.sensor_fit = "AUTO"; c.angle = 2 * np.arctan(m / 2 / F); c.clip_end = 100
    c.shift_x = ((x0 + x1) / 2 - (kit.SIZE / 2 - kit.OX)) / m
    c.shift_y = -((y0 + y1) / 2 - (kit.SIZE / 2 - kit.OY)) / m
    s.render.resolution_x, s.render.resolution_y = round(W * scale), round(H * scale)
    aim_light(so, kit.R)


def orbit(s, cam, so, yaw, target, size, wh, alt=4.0, light=None):
    a, b = np.radians([yaw, alt])
    c, si, d, t = np.cos(a), np.sin(a), np.cos(b), np.sin(b)
    R = np.array([[c, 0, -si], [0, 1, 0], [si, 0, c]]).T.T @ np.array([[1, 0, 0], [0, d, t], [0, -t, d]])
    M = np.eye(4); M[:3, :3] = B @ R; M[:3, 3] = B @ (np.array(target, float) + R @ [0, 0, 8])
    cam.matrix_world = Matrix(M.tolist())
    cam.data.shift_x = cam.data.shift_y = 0
    cam.data.type = "PERSP"; cam.data.angle = 2 * np.arctan(size / 2 / 8); cam.data.sensor_fit = "AUTO"
    s.render.resolution_x, s.render.resolution_y = wh
    aim_light(so, R if light is None else light)


def shot(s, path):
    s.render.filepath = str(path); s.render.image_settings.file_format = "PNG"; s.render.image_settings.color_mode = "RGBA"
    bpy.ops.render.render(write_still=True)
