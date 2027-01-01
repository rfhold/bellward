"""Shared builders for things that stand in the world. Metres, Z up, front toward -Y."""
import bpy, bmesh, math, pathlib, random, sys
from mathutils import Matrix, Quaternion, Vector
from mathutils.bvhtree import BVHTree

WORLD = pathlib.Path(__file__).resolve().parents[1]
UP = Vector((0, 0, 1))
rad = math.radians

# Buildings and what people made. Their boxes have worn edges, and every part its own tone. Rocks, plants, homes of animals,
# caves and the Cinder Waste keep their plain shapes.
MADE = ('fort', 'keep', 'watch', 'north', 'town', 'bell', 'ring', 'trap', 'sand', 'cove', 'still', 'haunted', 'sunk', 'ember', 'road')
MADE_TOO = ('tomb', 'caravan', 'hills-awning', 'hills-spit', 'hills-stakes', 'tundra-hut', 'tundra-sledge', 'tundra-rack', 'meadows-cart', 'meadows-fence',
            'meadows-rick', 'meadows-press', 'swamp-hut', 'swamp-weir', 'beach-wreck', 'beach-cask')
NATURE = ('cove-stack', 'haunted-hollow', 'road-ribs')
_file = next((pathlib.Path(b).parent.name for a, b in zip(sys.argv, sys.argv[1:]) if a in ('-P', '--python')), '')
WORN = _file not in NATURE and (_file in MADE_TOO or _file.partition('-')[0] in MADE)


def tone(m, k):
    """The material m, lighter or darker. Glowing, swaying and hollow parts keep their color."""
    if m.startswith(('glow', 'leaf', 'Rune')) or m in ('Depth', 'Gloom') or m.endswith('fresh'): return m
    base, _, old = m.partition('*')
    return f'{base}*{round(float(old or 1) * k / .04) * .04:.2f}'


def vec(*a): return Vector(a)


def ring(angle, r=1., z=0.): return Vector((math.cos(angle) * r, math.sin(angle) * r, z))


def linear(c): return tuple((v / 255 / 12.92 if v < 11 else ((v / 255 + .055) / 1.055) ** 2.4) for v in c) + (1,)


