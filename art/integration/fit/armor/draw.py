"""Draw a grid of posed figures in one picture. sheet(path, cells, cols, size): a cell is dict(k, worn, pose, az, el, at=(height, centre x, z), span, label)."""
import sys; sys.path.insert(0, __file__.rsplit('/', 1)[0])
import bpy, bmesh
from lib import *
import rows
KC, IC, MC = {}, {}, {}
def keeper(n): return KC.setdefault(n, None) or KC.__setitem__(n, Keeper(n)) or KC[n]
def item(t): return IC.setdefault(t, None) or IC.__setitem__(t, Item(t)) or IC[t]
FIT = None
def placed(t, kn, tune=None):
    global FIT
    if tune is not None: i = item(t); return Placed(i, keeper(kn), rows.parts(t, keeper(kn), tune[kn][t], i.nodes, i.at))
    FIT = FIT or json.loads((HERE / 'fit.json').read_text()); return Placed(item(t), keeper(kn), FIT[kn][t]['parts'])
def pose_of(k, p):
    if isinstance(p, dict): return p
    if p in ACTS: return k.act(*ACTS[p])
    n, c, u = next(x for x in CLIPS + MOVE if x[0] == p); return k.clip(c, u)
def mats_keeper(k):
    if ('k', k.name) not in MC:
        f = SC / f'{k.name}.png'; SC.mkdir(parents=True, exist_ok=True); im = k.g.j['images'][0]; v = k.g.j['bufferViews'][im['bufferView']]; f.write_bytes(k.g.b[v.get('byteOffset', 0):v.get('byteOffset', 0) + v['byteLength']])
        m = bpy.data.materials.new(k.name); m.use_nodes = True; b = m.node_tree.nodes['Principled BSDF']; t = m.node_tree.nodes.new('ShaderNodeTexImage'); t.image = bpy.data.images.load(str(f)); t.image.alpha_mode = 'CHANNEL_PACKED'; m.node_tree.links.new(t.outputs[0], b.inputs['Base Color']); b.inputs['Roughness'].default_value = .9; b.inputs['Specular IOR Level'].default_value = .1; MC['k', k.name] = m
    return MC['k', k.name]
def mats_item(it):
    if it.tag not in MC:
        MC[it.tag] = []
        for n, p in it.mats: m = bpy.data.materials.new(n); m.use_nodes = True; b = m.node_tree.nodes['Principled BSDF']; b.inputs['Base Color'].default_value = p.get('baseColorFactor', [1, 1, 1, 1]); b.inputs['Roughness'].default_value = max(.55, p.get('roughnessFactor', 1)); b.inputs['Metallic'].default_value = p.get('metallicFactor', 0) * .3; MC[it.tag].append(m)
    return MC[it.tag]
def figure(c, tune=None):
    """[(vertices, corner normals, faces, material index, materials, uv or None)] in glTF axes."""
    k = keeper(c['k']); D = pose_of(k, c.get('pose', 'rest')); w = c['worn']; st = dict(states(w)); st.update(c.get('states', {})); p, n = k.skin(D, True); F = k.F[k.tris(**st)]; r = [(p, n, F, np.zeros(len(F), int), [mats_keeper(k)], k.UV)]
    for t in w: q = placed(t, c['k'], tune); p, n = q.pose(D, True); f = itris(q.it, w); r.append((p, n, q.it.F[f], q.it.M[f], mats_item(q.it), None))
    return r, D, k
