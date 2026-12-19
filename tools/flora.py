"""Rebuild the valley plants: blender -b --factory-startup -P tools/flora.py"""

import math
from pathlib import Path
from random import Random

import bpy
from mathutils import Vector


if not bpy.app.background:
    raise RuntimeError("Run this exporter with --background --factory-startup")

OUT = Path(__file__).resolve().parents[1] / "assets" / "flora"
OUT.mkdir(exist_ok=True, parents=True)
Z = Vector((0, 0, 1))
TAU = math.tau
rng = Random()
vary = rng.uniform


def ray(a):
    return Vector((math.cos(a), math.sin(a), 0))


def palette(name, colors):
    materials = []
    for i, hex_color in enumerate(colors.split()):
        def linear(v):
            return v / 12.92 if v <= .04045 else ((v + .055) / 1.055) ** 2.4

        rgb = [linear(c / 255) for c in bytes.fromhex(hex_color)]
        mat = bpy.data.materials.new(f"{name} {i}")
        if not mat.node_tree:
            mat.use_nodes = True
        shader = next(n for n in mat.node_tree.nodes if n.type == 'BSDF_PRINCIPLED')
        shader.inputs['Base Color'].default_value = (*rgb, 1)
        shader.inputs['Roughness'].default_value = .88
        materials.append(mat)
    return materials


wood = palette("Heartwood", "553030 694032 794d37 89583b 9d6b48 bc8550")
ash = palette("Ash", "312834 403138 503b3d 624740 795340 9b6444")
pine = palette("Fir", "153e37 1a503f 216348 30794c 428b53 5c9c56 85ae58")
spruce = palette("Silver", "123339 194747 235954 316f60 448569 5b986f 84b585")
oak = palette("Honey", "36592b 507531 6b9032 87a532 9eb840 b9ca49 d3d963")
pear = palette("Orchard", "285836 427735 5f9239 77ab43 94bb50 afcd61 cddd77")
sage = palette("Wild", "1e493b 326343 468249 649c47 89b847 b6cf54")
fruit = palette("Gold", "e29a30 f4bd38 ffdb56")
flowers = palette("Hyacinth", "483983 6344ac 8760d6 ad85eb dbbeff")
berry = palette("Bramble", "bd3945 ef5444 ff9068")


class Part:
    def __init__(self):
        self.vertices = []
        self.faces = []
        self.colors = []

    def ring(self, points):
        first = len(self.vertices)
        self.vertices.extend(p.copy() for p in points)
        return list(range(first, len(self.vertices)))

    def bridge(self, a, b, mat, stripes=None):
        for i in range(max(len(a), len(b))):
            face = (a if len(a) == 1 else [a[i-1], a[i]]) + (
                b if len(b) == 1 else [b[i], b[i-1]])
            self.faces.append(face)
            self.colors.append(stripes[i] if stripes else mat)

    def finish(self, name):
        mesh = bpy.data.meshes.new(name)
        mesh.from_pydata(self.vertices, [], self.faces)
        slots = list(dict.fromkeys(self.colors))
        for mat in slots:
            mesh.materials.append(mat)
        for poly, mat in zip(mesh.polygons, self.colors):
            poly.material_index = slots.index(mat)
            poly.use_smooth = True
        assert not mesh.validate()
        obj = bpy.data.objects.new(name, mesh)
        bpy.context.collection.objects.link(obj)
        return obj

    def stem(self, points, radii, mat, sides=6, bark=None, smooth=False):
        if smooth:
            path = [(points[0], radii[0])]
            for i in range(1, len(points)-1):
                for u, v in [(.34, 0), (.085, .085), (0, .34)]:
                    w = 1 - u - v
                    path.append((points[i-1]*u + points[i]*w + points[i+1]*v,
                                 radii[i-1]*u + radii[i]*w + radii[i+1]*v))
            path.append((points[-1], radii[-1]))
            points, radii = zip(*path)
        axis = ray(0) if abs((points[1]-points[0]).normalized().x) < .9 else ray(1.57)
        profile = [vary(.89, 1.11) if bark else 1 for _ in range(sides)]
        stripes = [bark[rng.choice((1, 2, 2, 3, 3, 4))] for _ in profile] if bark else None
        prev = self.ring([points[0]])
        for i, (p, r) in enumerate(zip(points, radii)):
            normal = (points[min(i+1, len(points)-1)] - points[max(0, i-1)]).normalized()
            side = normal.cross(axis).normalized()
            axis = side.cross(normal)
            ring = self.ring(p + r * profile[j] * (
                axis * math.cos(TAU*j/sides) + side * math.sin(TAU*j/sides))
                for j in range(sides))
            self.bridge(prev, ring, mat, stripes)
            prev = ring
        self.bridge(prev, self.ring([points[-1]]), mat)

    def bud(self, p, radius, height, mat, n=7, rows=4, rough=0):
        prev = self.ring([p - Z * height])
        for k in range(1, rows):
            t = math.pi * k / rows
            ring = self.ring(p - Z * height * math.cos(t)
                             + ray(TAU*j/n + .23*k) * radius * math.sin(t)
                             * vary(1-rough, 1+rough) for j in range(n))
            self.bridge(prev, ring, mat)
            prev = ring
        self.bridge(prev, self.ring([p + Z * height]), mat)

    def blade(self, base, delta, width, curl, mat, rows=2):
        side = Z.cross(delta).normalized()
        up = delta.normalized().cross(side)
        prev = self.ring([base])
        for i in range(1, rows+1):
            t = i / (rows+1)
            m = base + delta*t + up*(curl*4*t*(1-t))
            r = width * (1 if i == 1 else .81)
            ring = self.ring([m + side*r, m + up*r*.41, m - side*r, m - up*r*.23])
            self.bridge(prev, ring, mat)
            prev = ring
        self.bridge(prev, self.ring([base + delta]), mat)