class Solid:
    """A closed solid: faces as (points, material name). Cutting needs a convex one."""
    def __init__(self, faces): self.faces = [([Vector(p) for p in P], m) for P, m in faces]

    @staticmethod
    def mesh(V, F, m=None):
        """Faces as index lists, or as (index list, material) when m is None."""
        return Solid([([V[i] for i in f], m) for f in F] if m else [([V[i] for i in f], k) for f, k in F])

    @staticmethod
    def box(size, m, at=(0, 0, 0)):
        """Bottom centre at `at`."""
        x, y, z = size[0] / 2, size[1] / 2, size[2]
        c = min(min(size) * .24, .05)
        if WORN and c > .011 and tone(m, 1) != m:
            rows = [[vec(a * (x - d), b * (y - d), h) + Vector(at) for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1))] for h, d in ((0, 0), (z - c, 0), (z, c))]
            return Solid.loft(rows, lambda i, k: tone(m, 1.2) if i else m, m, tone(m, 1.06))
        return Solid.cube(size, m, at)

    @staticmethod
    def cube(size, m, at=(0, 0, 0)):
        """A box with sharp edges."""
        x, y, z = size[0] / 2, size[1] / 2, size[2]
        V = [vec(a * x, b * y, c * z) + Vector(at) for c in (0, 1) for b in (-1, 1) for a in (-1, 1)]
        return Solid.mesh(V, [(0, 2, 3, 1), (4, 5, 7, 6), (0, 1, 5, 4), (2, 6, 7, 3), (0, 4, 6, 2), (1, 3, 7, 5)], m)

    @staticmethod
    def loft(rings, m, cap0=None, cap1=None):
        """Rings of equal count; a ring of one point is a tip. m: name, or f(row, side)."""
        name = m if callable(m) else lambda i, k: m
        F, n = [], max(map(len, rings))
        for i, (a, b) in enumerate(zip(rings, rings[1:])):
            for k in range(n):
                j = (k + 1) % n
                F.append(([a[0], b[j], b[k]] if len(a) == 1 else [a[k], a[j], b[0]] if len(b) == 1 else [a[k], a[j], b[j], b[k]], name(i, k)))
        if len(rings[0]) > 1: F.append((rings[0][::-1], cap0 or name(0, 0)))
        if len(rings[-1]) > 1: F.append((rings[-1][:], cap1 or cap0 or name(len(rings) - 2, 0)))
        return Solid(F)

    def points(self): return [p for P, _ in self.faces for p in P]

    def copy(self): return Solid(self.faces)

    def turned(self, m):
        """Apply a matrix or quaternion."""
        m = m.to_matrix().to_4x4() if isinstance(m, Quaternion) else m.to_4x4()
        return Solid([([m @ p for p in P], k) for P, k in self.faces])

    def moved(self, *d): return self.turned(Matrix.Translation(Vector(d if len(d) == 3 else d[0])))

    def painted(self, f): return Solid([(P, f(P, m)) for P, m in self.faces])

    def reach(self, n): return max(p.dot(n) for p in self.points())

    def clip(self, n, d, m):
        """Keep n.p <= d; the cut gets material m. None when nothing is left."""
        n = Vector(n); k = n.length; n = n / k; d = d / k; eps = 1e-6
        if self.reach(n) <= d + eps: return self
        out, seam = [], []
        for P, mat in self.faces:
            Q = []
            for a, b in zip(P, P[1:] + P[:1]):
                s, t = a.dot(n) - d, b.dot(n) - d
                if s <= eps: Q.append(a)
                if abs(s) <= eps: seam.append(a)
                elif s * t < 0 and abs(t) > eps:
                    c = a.lerp(b, s / (s - t)); Q.append(c); seam.append(c)
            if len(Q) > 2: out.append((Q, mat))
        flat = []
        for p in seam:
            if all((p - q).length > 1e-5 for q in flat): flat.append(p)
        if not out or len(flat) < 3: return self if out else None
        mid = sum(flat, Vector()) / len(flat); u = n.orthogonal().normalized(); v = n.cross(u)
        flat.sort(key=lambda p: math.atan2((p - mid).dot(v), (p - mid).dot(u)))
        return Solid(out + [(flat, m)])

    def score(self, n, d, above):
        """Divide the faces at a plane without cutting. `above` renames the upper side."""
        n = Vector(n).normalized(); out = []
        for P, m in self.faces:
            S = [p.dot(n) - d for p in P]
            if max(S) <= 1e-5: out.append((P, m)); continue
            if min(S) >= -1e-5: out.append((P, above(m))); continue
            lo, hi = [], []
            for i, a in enumerate(P):
                b, s, t = P[(i + 1) % len(P)], S[i], S[(i + 1) % len(P)]
                if s <= 0: lo.append(a)
                if s >= 0: hi.append(a)
                if s * t < 0: c = a.lerp(b, s / (s - t)); lo.append(c); hi.append(c)
            out += [(Q, k) for Q, k in ((lo, m), (hi, above(m))) if len(Q) > 2]
        return Solid(out)

    def bmesh(self, weld=.006):
        """Welded mesh and its material names. Short edges collapse, as far as the solid stays sound."""
        for w in (weld, weld / 2, weld / 5, weld / 20, 1e-5):
            bm, names = self.welded(w); t = BVHTree.FromBMesh(bm); fs = bm.faces; fs.ensure_lookup_table()
            if all(e.is_manifold for e in bm.edges) and all(f.calc_area() > 1e-8 for f in fs) and not any(i < j and not set(fs[i].verts) & set(fs[j].verts) for i, j in t.overlap(t)): return bm, names
            bm.free()
        P = self.points(); mid = sum(P, Vector()) / len(P); size = [max(p[i] for p in P) - min(p[i] for p in P) for i in range(3)]
        raise SystemExit(f'Error: unsound solid of {self.faces[0][1]} at {tuple(round(v, 2) for v in mid)}, size {tuple(round(v, 2) for v in size)}, {len(self.faces)} faces')

    def welded(self, weld):
        V, F, names = [], [], []
        def at(p):
            for i, q in enumerate(V):
                if (p - q).length < weld: return i
            V.append(p); return len(V) - 1
        for P, m in self.faces:
            f = [at(p) for p in P]; f = [i for k, i in enumerate(f) if i != f[k - 1]]
            if len(set(f)) > 2: F.append((f, m)); names += [m] * (m not in names)
        same = [frozenset(f) for f, _ in F]   # a sliver that collapsed leaves two equal faces
        F = [f for f, k in zip(F, same) if same.count(k) == 1]
        bm = bmesh.new(); vs = [bm.verts.new(p) for p in V]
        for f, m in F: bm.faces.new([vs[i] for i in f]).material_index = names.index(m)
        for v in vs:
            if not v.link_faces: bm.verts.remove(v)
        bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
        if bm.calc_volume(signed=True) < 0: bmesh.ops.reverse_faces(bm, faces=bm.faces)
        bmesh.ops.triangulate(bm, faces=bm.faces, quad_method='SHORT_EDGE', ngon_method='BEAUTY')
        return bm, names


