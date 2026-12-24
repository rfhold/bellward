"""Shared builder for staves, wands and tools.
Points are concept pixels: x right, y depth (front negative), z = image row (down)."""
import bpy, bmesh, math, pathlib, random, sys
from mathutils import Vector, Quaternion

MODELS = pathlib.Path(__file__).resolve().parents[2]
SHEET = .00215      # metres per pixel of 02.15.jpg, from staff/Keeper height in the fit crops
PALETTE = {
    'Wood': ((144, 94, 60), .8), 'Wood light': ((168, 114, 76), .8), 'Wood shade': ((118, 76, 50), .85),
    'Wood dark': ((92, 58, 41), .9),
    'Pale wood': ((172, 116, 78), .8), 'Pale wood shade': ((143, 92, 62), .85),
    'Leather': ((134, 65, 58), .85), 'Leather seam': ((88, 39, 36), .9), 'Leather edge': ((160, 84, 73), .8),
    'Brass': ((209, 153, 80), .6), 'Brass groove': ((138, 91, 42), .75), 'Brass light': ((228, 178, 106), .55),
    'Sun face': ((190, 134, 72), .65),
    'Pearl': ((186, 177, 194), .5), 'Pearl light': ((222, 216, 224), .45), 'Pearl shade': ((160, 150, 168), .55),
    'Jade': ((158, 170, 138), .5), 'Jade light': ((184, 194, 160), .45), 'Jade shade': ((136, 150, 118), .55),
    'Steel': ((166, 163, 166), .55), 'Steel light': ((204, 200, 203), .5), 'Steel dark': ((108, 106, 108), .65),
    'Steel deep': ((78, 75, 77), .7),
    'Rowan': ((152, 113, 86), .8), 'Rowan light': ((190, 150, 112), .75), 'Rowan pommel': ((150, 109, 80), .8),
    'Rowan wrap': ((112, 82, 72), .85), 'Rowan seam': ((72, 50, 43), .9),
    'Ivory': ((206, 185, 166), .6), 'Ivory shade': ((186, 163, 144), .65),
    'Amethyst': ((160, 118, 128), .55), 'Amethyst light': ((174, 132, 143), .5),
    'Amethyst wrap': ((122, 82, 86), .85), 'Amethyst seam': ((84, 54, 59), .9), 'Amethyst pommel': ((168, 124, 108), .7),
    'Wand brass': ((202, 160, 108), .65), 'Wand leather': ((128, 78, 70), .85), 'Wand leather seam': ((80, 44, 40), .9),
}

