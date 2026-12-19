"""Run with blender -t 3 -b --factory-startup -P tools/village.py [-- preview]."""

import sys
from contextlib import contextmanager
from math import cos, sin, pi, tau, sqrt
from pathlib import Path

import bpy
from mathutils import Matrix, Vector, Euler

out = Path(__file__).resolve().parents[1] / "assets" / "village"
out.mkdir(parents=True, exist_ok=True)
bpy.ops.wm.read_factory_settings(use_empty=True)
scene = bpy.context.scene

stone, pale, shade, plaster = "d9c5ae", "f2ddbb", "a69284", "ffe6bd"
wood, oak, pine, dark = "683c2a", "90512c", "bc7841", "41272a"
slate, blue, edge, navy = "425779", "506995", "617fa9", "293951"
slates = (slate,blue,"526b92","47618a","526b90","4d6488")
stones = (stone,"cfb9a3","d4c0ac","e4d0b3","d8c1a7","d6c0a8")
greens = ("497343","658f41","84a945","9fb842")
gold, sun, brass = "f9ae32", "ffdf70", "bc6f24"
red, wine, linen, black = "db392c", "922b2c", "fff0cb", "261f2a"
iron, steel, white = "3d414c", "8393a3", "e8eded"
jade, mint = "13aeab", "7effdd"
materials = {}
kit = {}
transform = Matrix.Identity(4)
parts = {}


def material(color):
    if color not in materials:
        mat = bpy.data.materials.new(color)
        if bpy.app.version < (5, 0, 0):
            mat.use_nodes = True
        rgb = [int(color[k:k+2], 16) / 255 for k in (0, 2, 4)]
        rgba = [((v + .055) / 1.055) ** 2.4 for v in rgb] + [1]
        shader = next(n for n in mat.node_tree.nodes if n.type == 'BSDF_PRINCIPLED')
        shader.inputs["Base Color"].default_value = rgba
        metal = color in (gold,brass,sun,iron,steel)
        shader.inputs["Roughness"].default_value = .38 if metal else .82
        shader.inputs["Metallic"].default_value = .26 if metal else 0
        materials[color] = mat
    return materials[color]


@contextmanager
def at(x=0, y=0, z=0, rx=0, ry=0, rz=0, scale=1):
    global transform
    old = transform
    transform = old @ Matrix.Translation((x, y, z)) @ Euler((rx, ry, rz)).to_matrix().to_4x4() @ Matrix.Scale(scale, 4)
    yield
    transform = old


def part(name="body", origin=(0, 0, 0)):
    global verts, faces, colors
    verts, faces, colors = [], [], []
    parts[name] = verts, faces, colors, Vector(origin)


def save(name):
    objects = []
    bounds = []
    for key, (vs, fs, cs, pivot) in parts.items():
        mesh = bpy.data.meshes.new(key)
        mesh.from_pydata([v - pivot for v in vs], [], fs)
        palette = list(dict.fromkeys(cs))
        for color in palette:
            mesh.materials.append(material(color))
        mesh.polygons.foreach_set("material_index", [palette.index(c) for c in cs])
        assert not mesh.validate(), name
        mesh.polygons.foreach_set("use_smooth",[True]*len(fs))
        mesh.set_sharp_from_angle(angle=1.16)
        obj = bpy.data.objects.new(key if key != "body" else name, mesh)
        scene.collection.objects.link(obj)
        obj.location = pivot
        obj.select_set(True)
        bpy.context.view_layer.objects.active=obj
        modifier=obj.modifiers.new("Normals",'WEIGHTED_NORMAL')
        modifier.keep_sharp=True
        modifier.weight=23
        bpy.ops.object.modifier_apply(modifier=modifier.name)
        objects.append(obj)
        bounds.extend(vs)
    dims = [(min(axis), max(axis)) for axis in zip(*bounds)]
    print("Bounds", name, *(f"{lo:.3f}:{hi:.3f}" for lo, hi in dims))
    bpy.ops.export_scene.gltf(filepath=str(out / (name + ".glb")), use_selection=True,
                              export_yup=True, export_texcoords=False, export_animations=False)
    for obj in objects:
        obj.select_set(False)
        if name.startswith("castle") or obj.name!=name:
            obj.name = f"{name}:{obj.name}"
            obj.data.name = obj.name
    kit[name] = objects
    parts.clear()
    part()


def loft(rings, color, caps=True):
    n = len(rings[0])
    j = len(verts)
    for ring in rings:
        verts.extend(transform @ Vector(v) for v in ring)
    for k in range(len(rings) - 1):
        for i in range(n):
            a = j + k*n + i
            b = j + k*n + (i+1) % n
            faces.append((a, b, b+n, a+n))
            colors.append(color[k] if isinstance(color, list) else color)
    if caps:
        faces.extend([tuple(reversed(range(j, j+n))), tuple(range(len(verts)-n, len(verts)))])
        colors.extend((color[0], color[-1]) if isinstance(color, list) else (color, color))


def block(c, x, y, z, w, d, h):
    loft([[(x+i*w/2, y+j*d/2, z+k*h/2) for i, j in ((-1,-1),(1,-1),(1,1),(-1,1))]
          for k in (-1, 1)], c)


def box(c,x,y,z,w,d,h,b=.045):
    b=min(b,min(w,d,h)*.183)
    if min(w,d,h)<.155:
        if d<=min(w,h):
            with at(x,y,z,rx=pi/2):
                plank(c,w,h,d,b)
        elif w<h:
            with at(x,y,z,ry=pi/2):
                plank(c,h,d,w,b)
        else:
            with at(x,y,z):
                plank(c,w,d,h,b)
        return
    def ring(r,level,ch):
        a,f=w/2-r,d/2-r
        return [(x+u,y+v,z+level) for u,v in
                ((-a+ch,-f),(a-ch,-f),(a,-f+ch),(a,f-ch),
                 (a-ch,f),(-a+ch,f),(-a,f-ch),(-a,-f+ch))]
    loft([ring(b,-h/2,b*.4),ring(0,-h/2+b,b),ring(0,h/2-b,b),ring(b,h/2,b*.4)],c)


def plank(c,w,d,h,b):
    loft([[(i*(w/2-r),j*(d/2-r),z) for i,j in ((-1,-1),(1,-1),(1,1),(-1,1))]
          for z,r in [(-h/2,b),(-h/2+b,0),(h/2-b,0),(h/2,b)]],c)


def ashlar(c,x,y,z,w,d,h,b=.055):
    box(c,x,y,z,w,d,h,b)


def profile(c, x, y, rings, n=20, phase=0,caps=True):
    loft([[(x+r*cos(tau*i/n+phase), y+r*sin(tau*i/n+phase), z) for i in range(n)]
          for z, r in rings], c,caps)


def pole(c, x, y, z, r, h, n=14):
    profile(c, x, y, [(z, r), (z+h, r)], n)


def panel(c, y, d, points):
    # Counterclockwise outlines in the facade plane.
    if sum(a*t-b*s for (a,b),(s,t) in zip(points,points[1:]+points[:1]))<0:
        points=points[::-1]
    loft([[(x, v, z) for x, z in points] for v in (y+d/2, y-d/2)], c)


def oval(c,x,y,z,w,d,h,n=10,m=6):
    loft([[(x+w*cos(a)*cos(i*tau/n), y+d*cos(a)*sin(i*tau/n), z+h*sin(a))
            for i in range(n)] for a in [(j/m-.5)*3.03 for j in range(m+1)]],c)


def loop(c,x,y,z,r,b,n=18):
    profile(c,x,y,[(z+b*sin(i*tau/6),r+b*cos(i*tau/6)) for i in range(7)],n,caps=False)


def nail(x,y,z,r=.035,c=brass):
    with at(x,y,z,rx=pi/2):
        profile(c,0,0,[(-.012,r),(.008,r),(.021,r*.68)],8)


def flora(x,y,z,s,seed):
    with at(x,y,z,rz=seed,scale=s):
        for i in range(8):
            with at(rz=i*2.4):
                loft([[(u+a,v,h+dz) for a,v,dz in ((0,-r,0),(.05*r,0,-r*.61),(0,r,0),(-.2*r,0,r*.32))]
                      for u,r,h in [(.01,.03,.042),(.19,.115,.134),
                                    (.293,.092,.193+.061*sin(i+seed)),(.412,.004,.171+.123*sin(i+seed))]],greens[i%4])
        for i in range(4):
            with at(rz=i*2.094):
                a,h=(.0,.339) if i==3 else (.156,.267+.056*sin(i))
                flower=[red,"ea7451",gold,linen][(i+seed)%4]
                profile([greens[i%4],flower,flower,sun],a,0,
                        [(.073,.028),(h-.086,.046),(h-.033,.086),(h+.013,.078),(h+.027,.028)],8)


def vine(x,y,z,s,n):
    with at(x,y,z,scale=s):
        for i in range(n):
            with at(.076*sin(i*4),-.037*cos(i),-.155*i,ry=(-1)**i*.513):
                oval(greens[(i*3+n)%4],0,0,0,.125,.059,.171,7,4)
                panel(greens[-1],-.062,.019,[(0,-.125),(.011,.068),(-.017,.061)])