def bole(part, colors, lean):
    part.stem([Z*z + lean*x for z, x in
               [(-.45, 0), (0, 0), (.26, 0), (.64, .18), (1, .8), (1.4, 1), (1.9, .6)]],
              [.29, .268, .24, .207, .194, .18, .14], colors[2], 17, colors)
    for i in range(8):
        d = ray(i*TAU/8 + vary(-.25, .25))
        extent = vary(.54, .91)
        part.stem([d*.135 + Z*vary(.51, .99), d*.202 + Z*.33, d*.32 + Z*.14,
                   d*extent*.76 + Z*.045, d*extent - Z*.11, d*extent - Z*.35],
                  [.053, .102, .135, .084, .061, .017], colors[2], 7, colors)


def snag(part):
    lean = ray(.4)*.19
    bole(part, ash, lean)
    part.stem([lean + Z*1.36, lean*.6 + Z*1.9, Z*2.25 - lean*.5, Z*2.72 + lean,
               Z*2.95 + lean*.76, Z*3.2 + lean*1.35],
              [.175, .16, .13, .104, .064, .041], ash[4], 15, ash, True)
    for i in range(9):
        a = i*2.4
        d, s = ray(a), ray(a + math.pi/2)
        p = Z*(1.04 + i*.175) + lean*(.87 if i < 5 else -.28)
        reach = vary(.8, 1.45) * (1 - i*.052)
        elbow = p + d*reach*.59 + Z*.33 + s*vary(-.19, .19)
        wrist = p + d*reach*.76 + Z*vary(.54, .69)
        tip = wrist + d*reach*.26 + Z*vary(.03, .24)
        part.stem([p, p + d*.28 + Z*.25, elbow, wrist, tip],
                  [.125, .107, .082, .061, .032], ash[4], 14, ash, True)
        for sign, q in [(-1, elbow), (1, wrist)]:
            end = q + s*sign*.25 + d*.13 + Z*vary(.16, .36)
            part.stem([q, q.lerp(end, .45) + Z*.1, end, end - d*.075 + Z*.11],
                      [.057, .045, .029, .009], ash[3], 10, smooth=True)
            fork = end + s*sign*.115 + Z*.096
            part.stem([end, end.lerp(fork, .6) - Z*.03, fork],
                      [.021, .014, .006], ash[2], 6, smooth=True)