class Item:
    def __init__(self, tag, x0, grip, scale):
        self.tag, self.x0, self.grip, self.s = tag, x0, grip, scale
        bpy.ops.wm.read_factory_settings(use_empty=True)
        self.mats = {}

    def mat(self, n):
        if n not in self.mats:
            col, rough = PALETTE[n]
            m = bpy.data.materials.new(n); m.use_nodes = True
            c = tuple(((v / 255 + .055) / 1.055) ** 2.4 for v in col) + (1,)
            b = m.node_tree.nodes['Principled BSDF'].inputs
            b['Base Color'].default_value = m.diffuse_color = c
            b['Roughness'].default_value = rough; b['Metallic'].default_value = 0
            self.mats[n] = m
        return self.mats[n]

    def part(self, name, verts, faces):
        """faces = [(vertex indices, material name)]"""
        bm = bmesh.new()
        vs = [bm.verts.new(((x - self.x0) * self.s, y * self.s, (self.grip - z) * self.s)) for x, y, z in verts]
        names = list(dict.fromkeys(m for _, m in faces))
        for idx, m in faces:
            bm.faces.new([vs[i] for i in idx]).material_index = names.index(m)
        bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
        if bm.calc_volume(signed=True) < 0: bmesh.ops.reverse_faces(bm, faces=bm.faces)
        me = bpy.data.meshes.new(name); bm.to_mesh(me); bm.free()
        for m in names: me.materials.append(self.mat(m))
        ob = bpy.data.objects.new(f'{self.tag} {name}', me); bpy.context.scene.collection.objects.link(ob)
        return ob

    def loft(self, name, rings, mats, cap0, cap1=None):
        """rings of equal vertex count, a one-point ring closes to a tip.
        mats[i] is a name or per-side list for the strip after ring i."""
        V, F, at = [], [], []
        for r in rings: at.append(len(V)); V += r
        for i in range(len(rings) - 1):
            a, b, m = at[i], at[i + 1], mats[i]
            na, nb = len(rings[i]), len(rings[i + 1]); n = max(na, nb)
            for k in range(n):
                j = (k + 1) % n; mm = m if isinstance(m, str) else m[k % len(m)]
                if na == 1: F.append(((a, b + j, b + k), mm))
                elif nb == 1: F.append(((a + k, a + j, b), mm))
                else: F.append(((a + k, a + j, b + j, b + k), mm))
        if len(rings[0]) > 1: F.append((tuple(range(at[0] + len(rings[0]) - 1, at[0] - 1, -1)), cap0))
        if len(rings[-1]) > 1: F.append((tuple(range(at[-1], at[-1] + len(rings[-1]))), cap1 or cap0))
        return self.part(name, V, F)

    def lathe(self, name, rows, sides=8, flat=True, turn=0, cap='Wood dark', x=None):
        """rows = (z, half width, strip material[, half depth[, tilt or per-side z offsets]])"""
        x = self.x0 if x is None else x; rings = []
        for row in rows:
            z, rx = row[:2]; ry = row[3] if len(row) > 3 and row[3] else rx; t = row[4] if len(row) > 4 else 0
            if rx == 0: rings.append([(x, 0, z)]); continue
            k0 = 1 / math.cos(math.pi / sides) if flat else 1; ring = []
            for k in range(sides):
                a = turn + 2 * math.pi * (k + (.5 if flat else 0)) / sides
                sx, sy = math.sin(a) * k0, -math.cos(a) * k0
                dz = t[k % len(t)] if isinstance(t, (list, tuple)) else t * sx
                ring.append((x + rx * sx, ry * sy, z + dz))
            rings.append(ring)
        return self.loft(name, rings, [r[2] for r in rows], cap)

    def prism(self, name, x, rows, cut, mats, cap, cap1=None):
        """Chamfered rectangular block; rows = (z, half width, half depth)"""
        R = []
        for z, w, d in rows:
            c = cut
            R.append([(x + a, b, z) for a, b in ((-w + c, -d), (w - c, -d), (w, -d + c), (w, d - c), (w - c, d), (-w + c, d), (-w, d - c), (-w, -d + c))])
        return self.loft(name, R, mats, cap, cap1)

    def rivet(self, name, x, z, y, r, h, mats, sides=8):
        """Dome on a face whose outward direction is sign(y)."""
        s = 1 if y > 0 else -1; R = []
        for rr, yy in ((r, y - s * 1.5), (r, y + s * h * .45), (r * .6, y + s * h)):
            R.append([(x + rr * math.cos(2 * math.pi * k / sides), yy, z + rr * math.sin(2 * math.pi * k / sides)) for k in range(sides)])
        return self.loft(name, R, mats[:2], mats[1], mats[1])

    def save(self):
        out = MODELS / self.tag
        bpy.ops.wm.save_as_mainfile(filepath=str(out / f'{self.tag}.blend'))
        (out / f'{self.tag}.blend1').unlink(missing_ok=True)
        bpy.ops.object.select_all(action='SELECT')
        bpy.ops.export_scene.gltf(filepath=str(out / f'{self.tag}.glb'), use_selection=True, export_apply=True, export_format='GLB')
        print('EXPORTED', self.tag, sum(len(p.vertices) - 2 for o in bpy.data.objects for p in o.data.polygons))

def wrap(z0, z1, r, seams, mats=('Leather', 'Leather seam', 'Leather edge'), gap=4.2, cut=1.3, seed=1, depth=None, tilt=.035):
    """Bound leather: slightly uneven turns, each lapped edge cut as a real groove."""
    g = random.Random(seed); band, seam, lip = mats; d = depth or r
    rows = [(z0, r, band, d)]
    for z in seams:
        t, dr = g.uniform(-tilt, tilt) * r, g.uniform(-.25, .25)
        rows += [(z - gap / 2, r + dr, seam, d + dr, t), (z, r - cut, lip or seam, d - cut, t), (z + gap / 2, r + dr, band, d + dr, t)]
    rows.append((z1, r, band, d))
    return rows