def hand(s):
    """Each part has its own tone, and what lies at the ground is darker."""
    P = s.points(); mid = sum(P, Vector()) / len(P)
    k = .93 + .14 * (math.sin(mid.x * 12.9 + mid.y * 78.2 + mid.z * 37.7) * 43758.5 % 1)
    return Solid([(P, tone(m, k * (.86 if max(p.z for p in P) < .34 else 1))) for P, m in s.faces])


class Thing:
    """One GLB. `colors` maps material names to sRGB 0..255."""
    def __init__(self, name, colors):
        bpy.ops.wm.read_factory_settings(use_empty=True)
        self.name, self.colors, self.mats, self.count = name, colors, {}, {}
        self.top = self.empty(name)

    def empty(self, name, at=(0, 0, 0)):
        o = bpy.data.objects.new(name, None); o.empty_display_size = .1; o.location = at
        bpy.context.scene.collection.objects.link(o)
        if name != self.name: o.parent = self.top
        return o

    def mat(self, n):
        if n not in self.mats:
            base, _, k = n.partition('*')
            m = self.mats[n] = bpy.data.materials.new(n); m.use_nodes = True
            b = m.node_tree.nodes['Principled BSDF'].inputs
            b['Base Color'].default_value = m.diffuse_color = linear([min(c * float(k or 1), 254) for c in self.colors[base]])
            b['Roughness'].default_value = .9; b['Metallic'].default_value = 0; b['Specular IOR Level'].default_value = .2
        return self.mats[n]

    def add(self, node, solids, weld=.006):
        """Solids that touch go to separate nodes `node`, `node 2`, ... so each stays a clean mesh."""
        groups = []
        for s in map(hand, solids) if WORN else solids:
            bm, names = s.bmesh(weld); tree = BVHTree.FromBMesh(bm)
            for g in groups:
                if not any(tree.overlap(t) for t in g[1]): break
            else: g = ([], []); groups.append(g)
            g[0].append((bm, names)); g[1].append(tree)
        for i, (parts, _) in enumerate(groups):
            title = node if i == 0 else f'{node} {i + 1}'
            V, F, names = [], [], []
            for bm, ns in parts:
                bm.verts.index_update(); base = len(V); V += [v.co.copy() for v in bm.verts]
                names += [n for n in ns if n not in names]
                F += [([base + v.index for v in f.verts], names.index(ns[f.material_index])) for f in bm.faces]; bm.free()
            me = bpy.data.meshes.new(title); me.from_pydata(V, [], [f for f, _ in F])
            me.polygons.foreach_set('material_index', [k for _, k in F])
            for n in names: me.materials.append(self.mat(n))
            o = bpy.data.objects.new(title, me); bpy.context.scene.collection.objects.link(o); o.parent = self.top
            state = node.partition('/')[0]; self.count[state] = self.count.get(state, 0) + len(F)

    def save(self):
        out = WORLD / self.name; bpy.context.preferences.filepaths.save_version = 0
        bpy.ops.wm.save_as_mainfile(filepath=str(out / f'{self.name}.blend'))
        bpy.ops.export_scene.gltf(filepath=str(out / f'{self.name}.glb'), export_format='GLB')
        print('BUILT', self.name, self.count)