def grain(x,y,z,w,h,c):
    for i in range(4):
        u=x+w*.338*sin(i*1.626+z*3+x*12)
        v=z+h*.21*cos(i*2+z+x*9)
        panel(c,y,.003,[(u,v-h*.241),(u+w*.033,v),(u+.003,v+h*.282),(u-w*.032,v-.064*h)])


def beam(c, a, b, w, d=None):
    global transform
    old = transform
    v = Vector(b)-Vector(a)
    transform = old @ Matrix.Translation((Vector(a)+Vector(b))/2) @ v.to_track_quat('Z','Y').to_matrix().to_4x4()
    box(c, 0,0,0, w,d or w,v.length)
    transform = old


def finial(x, y, z, r):
    with at(x,y,z,scale=r):
        profile([brass,gold,brass,gold,gold,sun],0,0,[(0,.53),(.33,.56),(.49,.89),
                (.69,.77),(.98,.92),(1.39,.61),(2.45,.035)],12)


def bell(x,y,z,r):
    with at(x,y,z,scale=r):
        profile(["7e4123",brass,brass,gold,sun,gold,brass,gold,gold,gold,gold,sun,gold,brass,gold],
                0,0,[(-.49,.49),(-1.19,.65),(-1.49,.89),(-1.5,.99),(-1.46,1.026),
                     (-1.37,1.024),(-1.315,.91),(-1.24,.844),(-1.11,.754),(-.95,.691),
                     (-.5,.627),(-.36,.601),(-.241,.525),(-.143,.358),(-.122,.216),(0,.216)],24)
        for z,r in [(-1.207,.836),(-.55,.644),(-.421,.636)]:
            loop(sun,0,0,z,r,.032)
        pole(brass,0,0,-1.77,.08,1.35)
        oval(gold,0,0,-1.693,.204,.204,.224)
        for i in range(10):
            with at(rz=i*tau/10):
                panel(sun,-.688,.054,[(0,-1.045),(.083,-.868),(0,-.67),(-.083,-.868)])


def arc(y, z, r, width, depth, count=9):
    for i in range(count):
        key = i == count//2
        a,b = pi*i/count+.004, pi*(i+1)/count-.004
        inner,outer = (r-.05,r+width+.07) if key else (r,r+width)
        d=depth+(.07 if key else 0)
        def wedge(offset,bev):
            return [(cos(t)*s,y+offset,z+sin(t)*s) for s,angles in
                    ((inner+bev,(b,(a+b)/2,a)),(outer-bev,(a,(a+b)/2,b)))
                    for t in angles]
        bevel=min(.026,width*.121)
        loft([wedge(d/2,0),wedge(-d/2+bevel,0),wedge(-d/2,bevel)],
             pale if key else [stone,stone,pale][i%3])


def pennant(x,y,z,scale=1):
    with at(x,y,z,scale=scale):
        pole(wood,0,0,0,.067,2.95)
        pole(brass,0,0,0,.11,.34)
        finial(0,0,2.93,.12)
        def fold(t,f):
            return (1.61*t,.152*sin(7*t+f*.5)+.046*sin(13*t),
                    2.48+.146*t-.09*sin(6*t)+(f-.5)*.862*(1-t**2.1*.96))
        for a,b,c in [(0,.064,gold),(.064,.936,red),(.936,1,gold)]:
            loft([[(u,v+s*.018,h) for f,s in ((a,-1),(a,1),(b,1),(b,-1))
                   for u,v,h in [fold(i/22,f)]] for i in range(23)], c)
        for h in (2.087,2.862):
            pole(gold,0,0,h,.088,.069)


part()
pennant(0,0,0)
save("banner")

for z,r,h,c in [(0,.8,.18,shade),(.18,.77,.15,stone),(.33,.68,.09,pale)]:
    profile(c,0,0,[(z,r-.025),(z+.029,r),(z+h-.024,r),(z+h,r-.031)],24)
for s in (-1,1):
    x = s*.685
    for z,w,h,c in [(0,.49,.58,stone),(.58,.4,.1,pale),(.68,.28,1.33,stone),(1.94,.42,.18,pale)]:
        box(c,x,0,z+h/2,w,w,h)
    box(brass,s*.94,0,2.01,.32,.1,.1)
    with at(s*.935,.01,1,scale=.28):
        panel(red,0,.14,[(-.54,-.6),(0,0),(.54,-.6),(.54,3.6),(-.54,3.6)])
        panel(gold,-.09,.06,[(-.34,1.83),(0,1.215),(.34,1.83),(0,2.49)])
    profile([shade,pale,stone,pale,brass],x,0,[(.68,.225),(.78,.223),(.86,.176),
            (1.776,.163),(1.86,.207),(1.96,.207)],12)
    flora(.636*s,-.324,.141,.89,1+s)
    loop(gold,x,0,1.84,.191,.025)
loop(gold,0,0,.414,.555,.022,24)
arc(0,2.1,.55,.28,.36)
box(wood,0,0,2.4,1.1,.17,.14)
finial(0,0,2.96,.16)
part("bell",(0,0,2.4))
bell(0,0,2.4,.48)
save("shrine")

for z,r,h,c in [(0,.89,.22,shade),(.22,.81,.12,stone),(.34,.66,.19,navy),(.53,.63,.07,gold)]:
    profile(c,0,0,[(z,r-.034),(z+.035,r),(z+h-.028,r),(z+h,r-.027)],18)
profile([slate,navy,slate,navy,brass],0,0,[(.6,.56),(.86,.44),(1.05,.378),(1.76,.313),(2.06,.34),(2.29,.47)],18)
pole(gold,0,0,2.26,.48,.09,6)
profile(["087876",jade,mint],0,0,[(2.33,.055),(2.75,.36),(2.946,.354),(3.54,.012)],6)
loop(mint,0,0,2.345,.377,.023)
for s in (-1,1):
    flora(.623*s,.063,.184,.673,3+s)
for i in range(6):
    with at(rz=i*pi/3):
        panel(jade,-.359,.064,[(0,1.04),(.11,1.51),(0,1.96),(-.11,1.51)])
        profile([stone,gold,pale],0,-.43,[(1.92,.1),(2.23,.135),(2.317,.132),(2.62,.01)],8)
        profile([brass,slate,gold],0,-.345,[(.58,.116),(.823,.115),(1.023,.063),(1.222,.008)],8)
save("ward")

for opened in (False,True):
    box(navy,0,0,.35,1.35,.821,.59)
    for i in range(3):
        box([slate,blue,slate][i],0,0,.164+.173*i,1.36,.849,.169)
    box(black,0,0,.65,1.21,.72,.03)
    for s in (-1,1):
        box(gold,0,s*.412,.625,1.42,.09,.134)
        box(gold,s*.66,0,.625,.115,.734,.134)
        for t in (-1,1):
            box(brass,s*.609,t*.36,.08,.233,.23,.16)
            box(gold,s*.609,t*.36,.345,.166,.167,.49)
            for h in (.193,.473,.617):
                nail(s*.609,t*.454,h,.042,sun)
        box(brass,s*.339,0,.345,.084,.882,.448)
    box(gold,0,-.47,.551,.226,.077,.274)
    panel(black,-.522,.022,[(-.047,.459),(.047,.459),(.018,.544),(.049,.586),(0,.64),(-.049,.586),(-.018,.544)])
    hinge=Vector((0,.42*.73-.013,.695))
    if not opened:
        part("lid",hinge)
    start=len(verts)
    with at(0,.42,.695):
        with at(0,-.42,0,rz=pi/2):
            pts = [(.42*cos(i*pi/20),.42*sin(i*pi/20)) for i in range(21)]
            panel(blue,0,1.36,pts)
            for s in (-1,1):
                panel(gold,s*.61,.173,[(a*1.09,b*1.09) for a,b in pts])
                panel(brass,s*.339,.086,[(a*1.045,b*1.045) for a,b in pts])
                panel(slate,s*.696,.018,[(a*.851,b*.851) for a,b in pts])
                for i in range(7):
                    with at(y=s*.61,ry=(i-3)*pi/7):
                        oval(sun,0,0,.458,.038,.038,.022,7,3)
            box(navy,0,0,-.007,.713,1.05,.016)
        with at(0,-.839,.118,ry=pi/4):
            box(gold,0,0,0,.197,.067,.197)
            box(jade,0,-.039,0,.118,.035,.118)
    for vs,_,_,_ in parts.values():
        for v in vs:
            v.y = v.y*.73-.013
    if opened:
        rotation=Matrix.Rotation(-1.14,3,'X')
        for v in verts[start:]:
            v.xyz=hinge+rotation@(v-hinge)
    save("open" if opened else "chest")

clay, terra, warm = "b34633","d45737","f08052"
urn = [(0,.249),(.04,.282),(.08,.277),(.172,.368),(.255,.402),(.29,.414),
       (.417,.418),(.45,.411),(.532,.371),(.611,.269),(.651,.251),(.686,.292),
       (.728,.305),(.758,.277),(.758,.224),(.69,.197),(.529,.29),(.28,.32),(.09,.187)]
