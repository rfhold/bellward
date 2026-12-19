"""Mesh construction and flat glTF export for the Bellward rigs."""

from math import cos, sin, pi, radians
from pathlib import Path
import sys

import bmesh
import bpy
from mathutils import Vector as V, Matrix
from mathutils.bvhtree import BVHTree


OUT = Path(__file__).resolve().parents[1] / "assets" / "actors"
OUT.mkdir(parents=True, exist_ok=True)
scene = bpy.context.scene
for obj in list(bpy.data.objects):
    bpy.data.objects.remove(obj, do_unlink=True)
materials = {}
models = {}
parts = {}

ink, brown, hide, tan = "251c26", "482831", "75412b", "b07543"
ivory, bone, shadow = "fff0bc", "e8cc95", "99795f"
gold, shine = "efa431", "ffdc64"
iron, slate, steel, silver = "303146", "465377", "8195ad", "d7e8ef"
red, wine, scarlet = "c0262b", "741832", "f13a24"
sea, mint = "11978e", "70fff0"
sides = ((-1, "r"), (1, "l"))


def part(name="body", origin=(0, 0, 0)):
    global verts, faces, colors
    _, verts, faces, colors = parts.setdefault(name, (V(origin), [], [], []))


def face(color, *indices):
    faces.append(indices)
    colors.append(color)


def loft(color, rings):
    last = None
    for ring in rings:
        ix = list(range(len(verts), len(verts) + len(ring)))
        verts.extend(map(V, ring))
        if last is None:
            face(color, *ix[::-1])
        else:
            for i in range(len(ix)):
                face(color, last[i-1], last[i], ix[i], ix[i-1])
        last = ix
    face(color, *last)


def circle(n):
    return [(sin((i+.5)*2*pi/n), -cos((i+.5)*2*pi/n)) for i in range(n)]


def curve(values, steps=2):
    """Interpolate sections while keeping every authored contour."""
    for i,(a,b) in enumerate(zip(values,values[1:])):
        yield a
        m=(b-values[max(0,i-1)])*.45
        k=(values[min(len(values)-1,i+2)]-a)*.45
        for j in range(1,steps):
            t=j/steps
            yield a+(b-a)*(t*t*(3-2*t))+t*(1-t)*((1-t)*m-t*k)
    yield values[-1]


def shape(c, *rows, n=12):
    """Horizontal sections: height, half-width, half-depth, optional y and x offsets."""
    def ring(z, w, d, y=0, x=0):
        return [(x+w*a, y+d*b, z) for a, b in circle(n*2)]
    # Interpolate the offsets separately from the radii (mathutils has four components).
    data=[r+(0,)*(5-len(r)) for r in rows]
    steps=2 if len(rows)>2 else 1
    sections=zip(curve([V(r[:3]) for r in data],steps),curve([V(r[3:]) for r in data],steps))
    loft(c, (ring(*size,*center) for size,center in sections))


def gem(c, point, w, d=None, h=None, n=8):
    x, y, z = point
    d = d or w
    h = h or w
    count=2*n if n>6 else n+2
    latitudes=n+1 if n>6 else 5
    if max(w,d,h)<=.036:
        count,latitudes=8,5
    loft(c, ([(x+w*a*cos(t),y+d*b*cos(t),z+h*sin(t)) for a,b in circle(count)]
             for t in ((i/latitudes-.5)*3.02 for i in range(latitudes+1))))


def sweep(c, *sections, n=8):
    """Parallel transport a cross section along a bent spine."""
    if len(sections)>2:
        sections=[(p.xyz,p.w) for p in curve([V((*p,r)) for p,r in sections],2 if n<10 else 3)]
    points=[V(p) for p,r in sections]
    rings=[]
    for i,(p,(_,radius)) in enumerate(zip(points,sections)):
        tangent=(points[min(i+1,len(points)-1)]-points[max(i-1,0)]).normalized()
        if not i:
            u=tangent.cross(V((0,1,0)) if abs(tangent.y)<.95 else V((1,0,0))).normalized()
        else:
            u=prev.rotation_difference(tangent) @ u
        v=tangent.cross(u)
        rings.append([p+radius*(u*x+v*y) for x,y in circle(n*2 if n>6 else n+3)])
        prev=tangent
    loft(c,rings)


