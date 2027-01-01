"""Shared pieces of the caves: Deepgate's masonry, mushrooms, crystals and ice. The front looks toward -Y."""
import pathlib, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1] / 'watch-parts'))
from watch import *

# Paler than above ground, for the caves have no sky.
colors = dict(colors, Ash=(142, 141, 146), Flint=(118, 119, 130), Lime=(166, 158, 146), Mist=(150, 150, 152), Chip=(168, 164, 158), Moss=(88, 116, 92),
              Rock=(104, 104, 122), Cliff=(88, 90, 108), Ledge=(122, 122, 138), Red=(136, 52, 56), Rust=(112, 70, 54), Rail=(120, 118, 124),
              Stem=(196, 206, 206), Cap=(142, 108, 176), Hood=(118, 86, 156), Brim=(170, 138, 198), Sand=(196, 158, 104), Dune=(172, 134, 88),
              **{'glow gill': (66, 226, 190), 'glow gem': (112, 138, 232), 'glow gem pale': (164, 186, 250), 'glow gem deep': (76, 92, 186),
                 'glow ice': (112, 170, 206), 'glow ice pale': (176, 222, 240), 'glow ice deep': (72, 126, 170), 'glow water': (74, 176, 190)})


def rock(w, d, h, mats=('Rock', 'Cliff', 'Ledge'), cuts=13):
    return lump(R, (w, d, h), cuts, 'rock').painted(shade(R, mats))


def prism(x, y, r, h, lean, mats, n=6, z=-.05):
    """A crystal that stands on the ground and leans toward `lean`."""
    lx, ly = lean
    rows = [ring(x+lx*t, y+ly*t, z+h*t, r*k, n, R.random()*.2) for t, k in ((0, .8), (.72, 1.), (1., .06))]
    body = Solid.loft(rows, mats[0], cap1=mats[1])
    i = [0]
    def tone(P, m):
        i[0] += 1
        return mats[i[0] % len(mats)]
    return body.painted(tone)


def mushroom(x, y, r, h, n=11):
    lean = R.uniform(-.12, .12)*h
    at = lambda z: x+lean*(z/h)**2
    stem = Solid.loft([ring(at(z*h), y, z*h-.05, r*k, 7) for z, k in ((0, .27), (.25, .17), (.7, .15), (.95, .22))], 'Stem')
    gill = Solid.loft([ring(at(h), y, h*.9, r*.18, n), ring(at(h), y, h*.98, r*.93, n)], 'glow gill')
    cap = Solid.loft([ring(at(h), y, h*.98+r*z, r*k, n) for z, k in ((0, .95), (.1, 1.), (.3, .84), (.48, .5), (.56, .1))], 'Cap', cap1='Cap').painted(shade(R, ('Cap', 'Hood', 'Brim')))
    return [stem, gill, cap]


def cloth(thing, node, faces):
    """Thin silk or shed skin: an open sheet that keeps the side its faces look to. faces = (points, material)."""
    me = bpy.data.meshes.new(node); V, F, K, names = [], [], [], []
    for P, m in faces:
        for tri in ((0, 1, 2), (0, 2, 3), (0, 3, 4))[:len(P)-2]:
            q = [Vector(P[i]) for i in tri]
            if (q[1]-q[0]).cross(q[2]-q[0]).length < 1e-5: continue
            if m not in names: names.append(m)
            F.append([len(V), len(V)+1, len(V)+2]); V += q; K.append(names.index(m))
    me.from_pydata(V, [], F); me.polygons.foreach_set('material_index', K)
    for n in names: me.materials.append(thing.mat(n))
    o = bpy.data.objects.new(node, me); bpy.context.scene.collection.objects.link(o); o.parent = thing.top
    state = node.partition('/')[0]; thing.count[state] = thing.count.get(state, 0)+len(F)


def glowing(rnd, names=('glow egg deep', 'glow egg', 'glow egg pale')):
    """Painter for eggs with a light inside: pale at the foot and in the middle, deep toward the top and at the edge."""
    def f(P, m):
        n = Vector()
        for a, b in zip(P, P[1:]+P[:1]): n += a.cross(b)
        n.normalize(); z = -n.y*.55-n.z*.5+rnd.uniform(-.22, .22)
        return names[2] if z > .18 else names[0] if z < -.28 else names[1]
    return f


def ribs(cx, cy, cz, rx, ry, rz, n, open=0.):
    """A shed shell in rings along y that has burst open on its back. Needs the colors Skin, Dry, Fold and Hollow."""
    rows = []
    for k in range(n+1):
        a = math.pi*(k+.35)/(n+.7); w = math.sin(a)**.75; y = cy-math.cos(a)*ry
        rows.append([vec(cx+math.cos(b)*rx*w*(1.05 if k % 2 else .95), y, cz+math.sin(b)*rz*w*(1.05 if k % 2 else .95)) for b in [rad(90+open*w+q*(360-2*open*w)/14) for q in range(15)]])
    F = []
    for r in range(n):
        for q in range(14):
            F.append(([rows[r][q], rows[r][q+1], rows[r+1][q+1], rows[r+1][q]], 'Skin' if (r % 2 and q % 5) else ('Dry' if q % 4 else 'Fold')))
    inner = [([p.lerp(vec(cx, p.y, cz), .1) for p in reversed(P)], 'Hollow') for P, m in F]
    return F+inner


def lit(*mats, rough=.22):
    """Painter by the way a face looks: the first material below, the last on top. `mats` go from dark to pale."""
    def f(P, m):
        n = Vector()
        for a, b in zip(P, P[1:]+P[:1]): n += a.cross(b)
        n.normalize(); t = .5+n.z*.42-n.y*.12+R.uniform(-rough, rough)
        return mats[max(0, min(len(mats)-1, int(t*len(mats))))]
    return f


def curve(points, k=4):
    """A soft line through the points."""
    P = [Vector(p) for p in points]; P = [P[0]*2-P[1]]+P+[P[-1]*2-P[-2]]; out = []
    for a, b, c, d in zip(P, P[1:], P[2:], P[3:]):
        for i in range(k):
            t = i/k; out.append((b*2+(c-a)*t+(a*2-b*5+c*4-d)*t*t+(b*3-a-c*3+d)*t**3)/2)
    return out+[P[-2]]


def gnarl(points, radii, paint, n=10, lobes=3, deep=.16, twist=.55, k=4, rough=.05):
    """A twisted root or trunk: ridges wind round it."""
    line = curve(points, k); m = len(line); rows = []; side = None
    for i, p in enumerate(line):
        way = (line[min(i+1, m-1)]-line[max(i-1, 0)]).normalized()
        side = (side or (Vector((1, 0, 0)) if abs(way.x) < .8 else Vector((0, 1, 0)))); side = (side-way*side.dot(way)).normalized(); up = way.cross(side)
        t = i/(m-1)*(len(radii)-1); j = min(int(t), len(radii)-2); r = radii[j]+(radii[j+1]-radii[j])*(t-j)
        row = []
        for q in range(n):
            a = q*math.tau/n; d = r*(1+deep*math.cos(lobes*a+i*twist)+R.uniform(-rough, rough))
            row.append(p+side*math.cos(a)*d+up*math.sin(a)*d)
        rows.append(row)
    return Solid.loft(rows, 'rock', cap0='rock', cap1='rock').painted(paint)