def sheet(path, cells, cols, size=(300, 480), tune=None, spp=12, bg=(.30, .33, .35)):
    s = bpy.context.scene
    for o in list(bpy.data.objects): bpy.data.objects.remove(o)
    for m in list(bpy.data.meshes): bpy.data.meshes.remove(m)
    W, H = size; rws = -(-len(cells) // cols); u = 1. / H; asp = W / H; tm = bpy.data.materials.get('txt') or bpy.data.materials.new('txt'); tm.use_nodes = True; tm.node_tree.nodes['Principled BSDF'].inputs['Base Color'].default_value = (0, 0, 0, 1)
    for i, c in enumerate(cells):
        cx, cy = (i % cols + .5) * asp, -(i // cols + .5); fig, D, k = figure(c, tune); span = c.get('span', 2.05); at = np.array(c.get('at', (0, .98, 0)), float)
        if c.get('follow'): at = app(D[c['follow']], k.head[c['follow']]) + at
        R = rows.pitch(c.get('el', 4)) @ rows.yaw(-c.get('az', 0))
        for p, n, F, M, ms, uv in fig:
            q = (p - at) @ R.T / span; n = n @ R.T; use, inv = np.unique(F, return_inverse=True); f = inv.reshape(-1, 3); v = q[use]; bl = np.stack([v[:, 0] + cx, -v[:, 2] * 1., v[:, 1] + cy], 1)
            me = bpy.data.meshes.new('m'); me.vertices.add(len(bl)); me.vertices.foreach_set('co', bl.ravel()); me.loops.add(f.size); me.loops.foreach_set('vertex_index', f.ravel()); me.polygons.add(len(f)); me.polygons.foreach_set('loop_start', np.arange(0, f.size, 3)); me.polygons.foreach_set('material_index', M)
            for m in ms: me.materials.append(m)
            if uv is not None: l = me.uv_layers.new(); l.data.foreach_set('uv', (uv[F.ravel()] * [1, -1] + [0, 1]).ravel())
            me.update(); nn = n[F.ravel()]; me.normals_split_custom_set(np.stack([nn[:, 0], -nn[:, 2], nn[:, 1]], 1).tolist()); o = bpy.data.objects.new('o', me); s.collection.objects.link(o)
            lo, hi = bl.min(0), bl.max(0); X = asp / 2 - .004; Y = .496
            if lo[0] < cx - X or hi[0] > cx + X or lo[2] < cy - Y or hi[2] > cy + Y:
                b = bmesh.new(); b.from_mesh(me)
                for co, no in (((cx - X, 0, 0), (-1, 0, 0)), ((cx + X, 0, 0), (1, 0, 0)), ((0, 0, cy - Y), (0, 0, -1)), ((0, 0, cy + Y), (0, 0, 1))): bmesh.ops.bisect_plane(b, geom=b.verts[:] + b.edges[:] + b.faces[:], plane_co=co, plane_no=no, clear_outer=True)
                b.to_mesh(me); b.free()
        if c.get('label'):
            t = bpy.data.curves.new('t', 'FONT'); t.body = c['label']; t.size = 15 * u; t.materials.append(tm); o = bpy.data.objects.new('t', t); o.location = (cx - asp / 2 + .01, -3, cy + .5 - 16 * u); o.rotation_euler = (math.pi / 2, 0, 0); o.visible_shadow = False; s.collection.objects.link(o)
    r = s.render; r.engine = 'CYCLES'; s.cycles.device = 'CPU'; s.cycles.samples = spp; s.cycles.use_adaptive_sampling = False; s.cycles.use_denoising = True; s.cycles.max_bounces = 2; s.view_settings.view_transform = 'Standard'; r.image_settings.file_format = 'JPEG'; r.image_settings.quality = 91; r.resolution_x, r.resolution_y = W * cols, H * rws; r.filepath = str(path)
    w = s.world or bpy.data.worlds.new('w'); s.world = w; w.use_nodes = True; g = w.node_tree.nodes['Background'].inputs; g[0].default_value = (*bg, 1); g[1].default_value = .9
    cam = bpy.data.objects.new('c', bpy.data.cameras.new('c')); s.collection.objects.link(cam); s.camera = cam; cam.data.type = 'ORTHO'; cam.data.ortho_scale = max(asp * cols, rws); cam.location = (asp * cols / 2, -10, -rws / 2); cam.rotation_euler = (math.pi / 2, 0, 0)
    l = bpy.data.objects.new('l', bpy.data.lights.new('l', 'SUN')); l.data.energy = 3; l.data.angle = .05; import mathutils; l.rotation_euler = mathutils.Vector((.35, .75, -.55)).to_track_quat('-Z', 'Y').to_euler(); s.collection.objects.link(l); bpy.ops.render.render(write_still=True); print('DREW', path)