def profile(c,a,b,*rows,n=8):
    sweep(c,*[(V(a).lerp(V(b),t),r) for t,r in rows],n=n)


def rod(c, a, b, r, end=None, n=7):
    sweep(c,(a,r),(b,r if end is None else end),n=n)


def rim(c,a,b,r,n=10):
    profile(c,a,b,(0,r*.87),(.17,r),(.81,r),(1,r*.87),n=n)


def spike(c, a, b, r):
    profile(c,a,b,(0,r),(.36,r*.808),(.75,r*.407),(1,.004),n=6)


def panel(c, points, delta=(0, .035, 0)):
    center=sum(map(V,points),V())/len(points)
    loft(c, [[center.lerp(V(p),k)+V(delta)*t for p in points]
             for k,t in ((.938,0),(1,.21),(1,.8),(.938,1))])


def fabric(rows, tint, delta):
    """A folded sheet, closed along the outer boundary."""
    width=len(rows[0])
    side=len(rows)*width
    start=len(verts)
    for offset in (V((0,0,0)),V(delta)):
        verts.extend(V(p)+offset for row in rows for p in row)
    for j in range(len(rows)-1):
        for i in range(width-1):
            a=start+j*width+i
            cell=(a,a+1,a+1+width,a+width)
            c=tint(i,j)
            face(c,*cell)
            face(c,*(k+side for k in reversed(cell)))
            for boundary,k,l in zip((j==0,i==width-2,j==len(rows)-2,i==0),
                                    cell,cell[1:]+cell[:1]):
                if boundary:
                    face(c,k,k+side,l+side,l)


def front(c, y, points, depth=.035):
    panel(c, [(x, y, z) for x, z in points], (0, depth, 0))


def material(hex_rgb):
    if hex_rgb not in materials:
        mat = bpy.data.materials.new(hex_rgb)
        if mat.node_tree is None:
            mat.use_nodes = True
        shader = next(n for n in mat.node_tree.nodes if n.type == "BSDF_PRINCIPLED")
        rgb = [(b/255)**2.2 for b in bytes.fromhex(hex_rgb)]
        shader.inputs["Base Color"].default_value = (*rgb, 1)
        shader.inputs["Roughness"].default_value = .38 if hex_rgb in (silver,steel,gold,shine) else .72
        materials[hex_rgb] = mat
    return materials[hex_rgb]


def cavities(objects):
    """Bake short-range occlusion. Distant limbs should cast moving shadows only."""
    vertices, triangles = [], []
    for mesh, pivot in objects:
        base = len(vertices)
        vertices.extend(v.co+pivot for v in mesh.vertices)
        triangles.extend(tuple(base+i for i in f.vertices) for f in mesh.polygons)
    tree = BVHTree.FromPolygons(vertices, triangles, all_triangles=True)
    rays = []
    for i in range(13):
        r = ((i+.5)/13)**.5
        rays.append((cos(i*2.39996)*r, sin(i*2.39996)*r, (1-r*r)**.5))
    for mesh, pivot in objects:
        attr = mesh.color_attributes.active_color
        painted = attr is not None
        if not painted:
            attr = mesh.color_attributes.new(name="Paint", type="FLOAT_COLOR", domain="POINT")
        shade = []
        for v in mesh.vertices:
            n = v.normal
            u = n.orthogonal().normalized()
            w = n.cross(u)
            start = v.co + pivot + n*.001
            occ = 0.
            for x,y,z in rays:
                d = tree.ray_cast(start,u*x+w*y+n*z,.104)[3]
                if d is not None:
                    occ += (.104-d)/(.104+1.54*d)
            shade.append(occ/len(rays))
        total, count = [0.]*len(shade), [0]*len(shade)
        for e in mesh.edges:
            a,b = e.vertices
            total[a] += shade[b]
            total[b] += shade[a]
            count[a] += 1
            count[b] += 1
        for i,v in enumerate(attr.data):
            t = .74*shade[i] + .26*total[i]/max(1,count[i])
            r,g,b,_ = v.color if painted else (1,1,1,1)
            v.color = (r*(1-.63*t),g*(1-.69*t),b*(1-.61*t),1)