def spline(P, step):
    """Catmull-Rom through P (any dimension), resampled to even arc length."""
    D = []
    for i in range(len(P) - 1):
        a, b, c, d = P[max(i - 1, 0)], P[i], P[i + 1], P[min(i + 2, len(P) - 1)]
        for k in range(24):
            u = k / 24
            D.append(tuple(.5 * (2*q + (s-p)*u + (2*p-5*q+4*s-w)*u*u + (3*q-p-3*s+w)*u**3) for p, q, s, w in zip(a, b, c, d)))
    D.append(tuple(P[-1]))
    L = [0]
    for a, b in zip(D, D[1:]): L.append(L[-1] + math.dist(a[:3], b[:3]))
    n = max(2, round(L[-1] / step)); out, j = [], 0
    for i in range(n + 1):
        t = L[-1] * i / n
        while j < len(L) - 2 and L[j + 1] < t: j += 1
        u = (t - L[j]) / max(L[j + 1] - L[j], 1e-9)
        out.append(tuple(p + (q - p) * u for p, q in zip(D[j], D[j + 1])))
    return out

def tube_rings(C, sides=6, twist=0, shape=None):
    """C = (x, y, z, r); minimal-rotation frame plus a slow grain twist."""
    P = [Vector(c[:3]) for c in C]; n = len(P); R = []
    T = [(P[min(i + 1, n - 1)] - P[max(i - 1, 0)]).normalized() for i in range(n)]
    N = Vector((0, -1, 0)); N = (N - T[0] * N.dot(T[0])).normalized()
    for i in range(n):
        if i: N = T[i - 1].rotation_difference(T[i]) @ N
        N = (N - T[i] * N.dot(T[i])).normalized(); B = T[i].cross(N)
        ring = []
        for k in range(sides):
            a = 2 * math.pi * (k + .5) / sides + twist * i / (n - 1)
            f = C[i][3] * (shape[k] if shape else 1)
            ring.append(tuple(P[i] + (N * math.cos(a) + B * math.sin(a)) * f))
        R.append(ring)
    return R

def fork_rows(pairs, x0, tip, lower, seat, tip_d=0):
    """Shaft rings (z, half width, half depth) then a seam ring that splits into mirrored prongs.
    pairs = (inner x, inner z, outer x, outer z, half depth, inner-mid x, inner-mid z) for the left prong."""
    V, F = [], []
    def add(p): V.append(p); return len(V) - 1
    k = .4142
    def ring(z, r, d, bow=0, lift=0):
        L = [(0, -d + bow), (-k * r, -d), (-r, -k * d), (-r, k * d), (-k * r, d), (0, d - bow), (k * r, d), (r, k * d), (r, -k * d), (k * r, -d)]
        return [add((x0 + a, b, z + (lift if i in (0, 5) else 0))) for i, (a, b) in enumerate(L)]
    rings = [ring(*l) for l in lower]
    F.append((tuple(rings[0]), 'end'))
    for a, b in zip(rings, rings[1:]):
        for i in range(10):
            j = (i + 1) % 10; F.append(((a[i], a[j], b[j], b[i]), ('side', i)))
    base = rings[-1]; mid = add((x0, 0, seat))
    for side in (1, -1):
        cur = [base[i] for i in ((0, 1, 2, 3, 4, 5) if side == 1 else (0, 9, 8, 7, 6, 5))] + [mid]
        for ix, iz, ox, oz, d, mx, mz in pairs:
            def at(t): return ix + (ox - ix) * t, iz + (oz - iz) * t
            spec = ((0, -.45), (.40, -1), (1, -.42), (1, .42), (.40, 1), (0, .45))
            nxt = []
            for t, y in spec:
                X, Z = at(t); nxt.append(add((x0 + side * (X - x0), y * d, Z)))
            nxt.append(add((x0 + side * (mx - x0), 0, mz)))
            for i in range(7):
                j = (i + 1) % 7; F.append(((cur[i], cur[j], nxt[j], nxt[i]), ('prong', i)))
            cur = nxt
        t = add((x0 + side * (tip[0] - x0), 0, tip[1]))
        for i in range(7): F.append(((cur[i], cur[(i + 1) % 7], t), ('prong', i)))
    return V, F
