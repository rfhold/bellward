"""Shared builders for the magic group. Units are icon pixels: x right, z down, y back (front face at y=0)."""
import bpy, bmesh, math, pathlib, random, sys
from mathutils import Vector
from mathutils.geometry import convex_hull_2d, tessellate_polygon
HERE = pathlib.Path(__file__).resolve().parent; ROOT = HERE.parents[1]
sys.path.insert(0, str(HERE))
from shapes import NAMES, STONE, GLYPH, SIGIL
COL = {'Rune stone': (112,107,108), 'Rune stone edge': (121,115,116), 'Moss stone': (102,115,90), 'Moss stone edge': (120,125,104),
       'Tablet stone': (80,77,80), 'Tablet stone edge': (120,115,116), 'Tablet groove': (50,48,51), 'Glyph arcane': (212,155,226),
       'Glyph fire': (255,174,102), 'Glyph ice': (156,193,250), 'Glyph wind': (156,193,250), 'Glyph life': (190,229,146),
       'Soul stone': (70,76,108), 'Soul stone edge': (92,99,134), 'Glyph soul': (250,240,206)}
lin = lambda c: tuple((((v/255 + .055)/1.055)**2.4 if v > 10 else v/255/12.92) for v in c) + (1,)


def material(name, col=None):
    m = bpy.data.materials.get(name)
    if m: return m
    c = lin(col or COL[name]); m = bpy.data.materials.new(name); m.use_nodes = True; m.diffuse_color = c
    s = m.node_tree.nodes['Principled BSDF'].inputs
    s['Base Color'].default_value = c; s['Roughness'].default_value = .85; s['Metallic'].default_value = 0; s['Specular IOR Level'].default_value = .2
    return m


class Item:
    def __init__(self, tag, unit, origin):
        bpy.ops.wm.read_factory_settings(use_empty=True)
        self.tag, self.u, self.o, self.obs = tag, unit, origin, []

    def add(self, name, V, F, mats):
        """V in pixel space, F as (indices, material name)."""
        me = bpy.data.meshes.new(name); names = list(dict.fromkeys(m for _, m in F))
        bm = bmesh.new(); vs = [bm.verts.new(((x-self.o[0])*self.u, y*self.u, (self.o[1]-z)*self.u)) for x, y, z in V]
        for f, m in F:
            k = bm.faces.new([vs[i] for i in f]); k.material_index = names.index(m)
        bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
        if bm.calc_volume(signed=True) < 0: bmesh.ops.reverse_faces(bm, faces=bm.faces)
        bmesh.ops.triangulate(bm, faces=[f for f in bm.faces if len(f.verts) > 3])
        bm.to_mesh(me); bm.free()
        for m in names: me.materials.append(material(m, (mats or {}).get(m)))
        o = bpy.data.objects.new(f'{self.tag} {name}', me); bpy.context.scene.collection.objects.link(o); self.obs.append(o)
        return o

    def save(self):
        root = bpy.data.objects.new(f'{self.tag} {NAMES[self.tag]}', None); root.empty_display_size = .03
        bpy.context.scene.collection.objects.link(root)
        for o in self.obs: o.parent = root
        out = ROOT/self.tag; out.mkdir(exist_ok=True); bpy.context.preferences.filepaths.save_version = 0
        bpy.ops.wm.save_as_mainfile(filepath=str(out/f'{self.tag}.blend'))
        bpy.ops.export_scene.gltf(filepath=str(out/f'{self.tag}.glb'), export_apply=True, export_format='GLB')
        print('EXPORTED', self.tag)


area = lambda P: sum(P[i-1][0]*P[i][1] - P[i][0]*P[i-1][1] for i in range(len(P)))/2

def inset(P, d, limit=5):
    s = 1 if area(P) > 0 else -1; out = []
    for i, p in enumerate(P):
        def nrm(u, v):
            dx, dz = v[0]-u[0], v[1]-u[1]; l = math.hypot(dx, dz); return (-dz/l*s, dx/l*s)
        n, m = nrm(P[i-1], p), nrm(p, P[(i+1) % len(P)])
        k = d/max(1 + n[0]*m[0] + n[1]*m[1], 2/limit**2)
        out.append((p[0]+(n[0]+m[0])*k, p[1]+(n[1]+m[1])*k))
    return out

def smooth(P):
    """Split segments inside curves; corners sharper than 48 degrees and near-straight runs stay as traced."""
    n, T, out = len(P), [], []
    for i in range(n):
        a, b, c = P[i-1], P[i], P[(i+1) % n]
        t = math.atan2(c[1]-b[1], c[0]-b[0]) - math.atan2(b[1]-a[1], b[0]-a[0]); T.append(math.degrees((t+math.pi) % math.tau - math.pi))
    for i in range(n):
        j = (i+1) % n; a, b = P[i], P[j]; out.append(a)
        t, u = (0 if abs(x) > 48 else x for x in (T[i], T[j]))
        L = math.dist(a, b)
        if t*u > 0 and abs(t)+abs(u) > 34 and L > 1.5:
            h = L*math.tan(math.radians((t+u)/8))/2*1.0; nx, nz = (b[1]-a[1])/L, -(b[0]-a[0])/L
            out.append(((a[0]+b[0])/2+nx*h, (a[1]+b[1])/2+nz*h))
    return out