def save(name, paint=None):
    objects = []
    if any(p in parts for p in ("head","leg_r1")):
        floor=min(p.z for _,points,_,_ in parts.values() for p in points)
        # Preserve animated rest heights when the lowest point is a curved tip or coil.
        rest=0
        if "leg_r1" in parts:
            rest=.00438176
        elif name in ("ghost","thief"):
            rest=.00494215
        elif name in ("serpent","adder"):
            rest=-.07079441
        for key,(pivot,points,_,_) in parts.items():
            if key!="body":
                pivot.z-=rest
            for p in points:
                p.z-=floor
    for key, (pivot, points, polygons, palette) in parts.items():
        mesh = bpy.data.meshes.new(name+"_"+key)
        mesh.from_pydata([p-pivot for p in points], [], polygons)
        swatches = list(dict.fromkeys(palette))
        for c in swatches:
            mesh.materials.append(material(c))
        for f, c in zip(mesh.polygons, palette):
            f.material_index = swatches.index(c)
        bm = bmesh.new()
        bm.from_mesh(mesh)
        bmesh.ops.recalc_face_normals(bm, faces=bm.faces[:])
        for f in bm.faces:
            f.smooth=True
        for e in bm.edges:
            e.smooth=e.calc_face_angle(0)<1.13
        bmesh.ops.triangulate(bm, faces=bm.faces[:])
        bm.to_mesh(mesh)
        bm.free()
        mesh.update()
        if paint:
            paint(key, mesh)
        obj = bpy.data.objects.new(key, mesh)
        scene.collection.objects.link(obj)
        obj.location = pivot
        objects.append((mesh, pivot))
    cavities(objects)
    bpy.ops.export_scene.gltf(filepath=str(OUT / (name+".glb")), export_yup=True,
                              export_vertex_color="ACTIVE",
                              export_animations=False, export_texcoords=False)
    models[name] = objects
    for obj in list(scene.objects):
        bpy.data.objects.remove(obj, do_unlink=True)
    parts.clear()


def eyes(y, z, x, w, color=ink, slope=.4):
    for s, _ in sides:
        sweep(color,*[((s*(x+u*w),y+w*v,z+w*(u*slope*.68-.24)),r*w)
                      for u,v,r in ((-.99,.04,.048),(-.48,.07,.49),(.21,.17,.591),
                                    (.69,.24,.418),(1.14,.32,.017))],n=6)


def lock(c, a, b, d, r, n=6):
    sweep(c,(a,.66*r),(V(a).lerp(V(b),.64),r),(b,.892*r),
          (V(b).lerp(V(d),.48),.61*r),(d,.046*r),n=n)


def arc(c, a, b, d, r):
    sweep(c,(a,.34*r),(b,r),(d,.26*r),n=5)


def iris(s, x, y, z, r, c, slit=False):
    gem(c,(s*x,y,z),r,.57*r,1.15*r,6)
    gem(ink,(s*x,y-.43*r,z),r*(.22 if slit else .66),.32*r,.94*r,6)
    gem(ivory,(s*x-.28*r,y-.742*r,z+.48*r),.278*r,n=5)


def mantle(w, z, length, c=red, lining=wine):
    part("cape", (0,.16,z))
    def fold(i,t):
        x=i/20
        pleat=.5*cos(pi*(5*x+.24*t*sin(x*4)))*(.027+.075*sin(pi*t)+.049*t)
        y=.176+t*(1.19-.3*t)-x*x*(.076+.132*t)+pleat
        drop=length*t+.107*abs(x)*(1-t)-t**3*(.154*x*x+.019*sin(13*x))
        return V((w*(x*(.91+.51*t)+.124*t*t),y,z-drop))
    rows=[i*.09 for i in range(11)]+[.953,1]
    fabric([[fold(i,t) for i in range(-20,21)] for t in rows],
           lambda i,j: lining if i in (0,1,38,39) or j==11 else c,(0,-.024,0))
    part()
    shape(lining,(z-.191,w*1.08,.345,.044),(z-.128,w*1.14,.36,.038))
    shape(c,(z-.164,w*1.15,.373,.04),(z-.092,w*1.094,.36,.029),
          (z-.01,w*.75,.29),(z+.04,w*.51,.21))
    rim(gold,(-.13,-.276,z-.108),(-.13,-.368,z-.108),.098)
    gem(shine,(-.13,-.363,z-.108),.053,.032,.053,6)
    for s,_ in sides:
        arc(c,(s*w,.021,z-.064),(s*w*.65,-.243,z-.073),(-.09,-.324,z-.136),.053)
        arc(lining,(s*w,.026,z-.092),(s*w*.65,-.25,z-.112),(-.09,-.333,z-.162),.019)


