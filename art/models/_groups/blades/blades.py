"""Shared blade-family helpers. Coordinates are concept pixels from views/0.png:
x = column, z = row (down is large), y or h = depth from the blade plane."""
import bpy, bmesh, math, pathlib
from mathutils import Vector

MODELS = pathlib.Path(__file__).resolve().parents[2]
PALETTE = {
    'Adamant plum': (104, 79, 111), 'Adamant deep': (62, 47, 69), 'Adamant pale': (136, 112, 143), 'Adamant edge': (158, 128, 166),
    'Adamant blade': (138, 103, 160), 'Adamant blade shade': (84, 62, 102), 'Adamant light': (214, 178, 234), 'Adamant lilac': (156, 138, 162), 'Adamant lilac edge': (192, 174, 200),
    'Mithril': (184, 192, 173), 'Mithril shade': (142, 150, 131), 'Mithril jade shade': (132, 145, 124), 'Gold shade': (160, 114, 58), 'Mithril edge': (226, 230, 215), 'Mithril jade': (155, 166, 147),
    'Mithril jade edge': (186, 200, 176), 'Gold': (198, 148, 82), 'Gold edge': (234, 196, 134),
    'Bronze': (190, 145, 100), 'Bronze edge': (222, 182, 134), 'Bronze shadow': (138, 98, 62),
    'Bronze shade': (148, 108, 71), 'Iron shade': (116, 112, 113), 'Steel shade': (158, 154, 156),
    'Adamant lilac shade': (126, 110, 132),
    'Iron': (148, 143, 143), 'Iron edge': (186, 181, 181), 'Iron shadow': (100, 97, 98),
    'Steel': (194, 190, 192), 'Steel edge': (230, 227, 229),
    'Leather red': (130, 74, 70), 'Leather brown': (136, 84, 79), 'Leather plum': (116, 72, 71),
    'Leather groove': (72, 41, 38),
}


def srgb(c):
    return tuple(((v / 255 + .055) / 1.055) ** 2.4 for v in c) + (1,)


def interp(table, z):
    """Linear lookup in [(z, value...), ...]."""
    if z <= table[0][0]: return table[0][1:]
    for a, b in zip(table, table[1:]):
        if z <= b[0]:
            t = (z - a[0]) / (b[0] - a[0])
            return tuple(p + (q - p) * t for p, q in zip(a[1:], b[1:]))
    return table[-1][1:]


class Part:
    def __init__(self, name):
        self.name, self.bm, self.made, self.mats, self.bevel, self.lines = name, bmesh.new(), {}, [], None, None

    def mat(self, m):
        if m not in self.mats: self.mats.append(m)
        return self.mats.index(m)

    def vert(self, x, y, z):
        k = (round(x, 3), round(y, 3), round(z, 3))
        if k not in self.made: self.made[k] = self.bm.verts.new((x, y, -z))
        return self.made[k]

    def face(self, pts, m):
        vs = []
        for p in pts:
            v = self.vert(*p)
            if v not in vs: vs.append(v)
        if len(vs) > 2: self.bm.faces.new(vs).material_index = self.mat(m)

    def relief(self, faces, wall):
        """Flat polygons of (x, z, h), copied front and back; open borders get side walls."""
        count = {}
        for pts, m in faces:
            self.face([(x, -h, z) for x, z, h in pts], m)
            self.face([(x, h, z) for x, z, h in reversed(pts)], m)
            ring = [p for i, p in enumerate(pts) if p != pts[i - 1]]
            for a, b in zip(ring, ring[1:] + ring[:1]):
                count.setdefault(frozenset((a, b)), []).append((a, b))
        for e in count.values():
            if len(e) == 1:
                (ax, az, ah), (bx, bz, bh) = e[0]
                self.face([(ax, -ah, az), (ax, ah, az), (bx, bh, bz), (bx, -bh, bz)], wall)
        return self

    def loft(self, rings, mats, caps=(None, None)):
        """Join equal rings of (x, y, z). mats: one name or one per strip."""
        n, k = len(rings[0]), len(rings) - 1
        if isinstance(mats, str): mats = [mats] * k
        for i in range(k):
            for j in range(n):
                self.face([rings[i][j], rings[i][(j + 1) % n], rings[i + 1][(j + 1) % n], rings[i + 1][j]], mats[i])
        self.face(rings[0], caps[0] or mats[0]); self.face(rings[-1], caps[1] or mats[-1])
        return self

    def cut(self, width, material, low=14, high=100, lines=None):
        """Bevel convex edges in an angle range, or only the named (x, z, h) lines on both faces."""
        self.bevel = (width, material, low, high)
        self.lines = lines and {frozenset((self.vert(a[0], s * a[2], a[1]), self.vert(b[0], s * b[2], b[1])))
                                for l in lines for a, b in zip(l, l[1:]) for s in (1, -1)}
        return self


def blade(name, rows, mats, wall, tip):
    """rows: base-to-tip lists of (x, z, h); tip: (x, z)."""
    faces = []
    for a, b in zip(rows, rows[1:]):
        for j, m in enumerate(mats): faces.append(([a[j], a[j + 1], b[j + 1], b[j]], m))
    t = (tip[0], tip[1], 0)
    for j, m in enumerate(mats): faces.append(([rows[-1][j], rows[-1][j + 1], t], m))
    return Part(name).relief(faces, wall)