glaze = [clay,warm,clay,terra,warm,linen,warm,terra,terra,clay,warm,terra,warm,terra,clay,wine,wine,dark]
profile(glaze,0,0,urn,28)
for i in range(14):
    with at(rz=i*tau/14):
        panel(clay,-.417,.012,[(0,.296),(.064,.355),(0,.411),(-.064,.355)])
for s in (-1,1):
    with at(.337*s,0,.546,rx=pi/2):
        loop(clay,0,0,0,.101,.027,14)
save("pot")
pole(wine,0,0,0,.259,.046,26)
for i,steps in enumerate((6,8,9,7,6,5,8,7,5,4,2,3,4,2,5,7)):
    def shard(j):
        z,r=urn[j]
        a=i*pi/8+.013+.023*sin(j*4)
        b=a+pi/8-.014
        return [(cos(t)*s,sin(t)*s,z+(.024*cos(18*t+i*5) if j==steps else 0)) for t,s in
                [(a,r-.045),(a,r),((a+b)/2,r),(b,r),(b,r-.045)]]
    loft([shard(j) for j in range(steps+1)],glaze)
    if steps>=6:
        with at(rz=(i+.5)*pi/8+pi/2):
            panel(clay,-.417,.012,[(0,.296),(.053,.355),(0,.402),(-.053,.355)])
for x,y,a in [(-.179,-.35,.7),(.304,-.246,-.26),(.04,-.241,.36),(-.361,-.239,.45)]:
    with at(x,y,.065,rx=pi*.517,rz=a):
        panel(terra,0,.047,[(-.117,-.053),(-.054,-.139),(.082,-.104),(.113,.052),(0,.117)])
        panel(linen,-.025,.011,[(-.082,.003),(.113,.052),(0,.117)])
for v in verts:
    v.xy *= .886
save("broken")

for x,y,n in [(0,0,4),(.189,.083,2),(-.184,.034,1),(.059,-.176,1),(-.238,-.162,1)]:
    for j in range(n):
        z = j*.049
        profile([brass,gold,sun,gold],x,y,[(z,.097),(z+.015,.11),(z+.04,.11),(z+.049,.093),(z+.05,.078)],18)
    with at(x,y,n*.049,rz=x*8+.736):
        box(sun,0,0,.003,.083,.083,.012)
save("coin")
for c,levels in [(pine,[(0,.17),(.025,.244),(.125,.289),(.25,.278),(.337,.234),(.428,.123)]),
                 (oak,[(.412,.126),(.476,.124),(.554,.133),(.627,.192),(.622,.138),(.499,.078)])]:
    loft([[(r*cos(t)*(1+.099*sin(7*t)),r*sin(t)*(1+.099*sin(7*t)),z+(z-.43)*.072*sin(9*t) if z>.43 and r>.1 else z)
           for t in (i*tau/42 for i in range(42))] for z,r in levels],c)
for z in (.429,.464,.499):
    loop(gold,0,0,z,.133,.022)
bell(0,-.15,.471,.094)
save("sack")


def crate():
    block(dark,0,0,.47,.834,.834,.87)
    for i in range(5):
        box([oak,"a86133",oak,"8c4926",wood][i],(i-2)*.168,0,.892,.164,.834,.069)
    for i in range(4):
        with at(rz=i*pi/2):
            for k in range(5):
                box([oak,"a86133",oak,"8c4926",oak][k],(k-2)*.162,-.407,.471,.161,.062,.756)
                grain((k-2)*.162,-.44,.453,.161,.584,wood)
            for z in (.07,.88):
                box(pine,0,-.442,z,.994 if i%2 else .772,.11,.14)
                for s in (-1,1):
                    nail(s*.318,-.499,z,.028,iron)
            box(pine,-.433,-.433,.48,.118,.118,.68)
            beam(wood,(-.381,-.442,.127),(.381,-.442,.822),.094)
    beam(wood,(-.41,-.41,.928),(.41,.41,.928),.12,.067)


crate()
save("crate")


def barrel():
    for i in range(16):
        a,b=i*pi/8+.004,(i+1)*pi/8-.004
        loft([[(q*cos(t),q*sin(t),z) for t,q in [(a,r-.043),(a,r),((a+b)/2,r+.004),(b,r),(b,r-.043)]]
              for z,r in [(0,.344),(.18,.386),(.37,.411),(.55,.419),(.77,.408),(.96,.379),(1.1,.346)]],
             [oak,"9f5d34","884525",oak,"a05b32"][i%5])
    for z,r in [(.09,.387),(.506,.438),(.933,.388)]:
        profile([steel,iron,steel],0,0,[(z,r-.009),(z+.011,r),(z+.083,r),(z+.093,r-.01)],28)
        for i in range(6):
            with at(rz=i*pi/3):
                nail(0,-r,z+.046,.023,steel)
    pole(pine,0,0,1.045,.319,.059,24)
    for i in (-2,-1,0,1,2):
        block(wood,i*.109,0,1.104,.009,2*sqrt(.092-i*i*.012),.003)
    pole(wood,.159,0,1.116,.048,.02)


barrel()
save("barrel")
for x in (-1.39,0,1.39):
    with at(x,0,ry=.027*sin(x*2)):
        box(wood,0,0,.55,.206,.196,1.1)
        box(pine,0,0,1.1,.216,.21,.061)
        box(iron,0,0,1.004,.217,.211,.055)
        for z in (.34,.817):
            nail(0,-.168,z,.039,iron)
for z in (.34,.817):
    with at(z=z,ry=.016*sin(8*z)):
        box(oak,0,-.093,0,3,.143,.183)
        for i in range(5):
            panel(wood,-.165,.004,[(i*.555-1.31,.04),(i*.555-.91,.025),(i*.555-1.267,.016)])
for i in range(2):
    flora(1.248-i*.312,-.041,.032,.513,i)
save("fence")

for i in range(5):
    box(oak if i%2 else pine, (i-2)*.26, .53,.521,.252,1.9,.14)
box(wood,0,.54,.473,1.83,.154,.174)
for s in (-1,1):
    box(wood,s*.531,0,.438,.14,3,.158)
    for j in range(2):
        box(pine,s*.615,.54,.721+.243*j,.118,1.9,.214)
        if s==1:
            box(oak,0,1.415,.721+.243*j,1.15,.12,.215)
    for y in (-.36,1.37):
        box(wood,s*.645,y,.853,.15,.15,.61)
        for h in (.72,.964):
            with at(s*.721,y,h,rz=s*pi/2):
                nail(0,0,0,.034,iron)
    with at(s*.801,.54,.484,ry=pi/2):
        for i in range(3):
            with at(rz=i*pi/3):
                box(oak,0,0,0,.863,.082,.105)
        profile([wood,oak,brass,gold],0,0,[(-.16,.136),(.09,.137),(.125,.116),(.153,.115),(.177,.078)])
        profile([wood,iron,wood,oak],0,0,[(-.08,.398),(-.08,.472),(.08,.472),(.08,.398),(-.08,.398)],32,caps=False)
with at(-.218,.917,.592,scale=.76):
    barrel()
with at(.185,.188,.592,scale=.632):
    crate()
save("cart")


def lantern(x,y,z):
    with at(x,y,z):
        profile([gold,sun,"fff5aa",sun,gold],0,0,[(-.24,.124),(-.182,.167),(-.081,.176),(.082,.176),(.183,.167),(.24,.124)])
        for s in (-1,1):
            box(iron,0,0,s*.231,.395,.395,.077)
            for t in (-1,1):
                box(iron,.157*s,.157*t,0,.032,.032,.43)
        profile(iron,0,0,[(.26,.293),(.431,.071)],4,pi/4)
        pole(brass,0,0,.403,.065,.119)
        for z in (-.163,.163):
            loop(gold,0,0,z,.175,.012)
        with at(z=.534,rx=pi/2):
            loop(gold,0,0,0,.089,.017,12)


box(shade,0,0,.16,.451,.451,.32)
box(wood,0,0,1.515,.192,.192,2.54)
box(oak,.26,0,2.561,1.131,.18,.157)
beam(wood,(0,0,2.09),(.421,0,2.53),.13)
for h in (.338,.485,2.393,2.681):
    box(brass,0,0,h,.233,.226,.067)
flora(-.108,-.108,.263,.519,2)
flora(.183,.112,.018,.547,0)
lantern(.63,0,1.991)
finial(0,0,2.75,.135)
save("lamp")


def shield(c,x,y,z,r):
    with at(x,y,z,scale=r):
        points = [(-.86,-.35),(0,-1.14),(.86,-.35),(.96,.827),(0,1.13),(-.96,.827)]
        panel(gold,0,.19,points)
        panel(c,-.112,.1,[(u*.84,v*.84) for u,v in points])
        for u,v in points:
            nail(u*.82,-.173,v*.82,.064,sun)


