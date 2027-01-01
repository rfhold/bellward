"""Tack of the mounts. blender -b -t 1 --factory-startup --python-exit-code 1 -P build.py [-- KIND ...]
Reads game/assets/animals/KIND.glb and lays cloth and leather on its coat, so build and copy the animal first. Writes KIND-tack.glb: the joints of the animal, no clips, and one mesh for each thing the game shows or hides."""
import json
import os
import pathlib
import struct
import sys
from math import cos, radians, sin
from types import SimpleNamespace

HERE = pathlib.Path(__file__).resolve().parent
sys.dont_write_bytecode = True; sys.path.insert(0, str(HERE.parent / '_kit'))
import numpy as np
from mathutils import Vector
from mathutils.bvhtree import BVHTree

import pack
from shape import Model, color, tube

LEATHER, OLD, STRAP, WOOD, PALE, BRASS, IRON = color(104, 66, 42), color(84, 55, 38), color(72, 48, 34), color(126, 97, 66), color(152, 122, 84), color(150, 118, 62), color(92, 88, 82)
UNDYED, MADDER, INDIGO, OCHRE, FELT, SACK, REED, ROPE = color(160, 146, 118), color(122, 58, 44), color(62, 74, 88), color(152, 112, 58), color(98, 88, 76), color(146, 128, 96), color(140, 110, 70), color(148, 128, 92)
flat = lambda *rgb: lambda c, n, i: (rgb[i % len(rgb)], 0)


class Coat:
    """The finished animal: its skeleton, and places on its surface with their weights."""
    def __init__(self, path, parts):
        raw = path.read_bytes(); n = struct.unpack('<I', raw[12:16])[0]; g = json.loads(raw[20:20 + n]); blob = raw[28 + n:]

        def read(i):
            a = g['accessors'][i]; v = g['bufferViews'][a['bufferView']]; w = {'SCALAR': 1, 'VEC3': 3, 'VEC4': 4}[a['type']]
            return np.frombuffer(blob, {5126: '<f4', 5123: '<u2', 5125: '<u4'}[a['componentType']], a['count'] * w, v['byteOffset']).reshape(-1, w)
        nodes, ids = g['nodes'], g['skins'][0]['joints']; up = {c: i for i, q in enumerate(nodes) for c in q.get('children', [])}; names = [nodes[i]['name'] for i in ids]; at, parent = {}, {}
        for i in ids:
            k = nodes[i]['name']; parent[k] = nodes[up[i]]['name'] if up[i] in ids else None; at[k] = np.array(nodes[i]['translation'], float) + (at[parent[k]] if parent[k] else 0)
        self.rig = SimpleNamespace(names=names, at=at, parent=parent); V, W = [], []
        for q in g['meshes']:
            if q['name'] not in parts: continue
            a = q['primitives'][0]['attributes']; J, X = read(a['JOINTS_0']), read(a['WEIGHTS_0']); V.append(read(a['POSITION']).astype(float)); w = np.zeros((len(J), len(names)))
            for i in range(4): np.add.at(w, (np.arange(len(J)), J[:, i]), X[:, i])
            W.append(w)
        self.v, self.w = np.concatenate(V), np.concatenate(W); self.tree = BVHTree.FromPolygons(self.v.tolist(), np.arange(len(self.v)).reshape(-1, 3).tolist())

    def hit(self, o, d, lift=0., far=1.5):
        """Outermost place in direction d seen from o, no more than far away, lifted along d."""
        o, d = np.array(o, float), np.array(d, float); d /= np.linalg.norm(d); p, _, f, _ = self.tree.ray_cast(Vector(o + d * far), Vector(-d), far + .05)
        assert p is not None, (o, d)
        p = np.array(p); a, b, c = self.v[3 * f:3 * f + 3]; m = np.linalg.lstsq(np.stack([a, b, c]).T, p, rcond=None)[0]; m = np.clip(m, 0, 1); m /= m.sum(); w = m @ self.w[3 * f:3 * f + 3]
        return p + d * lift, {k: float(x) for k, x in zip(self.rig.names, w) if x > 1e-4}

    def round(self, y, z, a, lift=0.):
        """Place on the trunk at angle a from the top, to the left."""
        return self.hit((0, y, z), (sin(radians(a)), cos(radians(a)), 0), lift)

    def flank(self, ys, zs):
        """How far out the coat reaches on the left within a window."""
        return max(self.hit((0, y, z), (1, 0, 0))[0][0] for y in ys for z in zs)


