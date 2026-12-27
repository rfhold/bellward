"""Shared by the rare rings and necklaces."""
from lib import *

class Rare(Item):
    """Item that leaves no measuring files behind in this folder."""
    def save(self):
        import lib
        class Quiet:
            def __truediv__(s, o): return s
            def mkdir(s, **k): pass
            def write_text(s, t): pass
        keep, lib.HERE = lib.HERE, Quiet()
        try: super().save()
        finally: lib.HERE = keep

def tube(P, C, mats, n=6, up=(0, 1, 0), flat=1, tip=None, turn=0, caps=(None, None)):
    """Loft along C = (x, y, z, r). `flat` squeezes the section along the second axis; mats as in Part.loft."""
    Q = [Vector(c[:3]) for c in C]; R = []; u = Vector(up)
    for i, c in enumerate(C):
        t = (Q[min(i+1, len(Q)-1)]-Q[max(i-1, 0)]).normalized(); a = (u-t*u.dot(t)).normalized(); b = t.cross(a)
        R.append([Q[i]+(a*math.cos(k)*flat+b*math.sin(k))*c[3] for k in (math.tau*(j+.5)/n+turn for j in range(n))])
    end = [[tip]] if tip else []; first = mats if isinstance(mats, str) else mats(0, 0) if callable(mats) else mats[0]
    return P.loft(R+end, mats, (caps[0] or first, None if tip else caps[1] or first))

def hull(P, points, hue):
    """Block with flat facets; hue(normal, centre) names the material. Points in millimetres."""
    t = bmesh.new(); vs = [t.verts.new(p) for p in points]; bmesh.ops.convex_hull(t, input=vs)
    bmesh.ops.delete(t, geom=[v for v in t.verts if not v.link_faces], context='VERTS')
    bmesh.ops.recalc_face_normals(t, faces=t.faces); bmesh.ops.dissolve_limit(t, angle_limit=.1, verts=t.verts, edges=t.edges); bmesh.ops.triangulate(t, faces=t.faces)
    m = {v: P.v(v.co) for v in t.verts}
    for f in t.faces: P.f([m[v] for v in f.verts], hue(f.normal, f.calc_center_median()))
    t.free()

def necklace(tag, name, like, tilt, radius=None, widen=0):
    """Necklace on the measured cord of a finished one."""
    import neck as N
    class RareNeck(N.Neck, Rare): pass
    N.CORDS[tag] = N.CORDS[like]
    if radius: N.R = radius
    I = RareNeck(tag, name, tilt)
    if widen:
        c = sum(I.C, Vector())/len(I.C); I.C = [p+Vector((p.x-c.x, p.y-c.y, 0)).normalized()*widen for p in I.C]; I.C[0] = Vector()
    return I
