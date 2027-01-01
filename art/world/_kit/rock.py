"""Rocks: a set of convex solids, broken into four pieces by a tree of planes."""
from shape import *


def block(rnd, size, cuts=14, m='rock', flat=.12):
    """Uneven block with broad facets, bottom centre at the origin."""
    x, y, z = size; s = Solid.cube((x, y, z), m)
    c = vec(0, 0, z * .5)
    for i in range(cuts):
        a = i * 2.4 + rnd.uniform(-.5, .5); t = rnd.uniform(-.1, .35) if i < cuts // 2 else rnd.uniform(.5, 1.6)
        n = ring(a, 1, t).normalized(); e = math.sqrt((n.x * x / 2) ** 2 + (n.y * y / 2) ** 2 + (n.z * z / 2) ** 2)
        s = s.clip(n, n.dot(c) + e * rnd.uniform(1.02, 1.14) , m)
    return s


def wide(s): return min(max(p[i] for p in s.points()) - min(p[i] for p in s.points()) for i in range(3))


def split(solids, tree, fresh, chip=.09):
    """tree: piece number, or (normal, distance, below, above). Returns {piece: solids}."""
    if isinstance(tree, int): return {tree: solids}
    n, d, below, above = tree; n = Vector(n).normalized(); out = {}
    for sign, sub in ((1, below), (-1, above)):
        half = []
        for i, s in enumerate(solids):
            c = s.clip(n * sign, d * sign - .001 - .005 * i, fresh)   # no two breaks in one plane
            if not c or wide(c) < .035: continue
            if c is not s and chip:
                e = (n * sign + UP * .75).normalized()
                k = c.clip(e, c.reach(e) - chip, fresh); c = k or c
                if wide(s) > .8:   # a large break is never one flat sheet
                    side = UP.cross(n).normalized() * sign
                    for w, r in ((.34, .10), (-.45, .14)): e = (n * sign + side * w - UP * w * .4).normalized(); c = c.clip(e, c.reach(e) - r, fresh) or c
            half.append(c)
        for k, v in split(half, sub, fresh, chip).items(): out.setdefault(k, []).extend(v)
    return out


def rock(name, colors, solids, tree, moves, rubble, paint, fresh, chip=.09):
    """moves: {piece: (dx, dy, degrees)}. Writes full, piece1..4 and rubble."""
    t = Thing(name, colors)
    solids = [s.painted(paint) for s in solids]
    t.add('full/rock', solids)
    for k, v in sorted(split(solids, tree, fresh, chip).items()):
        x, y, a = moves[k]; m = Matrix.Translation(vec(x, y, 0)) @ Matrix.Rotation(rad(a), 4, 'Z')
        t.add(f'piece{k}/rock', [s.turned(m) for s in v])
    t.add('rubble/rock', [s.painted(paint).clip(-UP, .12, 'rock').painted(paint) for s in rubble])
    t.save()