class Tack(Model):
    def __init__(self, coat, seed): super().__init__(seed); self.coat = coat

    def solid(self, part, v, faces, w, paint):
        """faces: (row, corners); quads keep their convex diagonal."""
        v = np.array(v); f, level = [], []
        for k, (i, q) in enumerate(faces):
            if len(q) == 3: f.append(q); level.append((i, k)); continue
            a, b, c, d = q; out = np.cross(v[c] - v[a], v[d] - v[b]); convex = ((v[a] + v[c]) - (v[b] + v[d])) @ out >= 0
            f += [(a, b, c), (a, c, d)] if convex else [(a, b, d), (b, c, d)]; level += [(i, k)] * 2
        self.add(part, v, f, w, level, paint)

    def sheet(self, part, top, low, paint):
        """Cloth or leather with a thickness. top, low: rows of (place, weights)."""
        n, k = len(top), len(top[0]); v = [p for rows in (top, low) for r in rows for p, _ in r]; w = [q for rows in (top, low) for r in rows for _, q in r]; at = lambda i, j, s=0: s * n * k + i * k + j; f = []
        for i in range(n - 1):
            for j in range(k - 1): f += [(i, (at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1))), (i, (at(i, j, 1), at(i, j + 1, 1), at(i + 1, j + 1, 1), at(i + 1, j, 1)))]
            for j, s in ((0, 1), (k - 1, 0)): a, b = (i, i + 1) if s else (i + 1, i); f.append((i, (at(a, j), at(a, j, 1), at(b, j, 1), at(b, j))))
        for j in range(k - 1):
            for i, s in ((0, 0), (n - 1, 1)): a, b = (j, j + 1) if s else (j + 1, j); f.append((min(i, n - 2), (at(i, a), at(i, a, 1), at(i, b, 1), at(i, b))))
        self.solid(part, v, f, w, paint)

    def drape(self, part, y, zs, angles, lift, paint, low=.002, base=None):
        """Sheet over the back. lift: number or (row, column) -> number. base: what an earlier drape returned; this one stays above it too. Returns its own upper side."""
        def reach(o, d):
            r = np.linalg.norm(self.coat.hit(o, d)[0] - o); p = base and base.ray_cast(Vector(o + d / np.linalg.norm(d) * 1.5), Vector(-d), 1.5)[0]
            return max(r, np.linalg.norm(np.array(p) - o)) if p else r
        up = lift if callable(lift) else lambda i, j: lift; top = [[self.coat.round(y, z, a, up(i, j)) for j, a in enumerate(angles)] for i, z in enumerate(zs)]
        for _ in range(4):  # lift the corners where the coat still looks through between them
            for i in range(len(zs) - 1):
                for j in range(len(angles) - 1):
                    q = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)]; need = 0.; P = [top[a][b][0] for a, b in q]
                    for u in (0, .25, .5, .75, 1):
                        for v in (0, .25, .5, .75, 1):
                            for p in (((1 - u) * P[0] + (u - v) * P[1] + v * P[2]) if u >= v else ((1 - v) * P[0] + (v - u) * P[3] + u * P[2]), ((1 - u - v) * P[0] + u * P[1] + v * P[3]) if u + v <= 1 else ((u + v - 1) * P[2] + (1 - v) * P[1] + (1 - u) * P[3])):
                                o = np.array([0, y, p[2]]); d = p - o; r = np.linalg.norm(d); need = max(need, reach(o, d) + .006 - r)
                    if need > 0:
                        for a, b in q: p, w = top[a][b]; d = p - (0, y, p[2]); top[a][b] = (p + d / np.linalg.norm(d) * need * .7, w)
        self.sheet(part, top, [[self.coat.round(y, z, a, low) for a in angles] for z in zs], paint); k = len(angles)
        return BVHTree.FromPolygons([p.tolist() for r in top for p, _ in r], [t for i in range(len(zs) - 1) for j in range(k - 1) for a in [i * k + j] for t in ((a, a + k, a + k + 1), (a, a + k + 1, a + 1), (a, a + k, a + 1), (a + k, a + k + 1, a + 1))])

    def band(self, part, rows, paint, closed=False):
        """Strap: rows of three corners (edge, raised middle, edge), each (place, weights)."""
        n = len(rows); v = [p for r in rows for p, _ in r]; w = [q for r in rows for _, q in r]; f = []
        for i in range(n if closed else n - 1):
            a, b = 3 * i, 3 * ((i + 1) % n); f += [(i, (a + j, b + j, b + (j + 1) % 3, a + (j + 1) % 3)) for j in range(3)]
        if not closed: f += [(0, (0, 1, 2)), (n - 2, (3 * n - 1, 3 * n - 2, 3 * n - 3))]
        self.solid(part, v, f, w, paint)

    def strap(self, part, path, width, paint, lift=.014, edge=.004, closed=False, far=1.5, fit=4):
        """Strap that lies on the coat. path: (from, direction, sideways). fit=0: the path already has a point at every bend of the coat."""
        path = [tuple(np.array(x, float) for x in q) for q in path]; path = [(o, d / np.linalg.norm(d), s) for o, d, s in path]; rows = [[self.coat.hit(o + s * q * width / 2, d, lift if q == 0 else edge, far) for q in (-1, 0, 1)] for o, d, s in path]; n = len(rows)
        for _ in range(fit):
            for i in range(n if closed else n - 1):
                k = (i + 1) % n; (o, d, s), (o2, d2, s2) = path[i], path[k]
                for e, gap in ((0, .002), (1, .007), (2, .002)):
                    need = 0.
                    for u in (0, .2, .4, .6, .8, 1):
                        p = rows[i][e][0] * (1 - u) + rows[k][e][0] * u; c = (o + s * (e - 1) * width / 2) * (1 - u) + (o2 + s2 * (e - 1) * width / 2) * u; g = d * (1 - u) + d2 * u; g /= np.linalg.norm(g)
                        c = p - g * ((p - c) @ g); near = self.coat.tree.ray_cast(Vector(c + g * far), Vector(-g), far + .05)[0]
                        if near is not None: need = max(need, (np.array(near) - p) @ g + gap)
                    if need > 0:
                        for a, x in ((i, d), (k, d2)): p, w = rows[a][e]; rows[a][e] = (p + x * need * .7, w)
        for (o, d, s), r in zip(path, rows):  # the middle stays the highest, so the strap never folds into itself
            need = max((r[e][0] - r[1][0]) @ d for e in (0, 2)) + .007
            if need > 0: r[1] = (r[1][0] + d * need, r[1][1])
        self.band(part, rows, paint, closed)

    def girth(self, part, y, z, angles, width, paint, **more):
        """Strap around the trunk."""
        self.strap(part, [((0, y, z), (sin(radians(a)), cos(radians(a)), 0), (0, 0, 1)) for a in angles], width, paint, **more)

    def cord(self, part, path, r, w, paint, mirror=False, n=3):
        self.shell(part, tube(path, [r] * len(path), n, tip=False), w, paint, mirror=mirror)

    def loop(self, part, path, r, w, paint, mirror=False):
        """Closed ring of wire: stirrups, buckles."""
        for m in (1, -1) if mirror else (1,):
            p = np.array(path, float) * (m, 1, 1); c = p.mean(0); k = len(p); x = np.cross(p[1] - p[0], p[2] - p[1]); x /= np.linalg.norm(x); w_ = {(b[:-1] + 'R' if m < 0 and b.endswith('.L') else b): q for b, q in w.items()}; rows = []
            for q in p: d = (q - c) / np.linalg.norm(q - c); rows.append([(q + d * r, w_), (q - d * r * .5 + x * r, w_), (q - d * r * .5 - x * r, w_)])
            self.band(part, rows, paint, True)

    def beam(self, part, a, b, wide, thick, face, w, paint, mirror=False):
        """Board from a to b; face: direction of its broad side."""
        a, b, u = np.array(a, float), np.array(b, float), np.array(face, float); d = (b - a) / np.linalg.norm(b - a); u -= d * (u @ d); u /= np.linalg.norm(u); s = np.cross(d, u)
        self.shell(part, [[p + s * x * wide / 2 + u * y * thick / 2 for x, y in ((-1, -1), (1, -1), (1, 1), (-1, 1))] for p in (a, b)], w, paint, mirror=mirror, rough=.0015)

    def stud(self, part, p, out, r, w, paint, mirror=False):
        p, out = np.array(p, float), np.array(out, float); out /= np.linalg.norm(out); u = np.cross(out, (0, 0, 1)); u /= np.linalg.norm(u); s = np.cross(out, u)
        self.shell(part, [[p - out * .004]] + [[p + out * r * .3 + r * (cos(a) * u + sin(a) * s) for a in np.arange(6) * np.pi / 3]] + [[p + out * r * .7]], w, paint, mirror=mirror)

    def halter(self, o, tilt, nose, cheek, throat, brow, wide=.024, tone=STRAP):
        """o, tilt: line of the head. nose: (s, h) of the noseband. cheek: (s, h, angle) from there up over the poll. throat: the same under the jaw."""
        t = radians(tilt); along, up = np.array([0, -sin(t), cos(t)]), np.array([0, cos(t), sin(t)]); at = lambda s, h: np.array([0, o[1], o[0]]) + along * s + up * h
        way = lambda a: np.array([sin(radians(a)), 0, 0]) + up * cos(radians(a)); s, h = nose
        self.strap('Halter', [(at(s, h), way(a), along) for a in np.arange(0, 360, 40)], wide * 1.1, flat(tone, tone * 1.12), lift=.012, closed=True, far=.14)

        def over(points, ends):  # left, over the middle, right
            row = [(at(s, h), way(a)) for s, h, a in points]; row += [(p, d * (-1, 1, 1)) for p, d in (row[-2::-1] if ends else row[::-1])]; pts = [self.coat.hit(p, d, far=.14)[0] for p, d in row]; path = []
            for i, (p, d) in enumerate(row):
                go = pts[min(i + 1, len(pts) - 1)] - pts[max(i - 1, 0)]; side = np.cross(go, d); path.append((p, d, side / np.linalg.norm(side)))
            return path
        for points in (cheek, throat, brow):
            if points: self.strap('Halter', over(points, True), wide, flat(tone * 1.05, tone * .94), lift=.012, far=.14)
        p, w = self.coat.hit(at(s, h), (1, 0, 0), .010, .14); self.stud('Halter', p, (1, 0, 0), .020, {'Head': 1}, flat(BRASS, BRASS * .8), True)
        return at

    def bag(self, y0, y1, z, long, deep, w, paint, x, flap=None, slant=0.):
        """Bag on each side: level rings, flat towards the animal. x: how far out its inner side lies."""
        rows = []
        for u, a, b in ((0, .74, .62), (.16, .97, .94), (.55, 1, 1), (.86, .93, .84), (1, .80, .52)):
            y = y0 + (y1 - y0) * u; l, d = long * a, deep * b; rows.append([(x, y, z - l * .92), (x + d * .62, y, z - l), (x + d, y - .012, z - l * .45), (x + d, y - .012, z + l * .45), (x + d * .62, y, z + l), (x, y, z + l * .92)])
        rows = [[(a, b, c + slant * (b - y0)) for a, b, c in r] for r in rows]; self.shell('Packs', rows, w, paint, mirror=True, rough=.004)
        if flap is not None:
            d = deep; h = y1 - y0; t = lambda q: [(x + a * d + (.010 if k in (1, 2) else 0), y1 - b * h, z + q * long * 1.02 + slant * (y1 - b * h - y0)) for k, (a, b) in enumerate(((.12, -.05), (.62, -.055), (1.00, .20), (1.07, .52), (.94, .52), (.40, .10)))]
            self.shell('Packs', [t(-.80), t(.80)], w, flat(flap), mirror=True)

    def write(self, kind, more):
        out = pathlib.Path(os.environ.get('ANIMAL_OUT', HERE)) / f'{kind}-tack.glb'; parts = self.join(self.coat.rig.names); pack.pack(out, kind, self.coat.rig, parts, {}, {}, dict(kind=kind, tack=list(parts)) | more); print('PARTS', kind, {k: len(p['f']) for k, p in parts.items()})


