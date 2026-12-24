"""Panel modelling helpers for Bellward leg armor (panel core adapted from _groups/helmets/forge.py).
One leg is built in its shin-bone frame, then written as separate L and R parts. Coordinates are concept pixels:
x = half width from the centre line, y = side-view column (front small), z = row (down large)."""
import bpy, bmesh, json, math, pathlib
MODELS = pathlib.Path(__file__).resolve().parents[2]

def srgb(c): return tuple(((v / 255 + .055) / 1.055) ** 2.4 if v > 10 else v / 255 / 12.92 for v in c) + (1,)
def lerp(a, b, t): return tuple(p + (q - p) * t for p, q in zip(a, b))
def add(p, *d): return tuple(a + b for a, b in zip(p, d))
def spline(P, ts):
    """Catmull-Rom through P, sampled at fractional knot numbers."""
    r = []
    for t in ts:
        i = min(int(t), len(P) - 2); u = t - i
        a, b, c, d = P[max(i - 1, 0)], P[i], P[i + 1], P[min(i + 2, len(P) - 1)]
        r.append(tuple(.5 * (2*q + (s-p)*u + (2*p-5*q+4*s-w)*u*u + (3*q-p-3*s+w)*u**3) for p, q, s, w in zip(a, b, c, d)))
    return r
def even(P, n): return spline(P, [i * (len(P) - 1) / (n - 1) for i in range(n)])

def planar(ob):
    """Triangulate without slivers while every panel keeps its own shading normal."""
    me = ob.data; N = [tuple(c.vector) for c in me.corner_normals]
    b = bmesh.new(); b.from_mesh(me); b.faces.ensure_lookup_table(); src = b.faces.layers.int.new('src'); keep = {}
    for f in b.faces:
        f[src] = f.index
        for l in f.loops: keep[f.index, l.vert.index] = N[l.index]
    bmesh.ops.triangulate(b, faces=[f for f in b.faces if len(f.verts) > 3], quad_method='BEAUTY', ngon_method='BEAUTY')
    b.verts.index_update(); b.faces.ensure_lookup_table()
    out = [keep[f[src], l.vert.index] for f in b.faces for l in f.loops]
    b.faces.layers.int.remove(src); b.to_mesh(me); b.free(); me.normals_split_custom_set(out)

def flip(src):
    """Mirrored copy in X with its corner normals carried over."""
    N = {(p.index, src.loops[l].vertex_index): tuple(src.corner_normals[l].vector) for p in src.polygons for l in p.loop_indices}
    me = src.copy(); b = bmesh.new(); b.from_mesh(me)
    for v in b.verts: v.co.x = -v.co.x
    bmesh.ops.reverse_faces(b, faces=b.faces); b.to_mesh(me); b.free()
    out = [None] * len(me.loops)
    for p in me.polygons:
        for l in p.loop_indices: n = N[p.index, me.loops[l].vertex_index]; out[l] = (-n[0], n[1], n[2])
    me.normals_split_custom_set(out); return me

def ring(x, yf, yr, z, ang, ym=None, tilt=0, p=1.0):
    """Half ring of points at angles 0 (front) to 180 (rear); tilt lowers the rear edge, p<1 squares the plan."""
    ym = (yf + yr) / 2 if ym is None else ym; r = []
    for d in ang:
        s, c = math.sin(math.radians(d)), math.cos(math.radians(d))
        s = 0 if d in (0, 180) else s ** p; c = math.copysign(abs(c) ** p, c) if abs(c) > 1e-6 else 0
        r.append((x * s, ym - (ym - yf) * c if c > 0 else ym - (yr - ym) * c, z + tilt * (1 - c) / 2))
    return r

PLAN = [(0,-1),(.36,-.80),(.70,-.52),(.93,-.18),(1,.12),(.90,.55),(.52,.88),(0,1)]
def oval(x, yf, yr, z, plan=PLAN, ym=None, dz=0):
    """Half ring on a keel-fronted plan; dz lifts the points nearer the sides."""
    m = (yf + yr) / 2 if ym is None else ym
    return [(x * u, m + v * ((m - yf) if v < 0 else (yr - m)), z + dz * u) for u, v in plan]