def canopy(w,d,h,n,c1,c2):
    for i in range(n):
        c = c1 if i%2==0 else c2
        with at(x=w*((i+.5)/n-.5),rz=pi/2):
            b=w/n
            for j in range(3):
                def hem(t,a):
                    return (t*d,b*(a/3-.5),h*t-.165*sin(pi*t)+.054*sin(pi*a/3))
                loft([[(x,y,z+dz) for k,dz in [(j,0),(j,.041),(j+1,.041),(j+1,0)]
                       for x,y,z in [hem(l/7,k)]] for l in range(8)][::-1],c)
            with at(rz=-pi/2):
                def scallop(r):
                    return [(r*cos(t),-.158-r*sin(t)) for t in (pi*k/10 for k in range(11))]
                panel(c,0,.051,scallop(b*.5)+[(-b/2,.043),(0,.083),(b/2,.043)])
                panel(brass,-.028,.008,scallop(b*.495)+scallop(b*.437)[::-1])


def stall():
    for x in (-1.603,1.603):
        for y,h in [(-.513,2.696),(1.077,3.416)]:
            box(wood,x,y,h/2,.175,.186,h)
            for z in (.17,h-.147):
                box(oak,x,y,z,.211,.22,.183)
            box(gold,x,y,h,.21,.206,.084)
        beam(oak,(x,-.635,2.549),(x,.31,2.752),.11)
        beam(oak,(x,.31,2.752),(x,1.129,3.225),.11)
        beam(wood,(x,.239,2.747),(x,1.09,2.03),.164)
        grain(x,-.609,1.327,.166,2.33,"532d24")
    for i in range(12):
        box(wood if i%3 else dark,(i-5.5)*.267,1.1,1.13,.266,.175,2.26)
    for z in (.915,1.66,2.43):
        box(pine,0,.904,z,3.078,.418,.094)
    for x in (-1.067,1.067):
        for z in (1.24,1.987):
            box(oak,x,.837,z,.774,.467,.546)
            for dz in (-.195,.195):
                box(pine,x,.601,z+dz,.807,.074,.076)
            beam(wood,(x-.337,.602,z-.186),(x+.337,.602,z+.186),.076)
        for i in range(4):
            a=x*.362+.107*i
            box([red,wood,"256664",oak][i],a,.823,1.918,.103,.318,.389+.072*cos(i))
            for z in (1.802,1.988):
                block(gold,a,.662,z,.095,.011,.019)
    with at(0,-.644,2.625):
        canopy(3.51,1.848,.753,9,gold,linen)
    box(wood,0,-.817,.399,2.97,.689,.798)
    for i in range(7):
        box(oak,(i-3)*.414,-1.17,.39,.399,.07,.701)
        grain((i-3)*.414,-1.207,.364,.33,.624,"80482b")
    box(pine,0,-.851,.81,3.097,.803,.144)
    box(brass,0,-1.235,.674,2.989,.076,.073)
    for s in (-1,1):
        flora(s*1.496,-.877,.02,.824,1+s)
        for z in (.112,.681):
            box(brass,s*1.406,-1.19,z,.212,.088,.136)
            nail(s*1.408,-1.238,z,.036,gold)
    for i in range(7):
        nail((i-3)*.414,-1.261,.679,.029,sun)
    panel("256664",-1.249,.047,[(-.363,.338),(0,.137),(.363,.338),(.363,.88),(-.363,.88)])
    bell(0,-1.284,.696,.197)
    box(oak,-.973,-.811,.951,.912,.614,.137)
    for x,y,c in [(-1.19,-.72,red),(-.918,-.72,"3f98cf"),(-.704,-.923,"8d44be"),(-1.045,-.996,red)]:
        profile([c,c,c,c,c,white,gold,oak],x,y,[(1.015,.077),(1.064,.116),(1.134,.133),(1.218,.109),
                (1.266,.052),(1.303,.045),(1.334,.065),(1.362,.062),(1.414,.046)],14)
        oval(white,x-.048,y-.114,1.171,.019,.014,.034,6,4)
    with at(.146,-.98,.934,rz=.316):
        box(wood,.33,0,0,.313,.084,.085)
        box(gold,.22,0,0,.068,.383,.092)
        panel(white,0,.12,[(-.583,-.006),(-.439,-.052),(.206,-.052),(.206,.043),(-.439,.043)])
        for i in range(4):
            box(brass,.287+.051*i,0,0,.014,.091,.09)
        oval(gold,.513,0,0,.056,.053,.055)
        panel(steel,-.063,.013,[(-.487,0),(.182,-.036),(.182,0)])
    with at(1.048,-.809,1.317,rx=-.395,rz=.21):
        shield(blue,0,0,0,.413)
        with at(ry=.785):
            box(gold,0,-.088,0,.157,.058,.157)
            box(jade,0,-.116,0,.084,.041,.084)
        for i in range(4):
            with at(ry=pi*i/2):
                panel(sun,-.08,.016,[(0,.111),(.039,.169),(0,.299),(-.039,.169)])
    # Hanging balance sign
    box(wood,1.86,-.525,2.777,.864,.13,.104)
    pole(brass,1.861,-.525,2.517,.048,.249)
    with at(1.861,-.608,2.139,rx=-.26):
        shield(dark,0,0,0,.446)
        box(sun,0,-.1,0,.05,.035,.47)
        box(sun,0,-.1,.156,.507,.037,.054)
        box(sun,0,-.1,-.225,.223,.037,.055)
        for s in (-1,1):
            for t in (-1,1):
                beam(gold,(s*.195,-.1,.159),(s*.195+t*.083,-.1,-.073),.023)
            pole(sun,s*.195,-.1,-.097,.099,.044)


with at(-.242):
    stall()
save("stall")


def window(x,y,z,w=.91,h=.98):
    box(navy,x,y,z,w,.107,h)
    for s in (-1,1):
        box(oak,x+s*w/2,y-.058,z,.086,.139,h)
        box(wood,x,y-.057,z+s*h/2,w+.174,.18,.103)
    box(pine,x,y-.095,z,.073,.103,h)
    box(oak,x,y-.098,z,w,.109,.077)
    ashlar(stone,x,y-.069,z-h/2-.083,w+.212,.274,.094,.03)
    for s in (-1,1):
        for t in (-1,1):
            block("edac5c" if t==1 else "b17443",x+s*w*.248,y-.059,z+h*.25*t,w*.424,.018,h*.422)
            with at(x+s*w*.248,y-.076,z+h*.25*t):
                a,b=w*.211,h*.205
                for i in range(2):
                    for q in (-1,1):
                        with at(ry=pi*i):
                            u=q*.019
                            panel(wood,0,.014,[(u,b),(-u,b),(q*a-u,0),(q*a,0)])
    box(oak,x,y-.08,z+h/2+.061,w+.238,.228,.056)


def planter(x,y,z):
    box(wood,x,y,z,1.171,.318,.283)
    for dz in (-.095,.11):
        box(oak,x,y,z+dz,1.214,.344,.045)
    for i in range(4):
        flora(x+(i-1.5)*.289,y-.054,z+.097,.679+.112*cos(i),i)


def masonry(length,y,z,rows,h,depth,unit=.86):
    count=round(length/unit)
    for j in range(rows):
        n=count+(j%2)
        left=-length/2
        for i in range(n):
            right=length/2 if i==n-1 else length*((i+1-.5*(j%2)+.094*sin(i*17+j*3))/count-.5)
            c=stones[(i*13+j*7+i*j)%len(stones)]
            box(c,(left+right)/2,y+.009*cos(i*7+j),z+h*(j+.5),right-left-.005,depth,h-.006,.027)
            left=right


def door(x,y,scale=1):
    with at(x,y-.102,0,scale=scale):
        box(dark,0,0,.804,1.312,.12,1.608)
        panel(dark,0,.122,[(.655*cos(i*pi/10),1.6+.655*sin(i*pi/10)) for i in range(11)])
        for j in range(6):
            a,b = -.608+j*.204,-.417+j*.204
            panel(oak if j%2 else wood,-.072,.053,
                  [(a,.044),(b,.044),(b,1.598+(.38-b*b)**.5),(a,1.598+(.38-a*a)**.5)])
            grain((a+b)*.5,-.101,1.01,.182,1.746,"784026" if j%2 else "502e24")
        for s in (-1,1):
            for j in range(4):
                ashlar(pale if j==0 else stone,.712*s,-.06,.199+j*.398,.18,.271,.398,.023)
        arc(-.06,1.6,.625,.174,.272,7)
        ashlar(pale,0,-.24,.075,1.516,.566,.15)
        box(brass,0,-.12,1.205,.146,.106,.173)
        with at(0,-.174,1.03,rx=pi/2):
            loop(gold,0,0,0,.151,.029)
        for t in (.389,1.461):
            box(iron,-.411,-.107,t,.467,.045,.068)
            for a in (-.52,-.274):
                nail(a,-.143,t,.029,gold)
        for s in (-1,1):
            box(pale,s*.72,-.06,1.581,.258,.347,.109)
        nail(.012,-.182,1.191,.074,sun)