glb = lambda kind: HERE.parents[2] / 'game/assets/animals' / f'{kind}.glb'
under = lambda a, n: np.linspace(a, 360 - a, n)  # from the left around the belly to the right


def striped(ground, band, rows):
    return lambda c, n, i: ((band if i in rows else ground) * (1 if n[1] > -.4 else .7), 0)


def donkey():
    """Pack frame of two crossed pairs of boards on a folded blanket, a basket on each side."""
    c = Coat(glb('donkey'), ('Body', 'Muscles', 'Head', 'Jaw', 'Legs')); m = Tack(c, 71); y = .86; A = (-68, -45, -24, -8, 8, 24, 45, 68)
    m.drape('Saddle', y, (-.235, -.20, -.02, .15, .185), A, .020, striped(UNDYED, OCHRE * .8, (0, 3)))
    seat = c.round(y, 0, 0)[1]
    for z in (-.150, .110):
        w = c.round(y, z, 0)[1]
        for s, o in ((1, .012), (-1, -.012)):
            a, b = c.round(y, z, 40 * s, .032)[0], np.array([-.085 * s, 1.300, z]); m.beam('Saddle', a + (0, 0, o), b + (0, 0, o), .046, .022, (0, 0, 1), w, flat(WOOD, WOOD * .9))
    for a in (30, 52):
        p, q = c.round(y, -.215, a, .034)[0], c.round(y, .170, a, .034)[0]; m.beam('Saddle', p, q, .050, .018, (sin(radians(a)), cos(radians(a)), 0), seat, flat(PALE), True)
    m.girth('Saddle', y, .075, under(64, 13), .042, flat(ROPE * .8, ROPE * .7)); top = c.v[(abs(c.v[:, 0]) < .004) & (c.v[:, 1] > .95)]; bends = sorted({round(float(z), 3) for z in top[:, 2] if -.53 < z < -.24}, reverse=True); back = [(0, y, z) for z in [-.225] + bends]
    m.strap('Saddle', [(p, (0, 1, 0), (1, 0, 0)) for p in back] + [((0, y, -.535), (0, 1, 0), (1, 0, 0))], .026, flat(STRAP), lift=.009, edge=-.003, fit=0)  # crupper
    m.halter((.735, 1.545), 48, (.315, -.068), [(.300, -.075, 90), (.215, -.115, 90), (.110, -.120, 90), (.030, -.080, 90), (-.005, -.050, 50), (-.012, -.050, 0)], [(.215, -.115, 90), (.232, -.100, 120), (.240, -.100, 150), (.242, -.100, 180)], None, .022)
    # baskets: narrow on the side of the ribs
    y0, y1 = .650, .985; x = c.flank((.70, .80, .90, .98), (-.20, -.1, 0, .1, .18)) + .012; w = c.round(y, -.02, 90)[1]; rows = []
    for u, k in ((0, .80), (.34, .96), (.70, 1.02), (1, 1.05), (1, .90), (.93, .88)):
        q = y0 + (y1 - y0) * u; rows.append([(x + .125 + .125 * k * a if a > 0 else x + .125 + .117 * k * a, q, -.020 + .200 * k * b) for a, b in ((-1, -.55), (-.55, -1), (.55, -1), (1, -.55), (1, .55), (.55, 1), (-.55, 1), (-1, .55))])
    rows += [[(x + .125 + .070 * a, y1 + .030, -.020 + .120 * b) for a, b in ((-1, -.55), (-.55, -1), (.55, -1), (1, -.55), (1, .55), (.55, 1), (-.55, 1), (-1, .55))]]
    m.shell('Packs', rows, w, flat(REED * .82, REED, REED * .90, PALE * .9, REED * .6, SACK), mirror=True, rough=.004, caps=(0, .012))
    for z in (-.150, .110): m.cord('Packs', [(x + .020, y1 + .004, z), (x - .035, y1 + .075, z), tuple(c.round(y, z, 34, .062)[0])], .009, w, flat(ROPE), True)
    m.write('donkey', dict(seat=.02))