def tube(path, radii, m, sides=6, turn=0., cap=None, ragged=None):
    """Bent limb through a list of points. Radius 0 at the end closes to a tip."""
    path = [Vector(p) for p in path]; rings = []; side = None
    for i, (p, r) in enumerate(zip(path, radii)):
        d = (path[min(i + 1, len(path) - 1)] - path[max(i - 1, 0)]).normalized()
        side = (side - d * side.dot(d)).normalized() if side else d.orthogonal().normalized()
        other = d.cross(side)
        if r <= 0: rings.append([p]); continue
        rings.append([p + (side * math.cos(a) + other * math.sin(a)) * r * (ragged(i, k) if ragged else 1) for k in range(sides) for a in [turn + k * math.tau / sides]])
    return Solid.loft(rings, m, cap)


def leaf(base, along, out, length, width, m, fold=.25, wide=.45, thick=.006, droop=0.):
    """Folded leaf, 8 triangles. `out` is the upper side."""
    base, along = Vector(base), Vector(along).normalized(); side = along.cross(Vector(out)).normalized(); up = side.cross(along)
    if not isinstance(m, (tuple, list)): m = (m, m)
    mid = base + along * length * wide - up * width * fold * .5
    l, r = (base + along * length * wide + side * width * s * .5 + up * width * fold * .5 for s in (-1, 1))
    tip = base + along * length - up * droop * length
    low = mid - up * thick
    F = []
    for a, b, k in ((base, r, 0), (r, tip, 0), (tip, l, 1), (l, base, 1)): F += [([a, b, mid], m[k]), ([b, a, low], m[k])]
    return Solid(F)


def blade(base, along, out, length, width, m, wide=.4, fold=.3):
    """Smallest folded leaf: 4 triangles. `out` is the upper side."""
    base, along = Vector(base), Vector(along).normalized(); side = along.cross(Vector(out)).normalized(); up = side.cross(along)
    l, r = (base + along * length * wide + side * width * s * .5 + up * width * fold for s in (-1, 1)); tip = base + along * length
    return Solid([([base, r, l], m), ([l, r, tip], m), ([base, l, tip], m), ([base, tip, r], m)])


def lump(rnd, size, cuts=14, m='rock', worn=(.86, 1.02)):
    """Uneven rounded body with broad facets, middle at the origin."""
    a, b, c = (v / 2 for v in size); s = Solid.cube((a * 2.1, b * 2.1, c * 2.1), m, (0, 0, -c * 1.05))
    for i in range(cuts):
        h = 1 - 2 * (i + .5) / cuts; t = i * 2.39996 + rnd.uniform(-.4, .4); q = math.sqrt(1 - h * h)
        s = s.clip(vec(math.cos(t) * q / a, math.sin(t) * q / b, h / c), rnd.uniform(*worn), m)
    return s


def shade(rnd, names, bias=.5):
    """Painter: planes facing up get the light shade, those facing down the dark one. names = (dark, mid, light)."""
    def f(P, m):
        if m != 'rock': return m
        n = Vector()
        for a, b in zip(P, P[1:] + P[:1]): n += a.cross(b)
        z = n.normalized().z * bias + rnd.uniform(-.32, .32)
        return names[0] if z < -.12 else names[2] if z > .3 else names[1]
    return f


def beam(a, b, wide, high, m, up=UP, cut=.18, rnd=None, end=None, sag=0.):
    """Squared timber with worn edges from a to b. `up` is the direction of `high`."""
    a, b, up = Vector(a), Vector(b), Vector(up); d = (b - a).normalized(); x = d.cross(up).normalized(); y = x.cross(d)
    c = min(wide, high) * cut; w, h = wide / 2, high / 2; j = (lambda: rnd.uniform(-.09, .09)) if rnd else lambda: 0
    P = [(-w + c, -h), (w - c, -h), (w, -h + c), (w, h - c), (w - c, h), (-w + c, h), (-w, h - c), (-w, -h + c)]
    rows = [(a, 1), (a.lerp(b, .5) - y * sag, 1), (b, 1)] if rnd else [(a, 1), (b, 1)]
    name = m
    if WORN and tone(m, 1) != m: name = lambda i, k: tone(m, (.8, .88, 1., 1.2, 1.08, 1.2, .96, .88)[k])   # Worn edges catch the light.
    return Solid.loft([[p + x * u * (1 + k) + y * v * (1 + q) for u, v in P] for p, _ in rows for k, q in [(j(), j())]], name, end or (m if name is not m else None))