class Scene:
    def __init__(self, tag, unit, y0, z0, sx=1, sz=1):
        bpy.ops.wm.read_factory_settings(use_empty=True)
        self.tag, self.U, self.y0, self.z0, self.mats, self.lines, self.obs = tag, unit, y0, z0, {}, [], []
        self.out = MODELS / tag; self.sx, self.sz = sx, sz
    def mat(self, name, rgb, rough=.72):
        m = bpy.data.materials.new(name); m.use_nodes = True; m.diffuse_color = srgb(rgb)
        s = m.node_tree.nodes['Principled BSDF']; s.inputs['Base Color'].default_value = srgb(rgb)
        s.inputs['Roughness'].default_value = rough; s.inputs['Metallic'].default_value = 0
        self.mats[name] = m; return name
    def part(self, name, mirror=True): return Part(self, name, mirror)
    def finish(self, sep=.11):
        """Built leg becomes L (+X); a mirrored copy becomes R. Each part's origin is its own knee joint (ankle for boots)."""
        for ob in self.obs:
            r = ob.copy(); r.data = flip(ob.data); bpy.context.scene.collection.objects.link(r)
            base = ob.name; ob.name = ob.data.name = base + ' L'; r.name = r.data.name = base + ' R'
            ob.location.x, r.location.x = sep, -sep
        bpy.ops.object.select_all(action='SELECT')
        bpy.ops.wm.save_as_mainfile(filepath=str(self.out / f'{self.tag}.blend'), compress=True)
        bpy.ops.export_scene.gltf(filepath=str(self.out / f'{self.tag}.glb'), use_selection=True, export_apply=True, export_format='GLB')
        for p in self.out.glob('*.blend1'): p.unlink()