def evergreen(part, leaves, silver):
    pal = spruce if silver else pine
    lean = ray(2)*.075
    bole(part, wood, lean)
    part.stem([lean + Z*1.37, lean*.6 + Z*1.9, Z*3, Z*4.1, Z*4.92],
              [.169, .151, .104, .055, .011], wood[2], 9, wood)
    for i, count in enumerate([9, 9, 8, 8, 7, 6, 5, 4]):
        for j in range(count):
            a = TAU*j/count + i*1.48 + vary(-.15, .15)
            d, side = ray(a), ray(a + math.pi/2)
            length = (1.55 - .164*i)*vary(.86, 1.12)
            z = 1.31 + .445*i + vary(-.12, .12)
            start = Z*z + lean*max(0, 2.4-z)
            slope = (-.28 if silver else -.15) + i*.055
            mid = start + d*length*.57 + Z*length*slope
            end = start + d*length + Z*(slope*length + .18)
            part.stem([start, mid, end], [.064*length, .041*length, .012], wood[2], 5)
            tone = 1 + i//3 + rng.choice([0, 0, 1])
            leaves.blade(start, end-start + d*.19, length*.205, -.095, pal[tone], 3)
            for k in range(4):
                t = .16 + k*.205
                q = start.lerp(mid, t/.57) if t < .57 else mid.lerp(end, (t-.57)/.43)
                for sign in [-1, 1]:
                    span = (.22 + .34*length)*(1 - k*.115)
                    m = q + Z*.05
                    v = (d*.73 + side*sign*vary(.47, .83))*span
                    v.z = vary(-.32, .05) if silver else vary(-.17, .11)
                    v.z += i*.037
                    hue = tone + rng.choice([-1, 0, 0, 1])
                    leaves.blade(m, v, span*.31, .08, pal[hue])
                    leaves.blade(m + v*.25, v*.61 + Z*.17 - side*sign*.077,
                                 span*.18, .034, pal[hue+1], 1)
            leaves.blade(mid, end-mid + d*.17 + Z*.19, .128, -.047, pal[tone+1])
    for k in range(15):
        d = ray(2.4*k)
        q = Z*(4.13 + .047*k)
        leaves.blade(q, d*(.35-.024*k) + Z*(.41+.013*k), .13-k*.006,
                     .046, pal[3+k//4], 3)


def tuft(leaves, p, size, pal, tone, orchard):
    leaves.bud(p, size*.83, size*.83, pal[tone], 9, 6, .17)
    for j in range(7):
        a = j*2.4
        d = ray(a)
        m = p + size*(d*(.68 if j < 5 else .35) + Z*vary(-.33, .24))
        if j >= 5:
            m += Z*size*.49
        r = size*vary(.43, .62)
        hue = tone + rng.choice([-1, 0, 0, 1]) + int(j >= 5)
        leaves.bud(m, r, r*.88, pal[hue], 7, 4, .17)
        for k in range(13):
            b = a + k*2.4
            direction = ray(b)
            h = vary(-.45, .92)
            q = m + (direction*math.sqrt(1-h*h) + Z*h)*r*.7
            v = r*(ray(b + vary(-1.27, 1.27))*.92 + Z*(.67*h - .52))
            rows = 1 + int(k%2 and (not orchard or k < 10))
            leaves.blade(q, v, r*.356, r*.24, pal[hue + int(h > .24)], rows)
        if orchard and j < 5 and rng.random() < .43:
            q = m + d*r*1.03 - Z*r*.62
            leaves.bud(q, .12, .122, fruit[rng.randrange(3)], 6, 4)
            leaves.bud(q + Z*.091, .079, .102, fruit[1], 5, 3)


def deciduous(part, leaves, orchard):
    pal = pear if orchard else oak
    lean = ray(.34)*.191
    bole(part, wood, lean)
    part.stem([lean + Z*1.37, lean*.6 + Z*1.9, Z*2.63 - lean, Z*3.27, Z*4.16 + lean],
              [.176, .16, .134, .092, .038], wood[2], 10, wood)
    for i in range(11):
        a = i*2.4
        d = ray(a)
        level = 0 if i < 5 else (1 if i < 9 else 2)
        reach = [1.13, 1.02, .43][level]*vary(.87, 1.08)
        size = vary(.67, .83)
        if orchard:
            reach *= .87
            size *= .86
        base = Z*(1.04 + .17*i) + lean*(1 if i < 4 else -.54)
        p = d*reach + Z*(2.72 + (.76 if orchard else .59)*level + vary(-.23, .23))
        mid = base.lerp(p, .53) + d*.24 + ray(a+1.57)*.19 - Z*.17
        part.stem([base, base.lerp(mid, .5) + Z*.16, mid, mid.lerp(p, .57) - d*.11, p],
                  [.148, .121, .093, .059, .023], wood[2], 8, wood)
        for sign in [-1, 1]:
            tip = p + ray(a + 1.57*sign)*size*.62
            part.stem([mid, mid.lerp(tip, .57) + d*.09, tip],
                      [.064, .042, .018], wood[3])
        tuft(leaves, p, size, pal, 1 + level, orchard)


def fern(part):
    for i in range(9):
        a = i*2.4
        d = ray(a)
        spread = vary(.28, .49)
        height = vary(.09, .38)
        def point(t):
            return d*t*spread + Z*(height*t + .143*4*t*(1-t))
        part.stem([point(k/5) for k in range(6)], [.009]*6, sage[3], 4)
        for j in range(7):
            p = point(.13 + j*.12)
            for sign in [-1, 1]:
                v = ray(a + sign*1.06)*(.125 - .012*j) + Z*(.052 - j*.015)
                part.blade(p, v, .037 - j*.0032, .019, sage[1 + j//2], 1)
        part.blade(point(.88), d*.089 - Z*.031, .021, .016, sage[4], 1)


def lupine(part):
    for i in range(3):
        direction = ray(2.4*i)
        tip = direction*.106 + Z*(.64 - i*.1)
        part.stem([Z*0, tip*.45 + direction*.026, tip], [.013, .01, .004], sage[2], 5)
        for j in range(18):
            d = ray(j*2.4)
            r = .034 - j*.0012
            p = tip*(.56 + .026*j) + d*r
            part.bud(p, r, r*1.26, flowers[j//4], 5, 3)
        for j in range(7):
            part.blade(Z*.028, ray(i*2.4 + .29*(j-3))*.174 + Z*vary(.035, .19),
                       .032, .039, sage[rng.randrange(2, 5)])


def bush(part):
    for i in range(8):
        d = ray(i*2.4)
        p = d*vary(.22, .395) + Z*vary(.31, .58) if i else Z*.676
        part.stem([Z*0, p*.5 + d*.08, p], [.041, .03, .017], wood[2], 5)
        part.bud(p, .29, .27, sage[1 + i%3], 7, 4, .19)
        for j in range(15):
            v = ray(j*2.4) + Z*vary(-.64, 1.41)
            q = p + v.normalized()*.21
            part.blade(q, v*.22 - Z*.091, .094, .06, sage[rng.randrange(2, 6)], 1)
            if j == 4:
                part.bud(q + v*.069, .049, .055, berry[i%3], 5, 3)


def export(name, height, radius=None):
    for obj in list(bpy.data.objects):
        bpy.data.objects.remove(obj, do_unlink=True)
    for mesh in list(bpy.data.meshes):
        if not mesh.users:
            bpy.data.meshes.remove(mesh)
    rng.seed(name)
    part = Part()
    leaves = Part()
    if name in ("pine", "spruce"):
        evergreen(part, leaves, name == "spruce")
    elif name in ("oak", "pear"):
        deciduous(part, leaves, name == "pear")
    else:
        {"char": snag, "bush": bush, "fern": fern, "lupine": lupine}[name](part)
    points = part.vertices + leaves.vertices
    bottom = min(p.z for p in points) if height < 1 else 0
    scale = height / (max(p.z for p in points) - bottom)
    width = radius / max(p.xy.length for p in points) if radius else 1
    for p in points:
        p.z -= bottom
        if p.z > 0:
            p.z *= scale
        if p.z > .34:
            p.xy *= 1 + (width-1)*min(1, (p.z-.34)/.43)
    part.finish("trunk" if height > 1 else "body")
    if leaves.vertices:
        leaves.finish("crown")
    bpy.ops.export_scene.gltf(filepath=str(OUT / f"{name}.glb"), export_format='GLB',
                              export_texcoords=False, export_normals=True)


for species, h, r in [
    ("pine", 4.86, 1.85), ("spruce", 5.09, 1.62), ("oak", 4.72, 1.97),
    ("pear", 4.54, 1.69), ("char", 3.2, None), ("fern", .45, None),
    ("lupine", .68, None), ("bush", .98, None),
]:
    export(species, h, r)