def horse():
    """Leather saddle with a low pommel over a dark blue blanket, two bags behind it."""
    c = Coat(glb('horse'), ('Body', 'Muscles', 'Head', 'Jaw', 'Legs')); m = Tack(c, 73); y = 1.10; A = (-78, -50, -24, 0, 24, 50, 78)
    rug = m.drape('Saddle', y, (-.250, -.215, -.02, .20, .235), A, .015, striped(INDIGO, UNDYED * .75, (0, 3)))
    B = (-54, -28, 0, 28, 54); tall = (.080, .098, .056, .046, .066, .108, .100); side = (.03, .85, 1, .85, .03)
    m.drape('Saddle', y, (-.205, -.170, -.095, .035, .115, .165, .190), B, lambda i, j: .024 + (tall[i] - .024) * side[j] - .008 * (j == 2 and 1 < i < 5), lambda c_, n, i: (OLD * (1.0 if n[1] > .8 else .85) if 0 < i < 5 else OLD * .68, 0), low=.008, base=rug)
    for s in (1, -1): m.drape('Saddle', y, (-.090, .190), [s * a for a in (50, 74, 100)][::s], .026, flat(OLD * .9, OLD * .8), low=.012, base=rug)
    m.girth('Saddle', y, .115, under(78, 10), .056, flat(STRAP, STRAP * 1.12))
    x = c.flank((.95, 1.05, 1.15), (.05, .10, .15)); w = c.round(y, .10, 90)[1]
    for s in (1, -1):
        q = {k: v for k, v in w.items()}; line = [(c.round(y, .10, 66, .032)[0]), (c.round(y, .10, 84, .034)[0]), np.array([x + .032, 1.00, .10]), np.array([x + .030, .800, .10])]
        m.band('Saddle', [[(p * (s, 1, 1) + (0, 0, -.014), q), (p * (s, 1, 1) + (s * .008, 0, 0), q), (p * (s, 1, 1) + (0, 0, .014), q)][::s] for p in line], flat(STRAP))
    m.loop('Saddle', [(x + .030 + a, .800 + b, .10) for a, b in ((-.012, 0), (.012, 0), (.056, -.085), (.056, -.115), (-.056, -.115), (-.056, -.085))], .009, w, flat(IRON), True)
    m.halter((1.010, 2.010), 54, (.375, -.080), [(.360, -.085, 90), (.250, -.130, 90), (.130, -.140, 90), (.055, -.090, 90), (.026, -.055, 50), (.020, -.055, 0)], [(.250, -.130, 90), (.275, -.115, 120), (.285, -.110, 150), (.288, -.110, 180)], None)
    x = c.flank((1.02, 1.10, 1.20, 1.28), (-.50, -.42, -.34, -.28)) + .010; w = c.round(y, -.38, 60)[1]
    m.bag(1.020, 1.285, -.385, .125, .100, w, flat(OLD * .9, OLD, OLD, OLD * .9), x, OLD * .75)
    m.girth('Packs', y, -.385, (-52, -34, -16, 0, 16, 34, 52), .050, flat(STRAP), lift=.016)
    for s in (1, -1):
        p = c.round(y, -.385, 52 * s, .010)[0]; q = np.array([s * (x + .020), 1.290, -.385]); m.band('Packs', [[(e + (0, 0, -.025), w), (e + (0, .010, 0), w), (e + (0, 0, .025), w)][::s] for e in (p, (p + q) / 2 + (0, .010, 0), q)], flat(STRAP))
    m.write('horse', dict(seat=.036))