class Part:
    def __init__(self, S, name, mirror):
        self.S, self.name, self.sides = S, name, (1, -1) if mirror else (1,)
        self.bm = bmesh.new(); self.made, self.hard, self.edge, self.slots = {}, set(), set(), []
    def vert(self, p, side=1):
        x = p[0] * side; k = (round(x, 2), round(p[1], 2), round(p[2], 2)); S = self.S
        if k not in self.made: self.made[k] = self.bm.verts.new((x * S.U * S.sx, (p[1] - S.y0) * S.U, (S.z0 - p[2]) * S.U * S.sz))
        return self.made[k]
    def face(self, pts, mat, soft=(), plain=()):
        """Panel plus mirror. soft edges shade smooth; plain edges are sharp without a lit bevel."""
        if mat not in self.slots: self.slots.append(mat)
        for side in self.sides:
            vs = []
            for p in pts:
                v = self.vert(p, side)
                if v not in vs: vs.append(v)
            if len(vs) < 3: continue
            f = self.bm.faces.new(vs); f.material_index = self.slots.index(mat)
            for i, p in enumerate(pts):
                a, b = self.vert(p, side), self.vert(pts[(i + 1) % len(pts)], side)
                if a is b or i in soft: continue
                k = frozenset((a, b)); self.hard.add(k)
                if i not in plain: self.edge.add(k)
                if side == 1: self.S.lines.append((p, pts[(i + 1) % len(pts)]))
    def grid(self, cols, mat, soft_u=True, soft_v=True, ends=(0, 0, 0, 0), plain=False, lit=(1, 1, 1, 1)):
        """cols[i][j]; interior edges soft. ends flags soft, lit flags bevelled (first col, last col, first row, last row)."""
        n, m = len(cols) - 1, len(cols[0]) - 1
        for i in range(n):
            for j in range(m):
                s = set()
                if (soft_v if j else ends[2]): s.add(3)
                if (soft_v if j < m - 1 else ends[3]): s.add(1)
                if (soft_u if i else ends[0]): s.add(0)
                if (soft_u if i < n - 1 else ends[1]): s.add(2)
                self.face([cols[i][j], cols[i][j+1], cols[i+1][j+1], cols[i+1][j]], mat, s,
                          range(4) if plain else [k for k, on in ((0, i or lit[0]), (2, i < n - 1 or lit[1]), (3, j or lit[2]), (1, j < m - 1 or lit[3])) if not on])
    def strip(self, a, b, mat, plain=False, soft=True, ends=(0, 0, 0, 0)): self.grid([a, b], mat, True, soft, ends, plain)
    def lathe(self, rings, mats, rows=(), lit=(), ribs=False, lit_ribs=()):
        """Skin half rings. mats per gap; rows = ring indices shaded as creases, lit = bevelled ones; ribs = sharp verticals."""
        n = len(rings[0]) - 1; ribs = set(range(n + 1)) if ribs is True else set(ribs or ())
        for j, m in enumerate(mats):
            a, b = rings[j], rings[j + 1]
            for i in range(n):
                s, pl = set(), set()
                for k, r in ((0, j), (2, j + 1)):
                    if r not in rows and r not in lit: s.add(k)
                    elif r not in lit: pl.add(k)
                for k, c in ((3, i), (1, i + 1)):
                    if c in lit_ribs: pass
                    elif c not in ribs: s.add(k)
                    else: pl.add(k)
                self.face([a[i], a[i+1], b[i+1], b[i]], m, s, pl)
    def wall(self, o, i, mat, inner, rim, lit=(1, 1, 1, 1), creases=(), ridge=None):
        """Closed slab from outer and inner column grids. Columns on x=0 join the mirror instead of being capped."""
        n = len(o) - 1; cen = [all(abs(p[0]) < 1e-6 for p in c) for c in (o[0], o[-1])]
        for a in range(n):
            e = (a not in creases if a else cen[0] and ridge is None, a + 1 not in creases if a + 1 < n else cen[1] and ridge is None, 0, 0)
            l = (0 if a else (ridge if cen[0] else lit[0]), 0 if a + 1 < n else (ridge if cen[1] else lit[1]), lit[2], lit[3])
            self.grid([o[a], o[a+1]], mat, True, True, e, lit=l)
        self.grid(i, inner, True, True, (1, 1, 0, 0), lit=(0, 0, 0, 0))
        for k, c in ((0, cen[0]), (-1, cen[1])):
            if not c: self.grid([o[k], i[k]], rim, True, True, lit=(lit[k], 0, 0, 0))
        for k, l in ((0, lit[2]), (-1, lit[3])): self.grid([[c[k] for c in o], [c[k] for c in i]], rim, True, True, lit=(l, 0, 0, 0))
    def loop(self, rings, mats, ribs=(), rows=(), lit=()):
        """Skin full closed rings (no mirror)."""
        n = len(rings[0])
        for j, m in enumerate(mats):
            a, b = rings[j], rings[j + 1]
            for i in range(n):
                s, pl = set(), set(); k = (i + 1) % n
                for e, r in ((0, j), (2, j + 1)):
                    if r in lit: continue
                    (pl if r in rows else s).add(e)
                for e, c in ((3, i), (1, k)): (pl if c in ribs else s).add(e)
                self.face([a[i], a[k], b[k], b[i]], m, s, pl)
    def frame(self, cx, cz, w, h, iw, ih, c, y, depth, lean, mat, side, lit=True):
        """Rounded rectangular buckle frame facing the front; lean moves the top back per pixel of height."""
        def r(a, b, c, y): return [(cx + x, y + lean * -z, cz + z) for x, z in ((a-c,-b),(a,c-b),(a,b-c),(a-c,b),(c-a,b),(-a,b-c),(-a,c-b),(c-a,-b))]
        R = [r(w, h, c, y + depth), r(w, h, c, y + 7), r(w - 8, h - 8, c - 2, y), r(iw + 6, ih + 6, c * .55, y), r(iw, ih, c * .4, y + 8), r(iw, ih, c * .4, y + depth)]
        self.loop(R + [R[0]], [side, side, mat, side, side, side], ribs=range(8), rows=range(7))
    def pad(self, cx, cz, w, h, c, y, depth, lean, mat, side):
        def r(a, b, c, y): return [(cx + x, y + lean * -z, cz + z) for x, z in ((a-c,-b),(a,c-b),(a,b-c),(a-c,b),(c-a,b),(-a,b-c),(-a,c-b),(c-a,-b))]
        R = [r(w, h, c, y + depth), r(w, h, c, y + 7), r(w - 8, h - 8, c - 2, y)]
        self.loop(R, [side, side], ribs=range(8), rows=range(3)); self.face(R[2], mat, (), range(8)); self.face(R[0][::-1], side, (), range(8))
    def done(self, edge=None, width=2.2, dull=(), swap=None):
        """Close, orient, cut lit edge bevels in material `edge` and link the object."""
        bm, S = self.bm, self.S
        bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
        if bm.calc_volume(signed=True) < 0: bmesh.ops.reverse_faces(bm, faces=bm.faces)
        w = bm.edges.layers.float.new('bevel_weight_edge'); dull = {self.slots.index(d) for d in dull if d in self.slots}
        for f in bm.faces: f.smooth = True
        for e in bm.edges:
            k = frozenset(e.verts)
            if k in self.hard or e.calc_face_angle(0) > 1.05:
                e.smooth = False
                if edge and k in self.edge and e.calc_face_angle(0) > .06 and any(f.material_index not in dull for f in e.link_faces): e[w] = 1
        print('BASE', self.name, 'verts', len(bm.verts), 'open', sum(not e.is_manifold for e in bm.edges))
        me = bpy.data.meshes.new(self.name); bm.to_mesh(me); bm.free()
        ob = bpy.data.objects.new(self.name, me); bpy.context.scene.collection.objects.link(ob)
        for m in self.slots: me.materials.append(S.mats[m])
        if edge:
            if edge not in self.slots: me.materials.append(S.mats[edge]); self.slots.append(edge)
            bv = ob.modifiers.new('Cut edges', 'BEVEL'); bv.limit_method = 'WEIGHT'; bv.width = width * S.U; bv.segments = 1
            bv.material = self.slots.index(edge); bv.mark_sharp = True; bv.use_clamp_overlap = True; bv.offset_type = 'OFFSET'
            bpy.context.view_layer.objects.active = ob; ob.select_set(True); bpy.ops.object.modifier_apply(modifier=bv.name)
        b = bmesh.new(); b.from_mesh(ob.data)
        bmesh.ops.dissolve_degenerate(b, edges=b.edges, dist=S.U * .05)
        sharp = {f: all(not e.smooth for e in f.edges) for f in b.faces}
        for f, s in sharp.items():
            if s: f.smooth = False
        b.to_mesh(ob.data); b.free(); planar(ob); S.obs.append(ob); return ob