def zipper(A, B, pa, pb, m):
    """Triangles between two closed rings of different length."""
    n, k, i, j, F = len(A), len(B), 0, 0, []
    d = lambda a, b: math.dist(pa[a % n], pb[b % k])
    while i < n or j < k:
        if j >= k or (i < n and d(i+1, j) <= d(i, j+1)): F.append(((A[i % n], A[(i+1) % n], B[j % k]), m)); i += 1
        else: F.append(((A[i % n], B[(j+1) % k], B[j % k]), m)); j += 1
    return F


def relief(item, name, P, mat, h, b, sink=1.2):
    """Raised prism with a chamfered front, seated in the stone face."""
    V, F, s, P = [], [], [], smooth(P)
    for y, Q in ((sink, P), (-(h-b*.8), P), (-h, inset(P, b))):
        s.append(range(len(V), len(V)+len(P))); V += [(x, y, z) for x, z in Q]
    for a, c in zip(s, s[1:]): F += [((a[i-1], a[i], c[i], c[i-1]), mat) for i in range(len(P))]
    for l in (s[2], s[0]):
        F += [(tuple(l[i] for i in t), mat) for t in tessellate_polygon([[Vector((V[i][0], V[i][2], 0)) for i in l]])]
    item.add(name, V, F, None)


def seated(face, sigil, margin=5):
    """The outlines of a sigil as large as they fit into the face, and in the middle of where they fit."""
    face = [face[i] for i in convex_hull_2d(face)]  # chips in its rim do not count
    s = 1 if area(face) > 0 else -1; sides = []; x = (min(p[0] for p in face) + max(p[0] for p in face))/2
    for a, b in zip(face, face[1:] + face[:1]):
        l = math.dist(a, b); sides.append((a, (-(b[1]-a[1])/l*s, (b[0]-a[0])/l*s)))
    # Cut by hand. Points exactly in one line would also make triangles without area.
    off = lambda i: (.12*math.sin(i*1.7), .16*math.sin(i*2.4 + 1))
    put = lambda size, z: [[(x+(u-50)*size/100+off(i)[0], z+(v-50)*size/100+off(i)[1]) for i, (u, v) in enumerate(o)] for o in sigil]
    fits = lambda P: all((q[0]-a[0])*n[0] + (q[1]-a[1])*n[1] >= margin for o in P for q in o for a, n in sides)
    for size in range(80, 0, -1):
        found = [z/2 for z in range(200) if fits(put(size, z/2))]
        if found: return put(size*.98, sum(found)/len(found))


def stone(tag):
    outer, face = STONE[tag]; rune = tag[0] in 'RZ'; rnd = random.Random(tag)
    H = max(z for _, z in outer); W = max(x for x, _ in outer) + min(x for x, _ in outer)
    it = Item(tag, (.105 if rune else .2)/(H - min(z for _, z in outer)), (W/2, H))
    kind = 'Moss stone' if tag == 'R04' else 'Soul stone' if tag == 'Z50' else 'Rune stone' if rune else 'Tablet stone'; edge = kind + ' edge'
    D = 20 if rune else 22; n, V, F = len(outer), [], []
    def ring(P, ys):
        r = range(len(V), len(V)+len(P)); V.extend((x, y, z) for (x, z), y in zip(P, ys)); return r
    near = [min(math.dist(p, q) for q in face) for p in outer]
    j = 1.1 if rune else .35
    bevel = [min(7.5, 1.2 + .92*d) + rnd.uniform(-j, j) for d in near]
    a = ring(face, [0]*len(face)); b = ring(outer, bevel)
    c = ring(outer, [D - 3.2 + rnd.uniform(-j, j)*.8 for _ in outer]); e = ring([(q if rnd.random() < .5 else r) for q, r in zip(inset(outer, 2.6), inset(outer, 4.2 if rune else 3))], [D]*n)
    F += zipper(b, a, outer, face, edge)
    for p, q in ((b, c), (c, e)): F += [((p[i-1], p[i], q[i], q[i-1]), edge) for i in range(n)]
    front = [a]; color, sigil = SIGIL.get(tag, (None, ()))
    # A sigil is cut into the stone, a glyph stands on it.
    for o in seated(face, sigil) if sigil else ():
        rim, foot = ring(o, [0]*len(o)), ring(inset(o, .5), [1.7]*len(o)); front.append(rim)
        F += [((rim[i-1], rim[i], foot[i], foot[i-1]), 'Tablet groove') for i in range(len(o))]
        F += [(tuple(foot[i] for i in t), 'Rune sigil') for t in tessellate_polygon([[Vector((V[i][0], V[i][2], 0)) for i in foot]])]
    for ls, m in ((front, kind), ([e], kind)):
        flat = [i for l in ls for i in l]
        F += [(tuple(flat[i] for i in t), m) for t in tessellate_polygon([[Vector((V[i][0], V[i][2], 0)) for i in l] for l in ls])]
    it.add('Stone', V, F, {'Rune sigil': color})
    for name, g in GLYPH.get(tag, {}).items(): relief(it, name, *g)
    it.save()