def camel():
    """Blanket over the hump, on it a padded seat between two arches of wood; two large woven bags behind."""
    c = Coat(glb('camel'), ('Body', 'Muscles', 'Head', 'Jaw', 'Legs')); m = Tack(c, 79); y = 1.66; A = (-80, -48, -22, 0, 22, 48, 80)
    rug = m.drape('Saddle', y, (-.300, -.255, -.12, .02, .16, .270, .300), A, .026, striped(MADDER, OCHRE, (0, 5)))
    B = (-40, -22, 0, 22, 40); tall = (.060, .070, .056, .056, .070, .060); side = (.35, .92, 1, .92, .35)
    m.drape('Saddle', y, (-.150, -.115, -.04, .06, .135, .170), B, lambda i, j: .030 + tall[i] * side[j], lambda c_, n, i: (FELT * (1.1 if n[1] > .8 else .95) if 0 < i < 4 else LEATHER, 0), low=.012, base=rug)
    for z, high in ((-.195, .150), (.215, .190)):
        m.drape('Saddle', y, (z - .020, z + .020), (-46, -24, 0, 24, 46), .075, flat(WOOD), low=.020, base=rug)
        p, w = c.round(y, z, 0, .05); m.beam('Saddle', p, p + (0, high - .05, 0), .050, .034, (0, 0, 1), w, flat(PALE))
    m.girth('Saddle', 1.60, .080, under(76, 9), .060, flat(ROPE * .75, ROPE * .65), lift=.016)
    m.halter((1.255, 2.225), 13, (.300, -.076), [(.285, -.080, 90), (.200, -.110, 90), (.100, -.120, 90), (.025, -.080, 90), (-.010, -.050, 50), (-.018, -.050, 0)], [(.200, -.110, 90), (.212, -.100, 120), (.218, -.100, 150), (.220, -.100, 180)], None, .024, MADDER * .8)
    x = c.flank((1.36, 1.50, 1.65, 1.78), (-.46, -.36, -.26, -.16, -.06)) + .014; w = c.round(y, -.26, 80)[1]
    m.bag(1.330, 1.790, -.270, .215, .185, w, striped(UNDYED * .92, MADDER * .95, (1,)), x, UNDYED * .72)
    for z in (-.262,):
        turns = (0, 12, 24, 36, 48, 62); ring = [c.round(y, z, a, .046)[0] for a in turns] + [np.array([x + .050, 1.800, z])]; hold = [c.round(y, z, a)[1] for a in turns] + [w]; row = [(p * (-1, 1, 1), q) for p, q in list(zip(ring, hold))[:0:-1]] + list(zip(ring, hold))
        m.band('Packs', [[(p + (0, 0, -.030), q), (p + np.array([p[0] * .02, .010, 0]), q), (p + (0, 0, .030), q)] for p, q in row], flat(ROPE, ROPE * .9))
    m.write('camel', dict(seat=.076))