def curve(*k):
    """Piecewise Catmull-Rom value(z) through (z, value) pairs."""
    def f(z):
        if z <= k[0][0]: return k[0][1]
        if z >= k[-1][0]: return k[-1][1]
        i = next(i for i in range(len(k) - 1) if k[i+1][0] >= z); (z1, b), (z2, c) = k[i], k[i+1]
        m = lambda j: (k[min(j+1, len(k)-1)][1] - k[max(j-1, 0)][1]) / (k[min(j+1, len(k)-1)][0] - k[max(j-1, 0)][0])
        h = z2 - z1; t = (z - z1) / h
        return (2*t**3-3*t*t+1)*b + (t**3-2*t*t+t)*h*m(i) + (3*t*t-2*t**3)*c + (t**3-t*t)*h*m(i+1)
    return f

def strap(S, name, z, h, path, mat, edge, t=8):
    """Leather band along a half path, last point on the rear centre line; ends sink into the plate."""
    p = S.part(name); o, i = [], []
    for k, (x, y) in enumerate(path):
        a, b = path[max(k-1, 0)], path[min(k+1, len(path)-1)]; dx, dy = b[0]-a[0], b[1]-a[1]
        if x == 0: dx, dy = -1, 0
        n = math.hypot(dx, dy); nx, ny = dy/n, -dx/n
        o.append([(x, y, z-h/2), (x, y, z+h/2)]); i.append([(x - nx*t, y - ny*t, z-h/2+1), (x - nx*t, y - ny*t, z+h/2-1)])
    p.wall(o, i, mat, mat, mat); p.done(edge, 2.4)

def buckle(S, name, cx, y, z, w, h, mat, edge, bar=8, d=13, pin=True):
    """Rear-facing buckle frame with a prong; y is the leather's outer face, half sizes w and h."""
    p = S.part(name, mirror=False)
    def r(a, b, c, y): return [(cx+x, y, z+q) for x, q in ((a-c,-b),(a,c-b),(a,b-c),(a-c,b),(c-a,b),(-a,b-c),(-a,c-b),(c-a,-b))]
    R = [r(w, h, 11, y-2), r(w, h, 11, y+d*.6), r(w-3, h-3, 9, y+d), r(w-bar, h-bar, 5, y+d), r(w-bar, h-bar, 5, y-2)]
    p.loop(R + [R[0]], [mat]*5, ribs=range(8), rows=range(6)); p.done(edge, 1.6)
    if pin:
        q = S.part(name + ' prong', mirror=False); x0, x1 = cx-w-3, cx+w*.28
        A = [(x0, y+d+1), (x0, y+d+5), (x1-4, y+d+4), (x1, y+d*.5), (x1-7, y+1)]
        f, b = [(x, yy, z-4) for x, yy in A], [(x, yy, z+4) for x, yy in A]
        q.face(f, mat); q.face(b[::-1], mat)
        for k in range(5): m = (k+1) % 5; q.face([f[k], b[k], b[m], f[m]], mat)
        q.done()

def lugs(S, name, z, prof, x, mat, edge, t=11):
    """Pair of metal strap lugs: side profile (y, dz) extruded inward from half width x."""
    p = S.part(name); a = [(x, y, z+q) for y, q in prof]; b = [(x-t, y, z+q) for y, q in prof]; n = len(prof)
    p.face(a, mat); p.face(b[::-1], mat)
    for k in range(n): m = (k+1) % n; p.face([a[k], b[k], b[m], a[m]], mat)
    p.done(edge, 2.2)

def studs(S, name, x0, x1, y, z, r, mat, edge):
    """Octagonal side studs, axis along X, domed end."""
    p = S.part(name); o = lambda x, q: [(x, y + q*math.cos(k*math.pi/4 + math.pi/8), z + q*math.sin(k*math.pi/4 + math.pi/8)) for k in range(8)]
    R = [o(x0, r), o(x1-7, r), o(x1, r*.62)]; p.loop(R, [mat]*2, ribs=range(8), rows=(0,), lit=(1,))
    p.face(R[0][::-1], mat, (), range(8)); p.face(R[-1], mat, (), range(8)); p.done(edge, 2)