def belt(z, w, d, color=hide):
    shape(color,(z-.069,w*.95,d*.95),(z-.054,w,d),(z+.054,w,d),(z+.069,w*.95,d*.95))
    front(gold,-d-.034,[(-.103,z-.052),(-.08,z-.078),(.083,z-.078),(.103,z-.05),
                        (.103,z+.051),(.08,z+.078),(-.083,z+.078),(-.103,z+.05)],.088)
    front(brown,-d-.039,[(-.066,z-.04),(.066,z-.04),(.066,z+.04),(-.066,z+.04)])
    rod(shine,(0,-d-.042,z),(.09,-d-.042,z),.012)
    for s,_ in sides:
        for t in (.47,.83,1.19):
            gem(gold,(s*w*sin(t),-d*cos(t),z),.016,n=5)


def fist(c,g,s,r):
    gem(c,g,.89*r,.856*r,.99*r)
    for i in range(4):
        z=.633-.435*i
        d=.966-.087*abs(i-1)
        def p(x,y,h):
            return V(g)+V((x*s,y,h+z))*r
        sweep(c,(p(.614,-.238,.047),.261*r),(p(.539,-.674*d,.005),.263*r),
              (p(.143,-d,0),.247*r),(p(-.27,-d,-.064),.217*r),
              (p(-.431,-.768*d,-.156),.131*r),n=5)
    sweep(c,(V(g)+V((-s*.345,.037,.49))*r,.483*r),
          (V(g)+V((-s*.759,-.285,.557))*r,.408*r),
          (V(g)+V((-s*.746,-.763,.235))*r,.326*r),
          (V(g)+V((-s*.576,-.94,.012))*r,.15*r),n=6)


def bottle(p, size=1):
    x,y,z=p
    gem("47ce62",p,.161*size,.161*size,.151*size,6)
    shape("98ef75",(z,.163*size,.163*size,y,x),(z+.145*size,.074*size,.074*size,y,x),
          (z+.211*size,.07*size,.07*size,y,x))
    rim(gold,(x,y,z+.153*size),(x,y,z+.218*size),.087*size)
    rod(tan,(x,y,z+.192*size),(x,y,z+.267*size),.054*size)
    gem(ivory,(x-.069*size,y-.121*size,z+.048*size),.031*size,.031*size,.057*size,5)
    for dz,r in ((-.098,.131),(.012,.164),(.148,.082)):
        rim(gold,(x,y,z+dz*size),(x,y,z+(dz+.013)*size),r*size)
    for a,b in circle(6):
        gem(sea,(x+a*.15*size,y+b*.15*size,z-.043*size),.025*size,n=6)
        gem(shine,(x+a*.079*size,y+b*.079*size,z+.18*size),.013*size,n=5)


def bow(p, u, v, size, magic):
    def point(x,y):
        return p+size*(x*u+y*v)
    for s,_ in sides:
        sweep(sea if magic else hide,(point(0,0),.047*size),(point(.171,.041),.062*size),
              (point(.347,.032),.051*size),(point(.479,-.051),.045*size),
              (point(.633,-.252),.034*size),(point(.732,-.332),.031*size),
              (point(.802,-.294),.008*size),n=6)
        rim(gold if magic else tan,point(.132,.031),point(.213,.04),.072*size,6)
        if magic:
            lock(mint,point(.37,.03),point(.509,.027),point(.646,.068),.057)
            arc(gold,point(.231,.038),point(.495,-.127),point(.71,-.311),.018)
            gem(shine,point(.495,-.127),.044,n=6)
        rim(gold if magic else tan,point(.675,-.28),point(.719,-.317),.042,6)
        u=-u
    rod(brown,point(-.138,0),point(.138,0),.054)