def shingles(w,d,h,hip):
    for side in range(4 if hip else 2):
        with at(rz=(side%2)*pi+(side//2)*pi/2):
            span,run,taper=(d,w*.5,hip) if side<2 else (w,hip,w*.5)
            def point(t,u,offset):
                return ((w if side<2 else d)/2+.096-run*t,
                        (span/2+.089-taper*t)*u,h*(.726*t+.274*t*t)+offset+.048*u**6)
            n=round(sqrt(run*run+h*h)/.506)
            for j in range(n):
                f,g=j/n,(j+1)/n
                panel(navy,0,span-2*taper*g+.026,
                      [(point(t,0,off)[0]-.075,point(t,0,off)[2])
                       for t,off in [(f,-.083),(f,.046),(g,.046),(g,-.083)]])
                count=max(1,round((span-2*taper*f)/.463))
                for i in range(count+j%2):
                    a=max(-1,2*(i-.5*(j%2))/count-1)
                    b=min(1,2*(i+1-.5*(j%2))/count-1)
                    mid=(a+b)/2
                    c=slates[int(48+29*cos(12.73*i+44*j+side*3))%len(slates)]
                    lift=.018*cos(i*27+j*31)
                    def course(t,off):
                        return [point(t,u,off+k) for u,k in [(a,0),(mid,.027),(b,0)]]+[
                            point(t,u,off+k-.107) for u,k in [(b,0),(mid,.018),(a,0)]]
                    loft([course(f-.06/n,.201+lift),course(g+.012/n,.104)],c)
            if hip:
                for j in range(n):
                    beam(slate,point(j/n,1,.179),point((j+1)/n,1,.179),.193)
            else:
                for j in range(3):
                    for t in (-1,1):
                        beam(navy,point(j/3,t,.064),point((j+1)/3,t,.064),.242)
    n=max(1,round((d-2*hip)/.667))
    for i in range(n):
        box(blue,0,(i+.5-n/2)*(d-2*hip+.29)/n,h+.147,.398,(d-2*hip+.29)/n,.217,.076)


def roof(x,y,z,w,d,h,hip=0):
    with at(x,y,z):
        shingles(w,d,h,hip)
        if not hip:
            panel(plaster,0,d-.59,[(-w/2+.235,0),(w/2-.235,0),(0,h-.064)])
            for s in (-1,1):
                box(wood,0,s*(d-.56)/2,h*.448,.158,.103,h*.93)
                box(wood,0,s*(d-.56)/2,.024,w-.472,.153,.168)
                with at(rz=0 if s==1 else pi):
                    if w>3:
                        for t in (-1,1):
                            beam(oak,(w*.139,t*(d-.56)/2,.065),
                                 (w*.139,t*(d-.56)/2,h*.706),.134)
                        for k in (-.36,0,.36):
                            beam(wood,(w/2-.06,k*d,-.036),(w/2-.47,k*d,.321),.131)
                    for t in (-1,1):
                        beam(wood,(w/2-.121,t*(d-.56)/2,-.062),(0,t*(d-.56)/2,h-.149),.16)


def chimney(x,y,h):
    ashlar(stone,x,y,h/2,.703,.649,h)
    for z in (h-.835,h-.24):
        box(pale,x,y,z,.765,.716,.101)
    ashlar(navy,x,y,h,.871,.806,.239)
    box(black,x,y,h+.12,.521,.464,.024)
    for s in (-1,1):
        box(pale,x+s*.346,y,h+.163,.177,.818,.124)
        box(pale,x,y+s*.333,h+.163,.539,.163,.124)
    for i in range(4):
        with at(x,y,h-1.319,rz=i*pi/2):
            for j in range(4):
                box(stones[(i+j)%6],.123*(-1)**j,-.337,j*.272,.352,.078,.19)


def frame(w,d,base,h):
    top=base+h
    box(plaster,0,0,base+h/2,w,d,h)
    if base==0:
        ashlar(stone,0,0,.247,w+.204,d+.212,.494,.094)
        box(pale,0,0,.504,w+.198,d+.203,.082)
        for i in range(4):
            with at(rz=i*pi/2):
                masonry(w+.132 if i%2==0 else d+.132,-(d if i%2==0 else w)*.5-.039,0,2,.244,.166)
        for s in (-1,1):
            for i in range(3):
                flora(s*(w/2-.203+.102*i),-d/2+.286*i-.25,.04,1+.189*sin(i),i)
    for s in (-1,1):
        for t in (-1,1):
            box(wood,s*(w-.049)/2,t*(d-.049)/2,base+h/2,.207,.213,h)
            beam(oak,(s*w/2,t*(d/2-.104),top-1.388),(s*w/2,t*(d/2-1.373),top-.083),.157)
        box(wood,0,s*d/2,base+h*.537,.166,.128,h*.926)
        with at(s*w/2,0,base+h*.56,rz=s*pi/2):
            window(0,0,0)
        if base:
            window(s*w*.247,-d/2,base+h*.551)
        else:
            beam(oak,(s*(w/2-.105),-d/2,top-.963),(s*(w/2-.984),-d/2,top-.074),.165)
        with at(rz=pi):
            window(s*w*.24,-d/2,base+h*.552)
    box(wood,0,0,top-.06,w+.219,d+.209,.204)
    if base:
        box(wood,0,0,base+.093,w+.215,d+.213,.237)


frame(4.61,3.887,0,2.819)
for i,n in enumerate((4,6,3)):
    vine(2.22-i*.158,-2.056,2.617,.807,n)
vine(1.536,-2.214,.918,.733,5)
planter(1.079,-2.096,.794)
planter(0,-2.118,3.117)
door(-1.031,-1.954)
window(1.079,-1.958,1.49)
roof(0,0,2.81,5.36,4.513,2.433)
window(0,-1.991,3.791,.825,.879)
chimney(1.573,.872,5.163)
save("cottage")

frame(4.17,3.43,0,2.66)
door(-.954,-1.726)
window(.987,-1.726,1.438)
for x in (-2.023,0,2.023):
    beam(wood,(x,-1.72,1.902),(x,-2.138,2.664),.177)
frame(4.912,4.063,2.66,2.02)
for s in (-1,1):
    planter(s*1.213,-2.167,3.069)
    vine(s*1.627,-2.351,3.144,.863,4)
with at(rz=pi/2):
    roof(0,0,4.661,4.651,5.678,1.864,hip=1.42)
roof(.6,-1.655,5.743,1.823,1.453,.829)
box(plaster,.6,-1.511,5.324,1.336,1.194,.838)
window(.6,-2.116,5.513,.672,.705)
chimney(-1.693,.834,6.23)
box(wood,1.834,-2.027,2.57,1.438,.14,.139)
shield(wine,2.317,-2.024,1.946,.535)
bell(2.317,-2.183,2.153,.229)
save("inn")

with at(-.972,.231):
    frame(3.036,3.679,0,2.66)
    door(-.519,-1.848,.959)
    window(.856,-1.846,1.47,.626,.803)
    roof(0,0,2.633,3.671,4.272,1.941)
    chimney(-.932,.726,4.557)
for s in (-1,1):
    box(wood,2.617,s*1.644,1.18,.186,.188,2.36)
    beam(wood,(.375,s*1.644,3.227),(1.629,s*1.644,2.571),.142)
    beam(wood,(1.629,s*1.644,2.571),(2.822,s*1.644,2.201),.142)
    beam(oak,(1.998,s*1.644,2.46),(2.617,s*1.644,1.621),.136)
with at(2.891,0,2.338,rz=pi/2):
    canopy(3.973,2.475,1.023,9,wine,"bc4031")
box(shade,1.439,.882,.589,1.417,1.349,1.178)
box(black,1.439,.191,.784,1.046,.113,.639)
box("ff6617",1.439,.127,.645,.775,.074,.207)
with at(1.439,.096,0):
    masonry(1.594,0,0,2,.241,.422,.52)
    arc(.013,.713,.47,.26,.297)
    for s in (-1,1):
        box(stone,s*.604,0,.566,.275,.281,.28)
    for i in range(9):
        with at((i-4)*.093,0,.45,ry=.227*cos(i*3)):
            profile(["e94419","ff921a","ffca32"],0,0,[(0,.071),(.227,.082),(.33,.063),(.452+.137*sin(i*7.52),.004)],9)
        oval(iron,(i-4)*.105,-.091,.532,.078,.078,.067,7,4)
profile([stone,shade],1.439,.926,[(1.121,.949),(1.268,.903),(1.934,.374)],12,pi/12)
with at(2.149,.89,rz=pi/2):
    masonry(1.391,0,0,5,.233,.164,.46)
    box(iron,0,-.139,1.078,1.107,.111,.077)
    for j in range(3):
        x=(j-1)*.29
        with at(x,-.212,1.067,rx=pi/2):
            loop(iron,0,0,0,.071,.017)
        beam(wood,(x,-.217,1.01),(x,-.217,.533),.057)
        box(steel,x,-.218,.522,.203,.081,.137)
chimney(1.439,.947,4.26)
with at(1.623,-1.236):
    pole(wood,0,0,0,.353,.636,24)
    for z in (.091,.493):
        pole(iron,0,0,z,.369,.068,24)
    profile(iron,0,0,[(.636,.43),(.709,.416),(.783,.281),(.864,.205),(.936,.262),(1.024,.376)],8,pi/8)
    box(iron,-.102,0,1.084,.776,.474,.201)
    box(steel,-.121,0,1.175,.813,.468,.067)
    with at(.257,0,1.071,ry=pi/2):
        profile(iron,0,0,[(0,.151),(.153,.125),(.474,.016)])
    with at(-.215,0,1.29,rz=.448):
        box(oak,.232,0,0,.616,.074,.068)
        box(iron,0,0,0,.153,.318,.166)
        box(steel,0,-.141,0,.161,.044,.172)
flora(2.589,-1.579,.027,.967,4)
save("smithy")

profile([shade,stone,plaster,wood,plaster],0,.218,
        [(0,2.043),(.367,2.073),(.804,1.933),(3.88,1.596),(4.073,1.653),(5.209,1.583)],40,0)
door(0,-1.872,.99)
for i in range(16):
    with at(0,.218,rz=tau*i/16):
        box(stones[i%6],0,-1.973,.384,.81,.246,.694)
        beam(oak,(0,-1.653,3.419),(0,-1.934,4.082),.136)
        if i in (1,2,5,12,14,15):
            flora(0,-2.077,.01,1.187,i)
profile([wood,pine],0,.218,[(3.964,1.711),(4.055,1.96),(4.163,1.957)],36)
for i in range(1,10):
    with at(0,.218,0,rz=tau*i/10):
        window(0,-1.861,1.763,.659,.926)
        box(wood,0,-1.566,4.596,.166,.161,1.164)


def conical(r,h,n):
    def ring(t,extra):
        return h*t,r*(1-.944*t)**1.32+extra
    for i in range(n):
        z,a=ring(i/n,.083)
        top,b=ring((i+1)/n,.032)
        profile([navy,slates[(i*7)%6]],0,0,[(z,a-.028),(z+.068,a),(top,b)],36)
        for j in range(18):
            with at(rz=(j+.5*(i%2))*tau/18):
                loft([[(q*cos(t),q*sin(t),v) for t,q in [(0,r1-.043),(0,r1),
                       (.092,r1+.019),(.176,r1),(.176,r1-.043)]]
                      for v,r1 in [(z+.041,a+.016),(top,b+.003)]],slates[(j*5+i)%6])


with at(0,.218,5.13):
    conical(1.967,2.131,6)
finial(0,.218,7.207,.205)
with at(0,-1.037,4.661,rx=pi/2):
    pole(wood,0,0,0,.23,1.107)
part("sails",(0,-2.024,4.661))
with at(0,-2.024,4.661,scale=.778):
    for i in range(4):
        with at(ry=pi*i/2+.575):
            box(wood,0,0,1.861,.167,.163,3.742)
            for z,t,c in [(1.071,3.188,linen),(3.188,3.281,gold),(3.281,3.532,red),(3.532,3.652,linen)]:
                loft([[(.063+u*.666,.109*sin(pi*u)+a,h) for a,h in [(-.022,z),(.022,z),(.022,t),(-.022,t)]]
                      for u in [j/8 for j in range(9)]],c)
            box(oak,.74,0,2.362,.079,.083,2.641)
            for z in (1.096,1.926,2.774,3.618):
                box(pine,.391,-.056,z,.826,.071,.076)
    with at(rx=pi/2):
        pole(brass,0,0,0,.374,.266)
        pole(gold,0,0,.266,.224,.08)
save("mill")

for i,n in enumerate([3,5,2,1,1,4]):
    for j in range(n):
        box([stone,shade,stone,pale][(j+i)%4],(i-2.5)*.776,1.32,j*.477+.24,.769,.81,.471)
    flora((i-2.5)*.776,.81,.014,.943,i)
for x in (-1.342,1.342):
    box(shade,x,-.865,.23,1.02,1.032,.46)
    for j in range(4):
        box(stone,x,-.865,.695+j*.482,.68,.701,.476)
    box(pale,x,-.865,2.383,.902,.923,.317)
    flora(x,-1.254,.055,.803,0)
    flora(x+.37,-1.229,.048,.737,2)
    for j in range(3):
        vine(x-.237+j*.201,-1.329,2.397,.913,6-j)
with at(0,-.865,0):
    arc(0,2.505,1.089,.459,.676)
for i in range(6):
    with at(i*.74-1.856,.333*sin(i),.275,rx=.18,ry=-.34,rz=i):
        box(shade if i%2 else stone,0,0,0,.519,.55,.306)
save("ruin")


def splinter(c,x,y,h,w,lean):
    with at(x,y):
        panel(c,0,w,[(-w/2,0),(w/2,0),(lean+w/2,h-.11),(lean+.17*w,h-.23),
                     (lean-.08*w,h),(lean-.28*w,h-.13),(lean-w/2,h-.07)])


def rubble(x,y,r,seed=0):
    with at(x,y,rz=seed,scale=r):
        profile([shade,"9b8577"],0,0,[(0,.91),(.107,.976),(.352,.48)],7)
        for j in range(9):
            with at(rz=j*2.4):
                with at(.26+j*.083,0,.386-.023*j,rx=.237*sin(j),ry=.326*cos(j),rz=j):
                    ashlar([stone,shade,"c1a992",pale][j%4],0,0,0,.562,.417,.372-j*.021,.077)
        for i in range(12):
            with at(rz=i*2.4):
                with at(.977+.157*sin(i),0,.083,rx=.148,ry=.319*cos(i*7)):
                    box([slate,shade,"846e63",stone][i%4],0,0,0,.191,.296,.13)


box("67514a",0,0,.033,4.56,3.79,.066)
for s in (-1,1):
    box(shade,s*2.243,0,.114,.36,3.775,.228)
    for i in range(5):
        ashlar(stone if i%2 else shade,s*2.243,(i-2)*.753,.217,.41,.744,.25)
    for t in (-1,1):
        ashlar(stone,1.63*s,1.801*t,.186,1.135,.459,.372)
        splinter(wood,2.204*s,1.778*t,.773+.226*t*s,.226,.162*t)
    rubble(s*1.951,-s*1.239,.832,s)
    profile(shade,1.479*s,.36*s,[(0,.798),(.343,.529)],7)
    with at(1.479*s,.36*s,.438,rx=.231,ry=-.263*s,rz=.42*s):
        for j,c in enumerate((slate,blue,edge)):
            box(c,0,(j-1)*.473,j*.067,1.253+.216*(j%2),.493,.139)
        box(navy,0,-.713,0,1.29,.139,.203)
    beam(oak,(-2.172*s,-1.789*s,.698),(.26*s,-.873*s,.124),.21)
with at(-1.077,1.414):
    box(black,0,0,.308,1.071,.611,.591)
    for s in (-1,1):
        ashlar(shade,.521*s,0,.375,.374,.82,.75)
    ashlar(stone,0,0,.786,1.476,.887,.29)
    ashlar(shade,-.19,.014,1.038,.802,.749,.259)
    ashlar(stone,-.393,0,1.247,.375,.764,.213)
    beam("ba5531",(-.278,-.342,.159),(.236,-.413,.119),.161)
rubble(.473,1.621,.69)
rubble(-.753,-1.64,.649)
save("wreck")


def battlement(length,y,z):
    count=round(length/1.149)
    box(pale,0,y,z,length,.663,.236)
    for i in range(count):
        ashlar(stone,length*((i+.5)/count-.5),y,z+.376,.609,.634,.59,.072)
        box(pale,length*((i+.5)/count-.5),y,z+.659,.688,.697,.124)


def spire(x,y,z,r,h):
    with at(x,y,z):
        conical(r*.924,h,8)
        for i in range(8):
            with at(rz=i*pi/4):
                for j in range(5):
                    def rib(t):
                        return (0,-r*.923*(1-.944*t)**1.32-.065,t*h+.036)
                    beam(blue,rib(j/5),rib((j+1)/5),.074)
        finial(0,0,h-.055,.174)


def slit(x,y,z):
    with at(x,y,z):
        box(shade,0,0,0,.484,.158,1.172)
        panel(navy,-.102,.105,[(-.127,-.496),(.127,-.496),(.127,.335),(0,.556),(-.127,.335)])
        box(pale,0,-.072,-.568,.599,.281,.163)
        for s in (-1,1):
            box(stone,s*.194,-.12,-.063,.102,.157,.868)
            beam(pale,(s*.269,-.121,.367),(0,-.121,.717),.155,.198)
        box("92674c",0,-.159,.007,.173,.017,.059)


def drum(r,h):
    n=round(r*7.7)
    rows=round((h-1.592)/.424)
    pitch=(h-1.592)/rows
    for j in range(rows):
        for i in range(n):
            a=(i+(j%2)*.5)*tau/n
            b=a+tau/n
            radius=r+.027+.015*cos(i*17+j*13)
            def course(z,k):
                return [(s*cos(t),s*sin(t),z+.871+j*pitch) for t,s in
                        [(a+.003,r-.292),(a+.003,radius-k),((a+b)/2,radius-k),
                         (b-.003,radius-k),(b-.003,r-.292)]]
            loft([course(.004,.026),course(.034,0),course(pitch-.033,0),course(pitch,.027)],
                 stones[(i+j*7+i*j)%6])


def tower(x,y,back=False,hit=False):
    h = 6.58 if back else 5.117
    r = 1.499 if back else 1.787
    with at(x,y):
        if hit:
            h -= 1.59 if back else 1.046
        r*=.949
        drum(r,h)
        profile([shade,stone,pale,shade,shade,stone,pale],0,0,
                [(0,r*1.071),(.618,r*1.071),(.849,r),(.899,r-.05),(h-.734,r-.05),
                 (h-.423,r*1.104),(h-.162,r*1.104),(h,r*1.127)],40,pi/8)
        for level,radius in [(.814,r+.04),(h-.417,r*1.108),(h-.046,r*1.127)]:
            loop(pale,0,0,level,radius,.057,36)
        with at(rz=.39 if x<0 else -.39):
            for k in range(3):
                vine((k-1)*.167,-r-.141,h-.462,.984,(6,4,8)[k])
        for i in range(8):
            with at(rz=i*pi/4):
                slit(0,-r-.051,h-2.087)
                box(stone,0,-r*1.045,h-.619,.36,.286,.428)
                if i in (0,1,7):
                    flora(0,-r*1.068,.074,1.22,i)
                    flora(.434,-r*1.068,.059,1.021,i+2)
                if hit:
                    if i in (2,3,5,6,7):
                        ashlar(shade if i==3 else stone,0,-r*.86,h+.177,.816,.568,.426)
                    if i in (2,5,6):
                        splinter(wood,0,-r*.578,h+(.827 if i==2 else 1.451),.253,.272)
                elif not back:
                    ashlar(stone,0,-r*.938,h+.328,.786,.568,.688)
                    box(pale,0,-r*.938,h+.667,.857,.628,.113)
        if hit:
            profile(dark,0,0,[(h-.012,r*.803),(h+.039,r*.803)],8,pi/8)
            beam(oak,(-1.079,-.665,h+.072),(1.082,.919,h+.413),.23)
            rubble(.61,-1.265,.558)
        elif back:
            spire(0,0,h,1.884,2.794)
        else:
            pole(shade,0,0,h,1.286,.027,28)
            for i in range(9):
                box([wood,oak,"805136"][i%3],0,(i-4)*.253,h+.033,2*sqrt(1.51-(i-4)**2*.066),.25,.057)
            pennant(-.627,0,h,1.021)


def tapestry(x,y,z,s):
    with at(x,y,z,scale=s):
        for c,b,r in [(gold,0,1),(blue,-.033,.868)]:
            panel(c,b,.045,[(-.679*r,-1.267*r),(0,-1.988*r),(.679*r,-1.267*r),(.679*r,.988),(-.679*r,.988)])
        box(gold,0,0,1.006,1.617,.172,.135)
        for t in (-1,1):
            oval(brass,t*.843,0,1.008,.107,.104,.106)
            beam(sun,(0,-.075,-1.512),(t*.467,-.075,-1.067),.034)
        oval(gold,0,-.056,-1.937,.088,.087,.121)
        bell(0,-.061,.309,.386)


def keep(hit):
    ashlar("b79f8c",0,.12,.054,14.175,7.379,.108,.083)
    ashlar(stone,0,1.656,2.982,9.119,4.717,5.964,.142)
    ashlar(shade,0,1.656,.412,9.427,4.831,.824,.111)
    ashlar(pale,0,1.656,5.937,9.519,5.048,.399,.107)
    door(0,-.764,1.384)
    for s in (-1,1):
        with at(0,1.656,rz=pi if s==1 else 0):
            masonry(9.109,-2.35,.809,11,.445,.124,.977)
        with at(0,1.656,rz=s*pi/2):
            masonry(4.724,-4.561,.809,11,.445,.121,.977)
    for s in (-1,1):
        for x in (1.651,3.901):
            ashlar(shade,x*s,-.773,1.654,.565,.577,3.308)
            ashlar(pale,x*s,-.773,3.328,.699,.709,.279)
        with at(s*4.553,1.656,rz=s*pi/2):
            for x in (-1.446,0,1.446):
                slit(x,0,4.581)
                ashlar(shade,x,0,1.523,.614,.703,3.046)
    for i in range(-3,4):
        slit(i*1.137,-.704,4.566)
        with at(0,4.018,0,rz=pi):
            slit(i*1.137,0,4.566)
    if hit:
        for i in range(-3,4):
            with at(i*1.32,1.656,6.083,rz=pi/2):
                for s in (-1,1):
                    beam(wood,(s*2.388,0,0),(0,0,1.867),.247)
                    if i not in (-2,2,3) or s==1:
                        with at(1.273*s,0,.982,ry=.666*s,rz=pi if s==1 else 0):
                            for j in range(3):
                                box(wood,0,(j-1)*.439,0,3.192,.422,.127)
                                for k in range(6):
                                    if i in (-1,1) and s==-1 and k<j+1:
                                        continue
                                    with at((k-2.5)*.522,(j-1)*.439,.135,ry=.096):
                                        box(slates[(k+i+j)%6],0,0,0,.564,.436,.115)
                    elif i!=2:
                        with at(-1.129,0,.644,ry=-.472):
                            box(dark,0,0,0,2.793,.26,.121)
        for i in range(5):
            with at((i-2)*.67,-.392,6.174,rz=i,ry=.159):
                box(slates[i],0,0,0,.731,.482,.156)
        rubble(3.072,-1.147,1.057)
    else:
        with at(0,1.656,rz=pi/2):
            roof(0,0,6.034,5.489,9.781,1.944,hip=2.415)
    box(stone,0,.615,6.508,3.602,3.003,2.61)
    box(pale,0,.615,7.753,3.881,3.208,.311)
    masonry(3.608,-.888,6.306,3,.438,.139)
    box(shade,0,-.909,7.438,3.717,.177,.129)
    for k in range(-3,4):
        box(pale,k*.486,-.939,7.337,.213,.183,.381)
    for s in (-1,1):
        for t in (-1,1):
            box(wood,s*1.296,.615+t*1.034,8.707,.264,.264,1.853)
            beam(oak,(s*1.296,.615+t*1.034,8.749),(s*.669,.615+t*1.034,9.551),.169)
            for z in (8.056,9.362):
                box(brass,s*1.296,.615+t*1.034,z,.342,.341,.133)
    box(oak,0,-.55,9.429,3.154,.407,.219)
    bell(0,-.721,9.443,.717)
    roof(0,.615,9.501,4.105,3.458,1.543,hip=1.491)
    if not hit:
        pennant(0,.615,11.093,.517)


def gatehouse():
    box(stone,0,-3.362,2.555,5.602,3.428,5.11)
    masonry(5.581,-5.065,0,10,.467,.088)
    box(shade,0,-3.338,4.879,5.879,3.643,.357)
    ashlar(pale,0,-3.344,5.183,6.072,3.871,.283,.097)
    for k in range(7):
        y=-4.341+.419*k
        box([oak,"955331","85492a"][k%3],0,y,5.339,4.668,.406,.058)
        for s in (-1,1):
            pole(iron,s*2.076,y,5.356,.046,.021,8)
            with at(s*1.197,y,5.37,rx=pi/2,rz=pi/2):
                grain(0,0,0,.373,2.003,wood)
    for i in (-2,-1,1,2):
        ashlar(stone,i*1.144,-5.182,4.679,.386,.41,.459)
    battlement(6.046,-4.937,5.368)
    for s in (-1,1):
        with at(s*2.673,-3.106,0,rz=s*pi/2):
            battlement(2.886,0,5.361)
        box(shade,s*2.391,-5.115,2.212,.632,.398,4.424)
        for j in range(6):
            ashlar(pale if j%3==0 else stone,s*2.391,-5.128,.374+j*.727,.717,.433,.708)
        box(stone,s*1.808,-5.202,1.184,.441,.458,2.368)
        box(pale,s*1.804,-5.197,2.337,.58,.533,.284)
        lantern(s*2.399,-5.365,2.62)
        with at(s*2.806,-3.352,rz=s*pi/2):
            masonry(3.416,0,0,10,.467,.101)
            slit(0,-.079,3.688)
        for k in range(3):
            flora(s*(2.331+.344*k),-5.247,.04,1.093,k)
    arc(-5.223,2.455,1.589,.448,.476,11)
    panel(dark,-5.103,.074,[(-1.647,.002),(1.647,.002)]+[(1.647*cos(i*pi/12),2.449+1.646*sin(i*pi/12)) for i in range(13)])
    for i in range(12):
        a,b = (i-6)*.267+.012,(i-5)*.267-.012
        panel([oak,wood,oak,"884728"][i%4],-5.162,.081,
              [(a,.03),(b,.03),(b,2.446+(2.613-b*b)**.5),(a,2.446+(2.613-a*a)**.5)])
        grain((a+b)/2,-5.205,1.655,.228,3.05,"683825")
    for s in (-1,1):
        box(brass,s*.067,-5.228,1.981,.091,.093,3.962)
        for z in (.537,2.316,3.181):
            box(iron,s*.844,-5.241,z,1.354 if z<3 else 1.023,.125,.164)
            for j in range(4):
                nail(s*(.397+j*.309),-5.314,z,.053,gold)
        with at(s*.381,-5.306,1.434):
            box(gold,0,0,.217,.181,.244,.24)
            with at(y=-.058,rx=pi/2):
                loop(gold,0,0,0,.201,.047,22)
    shield(blue,0,-5.411,4.723,.594)
    bell(0,-5.508,4.976,.29)


def curtain(length,stage,gate=False):
    if stage==0:
        box(shade,0,0,1.805,length,1.043,3.61)
        masonry(length,0,.572,6,.457,1.159,.984)
        ashlar(shade,0,0,.318,length,1.357,.636)
        box(shade,0,0,3.355,length-.03,1.309,.241)
        battlement(length-.155,-.325,3.698)
        for i in range(round(length/1.15)):
            x=(i+.5)*length/round(length/1.15)-length/2
            ashlar(stone,x,-.594,3.092,.329,.314,.421)
            if i%4==1:
                flora(x,-.669,.072,1.187,i)
        return
    if stage==2:
        for s in (-1,1):
            rubble(s*length*.361,0,1.141 if length>10 else .919,s)
            rubble(s*length*.209,.139,.674,s)
            splinter(wood,s*length*.357,0,1.329,.254,-s*.373)
        return
    count=round(length/1.05)
    w=length/count
    for i in range(count):
        x=(i+.5)*w-length/2
        if gate and abs(x)<2:
            continue
        h=min(3.528,1.021+.84*abs(x)+.378*sin(i*4))-.328*abs(cos(i*3.609))
        ashlar(shade,x,0,.356,w,1.331,.712)
        rows=round(h/.44)
        for j in range(rows):
            box(stones[(i+j)%6],x,0,(j+.5)*h/rows,w,1.142,h/rows,.031)
        with at(x+.072,0,h+.157,rx=.114*sin(i*2.31),ry=.146*cos(i*4)):
            ashlar(shade if i%2 else stone,0,0,0,w*.84,1.054,.362)
        if abs(x)>length*.329:
            ashlar(pale,x,-.268,h+.399,w,.798,.229)
            if i%2:
                ashlar(stone,x,-.254,h+.739,.639,.621,.551)
    if gate:
        return
    for s in (-1,1):
        rubble(1.523*s,-.49,.671,s)
        splinter(wood,s*1.295,-.574,3.138,.276,.23*s)
    beam(oak,(-1.583,-.712,2.731),(1.677,-.712,.896),.273)


def broken_gate():
    for s in (-1,1):
        h=3.72+.681*s
        with at(s*2.193,-3.381,rz=s*pi/2):
            masonry(3.438,0,0,8,h/8,1.225)
            for i in range(3):
                with at(i-.968,0,h+.121,ry=sin(i+s)*.164):
                    ashlar(stones[2+i],0,0,0,.973,1.137,.354)
        ashlar(pale,s*2.302,-4.781,h+.138,.913,.638,.338)
        splinter(wood,s*1.513,-4.723,h+.381,.347,.263*s)
        rubble(s*2.304,-4.912,.948,s)
        for i in range(6):
            splinter(oak if i%2 else wood,s*(i+.5)*.256,-5.108,
                     .474+.44*i+.434*cos(i),.239,.117*s)
        box(iron,s*.848,-5.259,.431,1.328,.146,.161)
    beam(wood,(-2.043,-4.861,3.057),(2.319,-4.844,4.37),.317)
    with at(1.204,-5.317,.614,rx=-.328,ry=.539):
        shield(blue,0,0,0,.541)
        bell(0,-.11,.221,.26)


def castle(stage):
    parts.clear()
    part("keep")
    if stage==2:
        ashlar(shade,0,1.656,.194,9.427,4.831,.388,.111)
        for t in (-1,1):
            with at(0,1.656,rz=pi if t==1 else 0):
                masonry(9.341,-2.143,.276,1,.277,.534)
            with at(t*2.513,1.244,.898,rx=.21*t,ry=.277,rz=-.544*t):
                for k in range(3):
                    beam(wood,(-.779,k*.583,0),(.788,k*.583,0),.139)
                    for j in range(3):
                        box(slates[k+j],(j-1)*.542,k*.583,.112,.548,.579,.127)
        for i in range(-2,3):
            with at(z=.372):
                rubble(i*1.596,1.671,1.616,i)
            splinter(wood,i*1.76,2.311,2.172+.61*sin(i*4),.338,-.526)
        beam(oak,(-3.771,.394,.576),(-.784,1.948,1.294),.317)
        beam(wood,(3.687,1.238,1.246),(.983,.124,.519),.291)
        with at(0,.165,1.37,ry=1.282):
            bell(0,0,0,.717)
    else:
        keep(stage==1)
    part("south")
    with at(0,-4.123):
        curtain(14.644,stage,gate=True)
        if stage==0:
            for x in (-4.333,4.333):
                tapestry(x,-.717,2.633,.922)
    if stage==0:
        gatehouse()
    elif stage==1:
        broken_gate()
    else:
        for s in (-1,1):
            rubble(2.247*s,-4.482,1.247,s)
            beam(oak,(s*2.634,-4.711,1.082),(s*1.297,-5.127,.131),.271)
    for s in (-1,1):
        part("east" if s==1 else "west")
        with at(s*7.548,0,0,rz=s*pi/2):
            curtain(8.418,stage)
            if stage==0:
                for x in (-1.966,0,1.966):
                    ashlar(pale,x,-.614,1.526,.512,.432,3.052)
        if stage==2:
            rubble(s*7.061,-3.524,1.598,s)
        else:
            tower(s*7.061,-3.524,hit=stage==1)
    part("north")
    with at(0,4.159,rz=pi):
        curtain(14.644,stage)
        if stage==0:
            for x in (-4.333,4.333):
                tapestry(x,-.717,2.633,.922)
    for s in (-1,1):
        if stage==2:
            rubble(s*7.094,3.541,1.498,s)
        else:
            tower(s*7.094,3.541,True,stage==1)
    for vs,_,_,_ in parts.values():
        for v in vs:
            v.z *= .807
            if v.y < -5.5:
                v.y = -5.5 + (v.y+5.5)*.15


for stage,name in enumerate(("castle","castle_hit","castle_ruin")):
    castle(stage)
    save(name)


def preview():
    # Orthographic contact sheet with each cell scaled for silhouette checks.
    cells = [
        ("castle",0,0,2,4), ("stall",2,0,1,4), ("shrine",3,0,1,4),
        ("cottage",0,1,1,4), ("inn",1,1,1,4), ("smithy",2,1,1,4), ("mill",3,1,1,4),
        ("castle_hit",0,2,2,4), ("castle_ruin",2,2,2,4),
        ("wreck",0,3,1,5), ("ruin",1,3,1,5), ("cart",2,3,1,5), ("ward",3,3,1,5), ("lamp",4,3,1,5),
    ]
    for i,name in enumerate(("chest","open","pot","broken","coin","sack","banner","fence","barrel","crate")):
        cells.append((name,i%5,4+i//5,1,5))
    angle = Euler((.987,0,.411))
    basis = angle.to_matrix()
    for name,col,row,width,count in cells:
        objs=kit[name]
        coords = [basis.transposed() @ (v.co+obj.location) for obj in objs for v in obj.data.vertices]
        bounds = [(min(axis),max(axis)) for axis in zip(*coords)]
        cell=20/count
        scale=min((cell*width-.417)/(bounds[0][1]-bounds[0][0]),4.385/(bounds[1][1]-bounds[1][0]))
        shift=basis @ (Vector((-10+(col+width*.5)*cell,12.5-row*5,0))-Vector([(a+b)/2 for a,b in bounds])*scale)
        for obj in objs:
            obj.location=obj.location*scale+shift
            obj.scale *= scale
    bpy.ops.object.camera_add(location=basis@Vector((0,0,42)),rotation=angle)
    scene.camera=bpy.context.object
    scene.camera.data.type='ORTHO'
    scene.camera.data.ortho_scale=30
    bpy.ops.object.light_add(type='SUN',rotation=(.64,-.48,-.24))
    bpy.context.object.data.energy=2.94
    bpy.context.object.data.angle=.186
    scene.world=bpy.data.worlds.new("studio")
    scene.world.color=(.91,.874,.85)
    if bpy.app.version < (5, 0, 0):
        scene.world.use_nodes=True
    bg=next(n for n in scene.world.node_tree.nodes if n.type=="BACKGROUND")
    bg.inputs[0].default_value=(.865,.847,.809,1)
    scene.render.engine='CYCLES'
    scene.cycles.samples=8
    scene.cycles.max_bounces=2
    scene.cycles.use_denoising=True
    scene.render.resolution_x=1600
    scene.render.resolution_y=2400
    scene.render.resolution_percentage=100
    directory=Path(sys.argv[sys.argv.index("preview")+1]) if sys.argv[-1]!="preview" else Path("/tmp/opencode/bw-village")
    directory.mkdir(parents=True,exist_ok=True)
    scene.render.filepath=str(directory/"sheet.png")
    bpy.ops.render.render(write_still=True)


if "preview" in sys.argv:
    preview()