def ibex():
    """Light saddle: a small pad of leather on felt, girth and breast strap."""
    c = Coat(glb('ibex'), ('Body', 'Muscles', 'Head', 'Jaw', 'Legs')); m = Tack(c, 83); y = .70; A = (-72, -50, -28, -9, 9, 28, 50, 72)
    m.drape('Saddle', y, (-.170, -.145, -.02, .125, .150), A, .013, striped(FELT, OCHRE * .75, (0, 3)))
    B = (-48, -30, -13, 0, 13, 30, 48); tall = (.050, .058, .034, .030, .046, .062, .056); side = (.03, .62, .94, 1, .94, .62, .03)
    m.drape('Saddle', y, (-.130, -.108, -.055, .025, .075, .105, .122), B, lambda i, j: .019 + (tall[i] - .019) * side[j], lambda c_, n, i: (LEATHER * (1.08 if n[1] > .8 else .95) if 0 < i < 5 else OLD, 0), low=.007)
    m.girth('Saddle', y, .070, under(70, 13), .036, flat(STRAP, STRAP * 1.12), lift=.012)
    m.write('ibex', dict(seat=.03))


if __name__ == '__main__':
    for kind in (sys.argv[sys.argv.index('--') + 1:] if '--' in sys.argv else ('donkey', 'horse', 'camel', 'ibex')): {'donkey': donkey, 'horse': horse, 'camel': camel, 'ibex': ibex}[kind]()
