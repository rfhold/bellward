"""Large shapes on a finished trunk: muscles that stand out, broad locks of a mane, shaggy edges of wool. All of them must read from high above."""
from math import cos, pi, sin

import numpy as np

import four
import mount


def muscle(m, part, on, y, z, high, long, out, weights, paint, tilt=0., n=8, back=0.):
    """A flat dome on both flanks. y, z: its middle; high, long: half its height and length; tilt leans its upper end forward, in degrees; back moves its highest place to the rear, in shares of long."""
    a = np.arange(n) / n * 2 * pi; t = np.radians(tilt); c, s = cos(t), sin(t); rows = []
    for q, o in ((1., -.022), (.93, .25 * out), (.55, .85 * out)):
        r = []
        for u, v in zip(np.cos(a) * high * q, np.sin(a) * long * q - back * long * (1 - q)):
            yy, zz = y + u * c - v * s, z + u * s + v * c
            try: x = four.wall(m, on, yy, zz)
            except ValueError: x = min((p[0] for p in r), default=.05)
            r.append((x + o, yy, zz))
        rows.append(np.array(r))
    m.shell(part, rows, weights, paint, caps=(0, .10 * out), mirror=True)


def ribbon(path, half, first, out, flat, n=5):
    """Rings of a lock that lies on a surface: its broad side always faces out. first: broad direction at the root.
    tube() would carry that direction on, and where hair falls nearly along the crest the lock would stand on edge."""
    p = np.array(path, float); a = np.arange(n) / n * 2 * pi; first = np.array(first, float); unit = lambda v: v / np.linalg.norm(v); rings = []
    for i, h in enumerate(half):
        d = unit(p[min(i + 1, len(p) - 1)] - p[max(i - 1, 0)]); w = unit(first - d * (first @ d)) if i == 0 else unit(np.cross(d, np.array(out, float)))
        w = -w if i and w[2] < 0 else w; o = np.cross(d, w)
        rings.append(p[i] + h * (np.cos(a)[:, None] * w + flat * np.sin(a)[:, None] * o))
    return rings + [p[-1:]]


def free(q, loose, shares):
    """Weights along a lock: the tip follows the joint loose, the root its place on the crest."""
    return q if loose is None else [{b: x * (1 - w) for b, x in q.items()} | ({loose: w} if w else {}) for w in shares]


def locks(m, part, line, base, spec, paint, on='Body', sweep=-.3, lift=.05, flat=.26, loose=None):
    """Single broad locks on the crest of a neck. spec: (place along the line 0 to 1, side, length, half width, how far it stands off)."""
    places = mount.spread(line, base, 41)
    for u, side, long, wide, off in spec:
        _, at, d, q = places[round(u * 40)]; up = np.array([-d[1], d[0]]); path = []
        for f, h, x in ((0, -.03, .0), (.12, lift, .030), (.45, None, off), (.80, None, off * .9), (1, None, off * 1.05)):
            if h is None:
                p = at + np.array([sweep * long * f ** 1.4, -long * (f - .10)])
                try: wall = four.wall(m, on, p[1], p[0])
                except ValueError: wall = .03
                x = wall * (1 if f < .9 else .95) + off * (1 if f < .5 else 1.25)
            else: p = at + up * h
            path.append((side * x, p[1], p[0]))
        m.shell(part, ribbon(path, (wide * .55, wide * .95, wide, wide * .62), (0, d[1], d[0]), (side, .35, 0), flat), free(q, loose, (0, .1, .45, .8, 1.)), paint, rough=.004)


def teeth(rng, locks, uneven=.55):
    """Where the tips and the notches of a torn edge lie, 0 to 1, at uneven distances, and how long each of them is."""
    w = rng.uniform(1 - uneven, 1 + uneven, locks); e = np.r_[0, np.cumsum(w)] / w.sum(); u = [0.]
    for k in range(locks): u += [e[k] + (e[k + 1] - e[k]) * rng.uniform(.35, .65), e[k + 1]]
    return u, np.array([x for k in range(locks) for x in (-.5 * rng.uniform(.4, 1.3), w[k] * rng.uniform(.7, 1.1))] + [-.3])