def leg(s, side, hip, knee, ankle, radius, thigh, shin, foot, hoof=False):
    def mirror(p):
        return (s*p[0],*p[1:])
    hip,knee,ankle=map(mirror,(hip,knee,ankle))
    part("leg_"+side,hip)
    if thigh==bone:
        for a,b in ((hip,knee),(knee,ankle)):
            profile(bone,a,b,(0,.062),(.16,.058),(.49,.033),(.84,.047),(1,.059))
            gem(bone,V(a).lerp(V(b),.929)+V((s*.041,0,0)),.042,n=6)
        rod(shadow,V(knee)+V((s*.062,0,0)),V(ankle)+V((s*.044,0,0)),.02)
    else:
        profile(thigh,hip,knee,(0,radius*1.11),(.36,radius*1.31),(.82,radius),(1,radius*.93))
        profile(shin,knee,ankle,(0,radius*.91),(.39,radius*1.04),(.87,radius*.688),(1,radius*.766))
        lock(shin,V(knee)+V((s*.46,0,0))*radius,
             V(knee).lerp(V(ankle),.44)+V((s*.696,.16,0))*radius,ankle,.45*radius)
    gem(thigh,V(knee)+V((0,-.22,0))*radius,radius*.904,radius*.896,radius)
    x,y,z=ankle
    r=max(radius,.098)
    shape(foot,(0,1.11*r,1.54*r,y-r*.6,x),(.29*r,1.25*r,1.72*r,y-r*.62,x),
          (.65*r,1.17*r,1.51*r,y-r*.63,x),(z+.31*r,.81*r,.82*r,y,x),n=8)
    if hoof:
        for d,_ in sides:
            lock(bone,(x+d*r*.49,y-r*1.32,r*.512),(x+d*r*.56,y-r*1.97,r*.47),
                 (x+d*r*.71,y-r*2.46,.015),r*.38)
    elif thigh in (bone,"666326") or r>.2:
        for i in range(4):
            q=(i-1.5)*.49
            p=V((x+s*r*q,y-r*(2.07-.42*q*q),.347*r))
            gem(foot,p,r*.282,r*.529,r*.322,6)
            gem(shadow if thigh==bone or r>.2 else bone,p+V((0,-.365,.129))*r,
                r*.166,r*.245,r*.121,5)


def grasp(c,g,s,r,nail):
    for i in range(4):
        x=s*(i-1.5)*.41
        def p(w,y,z):
            return g+V((w*x,y,z+.43*x*x))*r
        sweep(c,(p(.84,-.29,.017),.31*r),(p(1.17,-.786,-.122),.278*r),
              (p(1.365,-1.142,-.609),.219*r),(p(1.25,-1.218,-1.081),.152*r),n=6)
        lock(nail,p(1.32,-1.189,-.838),p(1.31,-1.318,-1.119),p(1.142,-1.068,-1.573),.162*r)
    lock(c,g,g+V((-s*.927,-.537,.084))*r,g+V((-s*.931,-1.151,-.636))*r,.42*r)


def limb(s,side,a,b,g,r,c,cuff=None,open_hand=False):
    a,b,g=[V((s*p[0],*p[1:])) for p in (a,b,g)]
    part("arm_"+side,a)
    if c==bone:
        for start,end in ((a,b),(b,g)):
            profile(c,start,end,(0,.059),(.193,.044),(.59,.031),(.917,.047),(1,.053))
        rod(shadow,b+V((s*.049,0,0)),g+V((s*.053,0,0)),.016)
    else:
        profile(c,a,b,(0,r*.923),(.31,r*1.062),(.69,r*.979),(1,r*.731))
        profile(c,b,g,(0,r*.763),(.32,r*.921),(.79,r*.647),(1,r*.605))
        lock(c,a,a.lerp(b,.527)+V((s*.35,-.485,0))*r,b,.551*r)
        lock(c,b,b.lerp(g,.451)+V((s*.56,.028,0))*r,g,.427*r)
    gem(c,b,r*.804)
    if cuff:
        profile(cuff,b,g,(.29,r*.941),(.37,r*1.046),(.74,r*.898),(.86,r*.764))
        for t,k in ((.39,1.081),(.751,.938)):
            rim(tan if cuff==hide else iron,b.lerp(g,t-.051),b.lerp(g,t+.061),r*k,6)
    if open_hand:
        gem(c,g,r*.92,r*.85,r*.741)
    else:
        fist(c,g,s,r)
    return g