def section(z, a, x, b, h, ql=2.5, qr=2.5, rib=3., low=.16):
    """One blade row: edge a, crest x, edge b, with lit strips at the edges and beside the crest."""
    ql, qr, rib = min(ql, (x - a) * .3), min(qr, (b - x) * .3), min(rib, (x - a) * .25)
    return [(a, z, 0), (a + ql, z, h * max(low, ql / (x - a))), (x - rib, z, h * .97), (x, z, h),
            (b - qr, z, h * max(low, qr / (b - x))), (b, z, 0)]


def ridged(name, C, table, metal, tip, sink, shrink=.75, **kw):
    """Symmetric straight blade from (z, half width, half depth), base first."""
    rows = [section(z, C - w, C, C + w, h, **kw) for z, w, h in table]
    rows.insert(0, [(C + (x - C) * shrink, sink, h * .8) for x, z, h in rows[0]])
    return blade(name, rows, [metal + ' edge', metal, metal + ' edge', metal + ' shade', metal], metal, (C, tip))


def collar(name, C, rings, mats, shape=None, **kw):
    """Stacked chamfered rings from (z, half width, half depth)."""
    return Part(name).loft([(shape or box8)(C, z, w, d, **kw) for z, w, d in rings], mats)


def ell(cx, z, hw, hd, n=8, phase=0., tilt=0., power=2.):
    """Superellipse ring in the horizontal plane."""
    r = []
    for i in range(n):
        a = 2 * math.pi * i / n + phase
        c, s = math.cos(a), math.sin(a)
        c, s = (math.copysign(abs(v) ** (2 / power), v) for v in (c, s))
        r.append((cx + hw * c, hd * s, z + tilt * c))
    return r


def box8(cx, z, hw, hd, cx_=.62, cy_=.5):
    """Chamfered rectangle ring."""
    a, b = hw * cx_, hd * cy_
    return [(cx + x, y, z) for x, y in ((hw, -b), (hw, b), (a, hd), (-a, hd), (-hw, b), (-hw, -b), (-a, -hd), (a, -hd))]


def lens(cx, cz, rx, rz, y, n=14, shape=None, phase=0.):
    """Ring facing the front, for discs and studs."""
    r = []
    for i in range(n):
        a = 2 * math.pi * i / n + phase
        k = shape(a) if shape else 1
        r.append((cx + rx * k * math.cos(a), y, cz + rz * k * math.sin(a)))
    return r


def grip(center, seams, size, leather, tilts=None, n=8, phase=0., gap=1.1, deep=.91, power=2.):
    """Wrapped grip: one raised turn between each pair of seams. center and size are z tables."""
    p, rings, mats = Part('Grip'), [], []
    tilts = tilts or [0] * len(seams)
    def ring(z, k, t):
        (c,), (w, d) = interp(center, z), interp(size, z)
        return ell(c, z, w * k, d * k, n, phase, t, power)
    for i, (a, b) in enumerate(zip(seams, seams[1:])):
        k = 1 + (.018 if i % 2 else -.006)
        last = i == len(seams) - 2
        rings += [ring(a + (gap if i else 0), k, tilts[i]), ring(b - (0 if last else gap), k * .985, tilts[i + 1])]
        mats += [leather]
        if not last:
            rings.append(ring(b, deep, tilts[i + 1])); mats += ['Leather groove', 'Leather groove']
    return p.loft(rings, mats)


def finish(tag, parts, length_m, span_px, origin):
    """Scale, bevel, build objects, save ID.blend and ID.glb."""
    bpy.ops.wm.read_factory_settings(use_empty=True)
    scene, u, out = bpy.context.scene, length_m / span_px, MODELS / tag
    ox, oz = origin
    for p in parts:
        bm = p.bm
        for v in bm.verts: v.co = Vector(((v.co.x - ox) * u, v.co.y * u, (v.co.z + oz) * u))
        bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
        if bm.calc_volume(signed=True) < 0: bmesh.ops.reverse_faces(bm, faces=bm.faces)
        if p.bevel:
            w, m, lo, hi = p.bevel
            i = p.mat(m)
            es = [e for e in bm.edges if e.is_manifold and lo < math.degrees(e.calc_face_angle(0)) < hi
                  and e.is_convex] if not p.lines else [e for e in bm.edges if frozenset(e.verts) in p.lines]
            bmesh.ops.bevel(bm, geom=es, offset=w * u, offset_type='OFFSET', segments=1, affect='EDGES',
                            material=i, clamp_overlap=True, profile=.5)
            bmesh.ops.dissolve_degenerate(bm, edges=bm.edges, dist=2e-5)
        bmesh.ops.triangulate(bm, faces=[f for f in bm.faces if len(f.verts) > 4])
        me = bpy.data.meshes.new(f'{tag} {p.name}'); bm.to_mesh(me); bm.free()
        ob = bpy.data.objects.new(f'{tag} {p.name}', me); scene.collection.objects.link(ob); ob.select_set(True)
        for m in p.mats:
            mat = bpy.data.materials.get(m)
            if not mat:
                mat = bpy.data.materials.new(m); mat.use_nodes = True; mat.diffuse_color = srgb(PALETTE[m])
                s = mat.node_tree.nodes['Principled BSDF'].inputs
                s['Base Color'].default_value = srgb(PALETTE[m]); s['Metallic'].default_value = 0
                s['Roughness'].default_value = .9 if 'Leather' in m else .7
            me.materials.append(mat)
        bpy.context.view_layer.objects.active = ob
    bpy.ops.wm.save_as_mainfile(filepath=str(out / f'{tag}.blend'))
    bpy.ops.export_scene.gltf(filepath=str(out / f'{tag}.glb'), use_selection=True, export_apply=True, export_format='GLB')
    print('EXPORTED', tag)