def sheet(m, part, rows, weights, paint, flip, shut=False):
    """Rows of corners from the root to the underside, as one surface; shut: as one closed mass. paint gets 0 for the upper half, 1 for the lower one and 2 for the underside."""
    n = len(rows[0]); f, level = [], []
    for k in range(len(rows) - 1):
        for j in range(n - 1):
            a, b, c, d = k * n + j, k * n + j + 1, (k + 1) * n + j + 1, (k + 1) * n + j
            for t in ((a, b, c), (a, c, d)) if j % 2 == 0 else ((a, b, d), (b, c, d)): f.append(list(t[::-1] if flip else t)); level.append((2 if k == len(rows) - 2 else int(k * 2 >= len(rows) - 2), len(f) // 2))
    m.add(part, [p for row in rows for p in row], f, weights, level, paint)
    if not shut: return
    # its back, from the underside to the root, and its ends, unless the other flank closes them in the middle: whatever bends, nobody looks into it
    s = m.parts[part][-1]; k = len(rows); turned = list(s['f'][0]) != f[0]; more = []
    for j in range(n - 1): a, b, c, d = (k - 1) * n + j, (k - 1) * n + j + 1, j + 1, j; more += [(a, b, c), (a, c, d)]
    for j in (j for j in (0, n - 1) if any(row[j][0] for row in rows)): more += [(j, (i + 1) * n + j, i * n + j)[::1 if j else -1] for i in range(1, k - 1)]
    more = np.array([t[::-1] if flip else t for t in more]); more = more[:, ::-1] if turned else more
    v = s['v'][more]; c = np.cross(v[:, 1] - v[:, 0], v[:, 2] - v[:, 0]); size = np.linalg.norm(c, axis=1); whole = size > 1e-6
    s['f'] = np.vstack([s['f'], more[whole]]); s['c'] = np.vstack([s['c'], [[*q[0], q[1]] for q in (paint(p.mean(0), x / l, 1) for p, x, l in zip(v[whole], c[whole], size[whole]))]])


def under(m, on):
    """Gives the weights of the surface under a place: those of the nearest point of the nearest facet, so that what lies on it stays on it however it bends."""
    tri, own = [], []
    for s in m.parts[on]:
        tri.append(np.array(s['v'], float)[s['f']]); own += [[s['w'][i] for i in t] for t in s['f']]
    A, B, C = np.concatenate(tri).transpose(1, 0, 2); dot = lambda a, b: np.einsum('ij,ij->i', a, b)

    def at(p):
        best = None
        ab, ac, ap = B - A, C - A, p - A; d00, d01, d11, d20, d21 = dot(ab, ab), dot(ab, ac), dot(ac, ac), dot(ap, ab), dot(ap, ac); q = np.maximum(d00 * d11 - d01 * d01, 1e-15)
        v, w = (d11 * d20 - d01 * d21) / q, (d00 * d21 - d01 * d20) / q; inside = np.stack([1 - v - w, v, w], 1); share = [np.where((inside >= 0).all(1)[:, None], inside, 9.)]
        for i, j, P, Q in ((0, 1, A, B), (1, 2, B, C), (2, 0, C, A)):
            t = np.clip(dot(p - P, Q - P) / np.maximum(dot(Q - P, Q - P), 1e-15), 0, 1); e = np.zeros((len(A), 3)); e[:, i], e[:, j] = 1 - t, t; share.append(e)
        for e in share:
            far = np.where(e[:, 0] > 5, 9., np.linalg.norm(e[:, :1] * A + e[:, 1:2] * B + e[:, 2:] * C - p, axis=1)); k = int(far.argmin())
            if best is None or far[k] < best[0] - 1e-9: best = far[k], k, e[k]
        _, k, e = best; out = {}
        for x, w in zip(e, own[k]):
            for b, y in w.items(): out[b] = out.get(b, 0.) + float(x * y)
        return {b: y for b, y in out.items() if y > 1e-4}
    return at


def pelt(m, part, top, low, locks, thick, torn, paint, on='Body', seed=1, lean=.03):
    """One broad shaggy mass on each flank. It comes out of the body along top, swells and lies on it, hangs down to low, and only its lower edge is torn. top, low: (z, y) from the rear to the front; locks: how many tips the edge has.
    Every corner moves with the exact place of the body under it."""
    held = under(m, on); u, long = teeth(np.random.default_rng(seed), locks)

    def side_of(y, z):
        try: return four.wall(m, on, y, z)
        except ValueError: return 0.
    line = lambda row, x: np.array([np.interp(x, np.linspace(0, 1, len(row)), [q[k] for q in row]) for k in (0, 1)])
    for q in (1, -1):
        rows = [[], [], [], [], []]
        for x, far in zip(u, long):
            a, b = line(top, x), line(low, x); full = sin(pi * min(1., max(0., x))) ** .5; end = x in (0, 1); tip = torn * far * (.3 if end else 1); away = -lean if far > 0 else 0
            for row, (z, y), out in zip(rows, (a, a + (b - a) * .30, a + (b - a) * .68, b + (away, -tip), b + (0, (a[1] - b[1]) * .25 - tip)), (-.030, thick * .80 * full, thick * full, thick * (.95 if far > 0 else .60), -.015)):
                row.append([max(.0, side_of(y, z) + (-.012 if end else out)), y, z])
            # below the belly there is nothing to lie on: a tip hangs there drawn in to less than half, it does not tuck in to the middle, and the underside stays behind it
            rows[3][-1][0] = max(rows[3][-1][0], .40 * rows[2][-1][0]); rows[4][-1][0] = max(0., min(rows[4][-1][0], .80 * rows[3][-1][0]) - .035)
        for j in (0, -1):   # where both flanks end near the middle, as at the throat, they meet in it
            if max(row[j][0] for row in rows) < .08:
                for row in rows: row[j][0] = 0.
        rows = [[(q * x, y, z) for x, y, z in row] for row in rows]
        sheet(m, part, rows, [held(np.array(p)) for row in rows for p in row], paint, q > 0, shut=True)


def drape(m, part, line, base, spec, paint, on='Body', side=-1, torn=.10, lift=(.03, .06), loose=None, seed=1):
    """A mane that lies to one side in a few large locks. Each runs smoothly along the crest and only its lower edge is torn. spec: (from, to along the line 0 to 1, length, how far its tip lies back, tips, how far it stands off). lift: how high it stands on the crest, at the rear end, where the hands of a rider are, and at the front."""
    places = mount.spread(line, base, 81); rng = np.random.default_rng(seed)
    for a, b, long, back, tips, thick in spec:
        u, more = teeth(rng, tips); rows = [[] for _ in range(6)]; hold = [[] for _ in range(6)]
        for x, far in zip(u, more):
            _, at, d, q = places[round((a + (b - a) * x) * 80)]; up = np.array([-d[1], d[0]]); full = sin(pi * x) ** .5; tip = long * (.62 + .38 * full) + torn * far * (.4 if x in (0, 1) else 1)
            high = np.interp(a + (b - a) * x, (.40, .62), lift); path = [(-side * .030, at - up * .020), (side * .004, at + up * high * (.55 + .45 * full))]
            for f, out in ((.32, .75), (.68, 1.), (1., .8), (.84, None)):
                p = at + np.array([-back * f ** 1.3 - .2 * back * max(0, far) * (f == 1), -tip * f]); wall = mount.wide(m, (on,), p[1], p[0]); path.append((side * (wall + (thick * out * (.45 + .55 * full) if out else -.012)), p))
            for row, w, (sx, p), share in zip(rows, hold, path, (0, 0, .25, .6, 1., .8)): row.append((sx, p[1], p[0])); w.append(free(q, loose, (share,))[0] if loose else q)
        sheet(m, part, rows, [w for row in hold for w in row], paint, side > 0)


def stream(m, part, line, base, spec, paint, out=.42, up=.30, loose=None):
    """Torn strands that blow back off a crest instead of lying on the neck. spec: (place along the line 0 to 1, side, length, half width, and how far it goes out and up if not like the others)."""
    places = mount.spread(line, base, 41); usual = out, up
    for u, side, long, wide, *own in spec:
        out, up = own or usual
        _, at, d, q = places[round(u * 40)]; path = [(side * .01, at[1] - .02, at[0])]; h = 0.
        for f in (.18, .50, .80, 1.):
            h = up * long * (f - .95 * f * f); path.append((side * (.02 + out * long * f), at[1] + h + .02, at[0] - long * f * .86))
        m.shell(part, ribbon(path, (wide * .70, wide * 1.05, wide, wide * .60), (0, d[1], d[0]), (side * .55, .85, 0), .24), free(q, loose, (0, .2, .55, .85, 1.)), paint, rough=.006)


def blot(blobs, c):
    """Whether a facet lies in one of the patches. blobs: (x, y, z, half width, half height, half length)."""
    return any(sum(((p - q) / r) ** 2 for p, q, r in zip(c, b, b[3:])) < 1 for b in blobs)


def apart(m, parts, name, inside):
    """Facets that inside(center) picks become a part of their own, so that the game can color the coat and leave them."""
    for part in parts:
        for s in list(m.parts[part]):
            pick = np.array([bool(inside(c)) for c in s['v'][s['f']].mean(1)])
            if not pick.any(): continue
            m.parts.setdefault(name, []).append(dict(v=s['v'], f=s['f'][pick], w=s['w'], c=s['c'][pick])); s['f'] = s['f'][~pick]; s['c'] = s['c'][~pick]
