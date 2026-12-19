"""The raiders, ash court and keepers of the mountain passes."""

from contextlib import contextmanager
import sculpt as sc
from sculpt import (bmesh, bpy, V, sides, shape, curve, circle, lock, sweep,
                    profile, arc, gem, loft, rod, rim, part, panel, fabric,
                    sin, cos, pi, save)

pitch, bark, leather, worn = "231922", "422328", "733829", "ac6037"
brass, glint, tusk = "bb7b36", "edba62", "e7c694"
metal, edge, pewter = "28303f", "576679", "8d9ba3"
ember, blaze, coal = "f04115", "ffb425", "351927"


@contextmanager
def local(origin, scale):
    start = len(sc.verts)
    yield
    for p in sc.verts[start:]:
        p[:] = V(origin) + scale * p


@contextmanager
def clay(color, resolution, budget, softness=4):
    """Fuse overlapping muscle volumes, relax the transition and retopologize."""
    start, first = len(sc.verts), len(sc.faces)
    yield
    mesh = bpy.data.meshes.new("clay")
    mesh.from_pydata(sc.verts[start:], [], [[i-start for i in f] for f in sc.faces[first:]])
    del sc.verts[start:], sc.faces[first:], sc.colors[first:]
    bm = bmesh.new()
    bm.from_mesh(mesh)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces[:])
    bm.to_mesh(mesh)
    bm.free()
    obj = bpy.data.objects.new("blockout", mesh)
    sc.scene.collection.objects.link(obj)
    bpy.context.view_layer.objects.active = obj
    mesh.remesh_voxel_size = resolution
    mesh.use_remesh_preserve_volume = False
    bpy.ops.object.voxel_remesh()
    relax = obj.modifiers.new("relax", "SMOOTH")
    relax.factor, relax.iterations = .78, softness
    reduce = obj.modifiers.new("simplify", "DECIMATE")
    reduce.ratio = min(1, budget / (2*len(mesh.polygons)))
    result = bpy.data.meshes.new_from_object(obj.evaluated_get(bpy.context.evaluated_depsgraph_get()))
    result.validate()
    sc.verts.extend(v.co.copy() for v in result.vertices)
    for f in result.polygons:
        sc.face(color, *(start+i for i in f.vertices))
    bpy.data.objects.remove(obj, do_unlink=True)
    bpy.data.meshes.remove(mesh)
    bpy.data.meshes.remove(result)


def sinew(a, b, r, peak=.45):
    profile(None, a, b, (0, .14*r), (peak*.51, .78*r), (peak, r),
            (.5+.5*peak, .73*r), (1, .085*r), n=8)


def band(c, p, axis, r, width, n=6):
    rim(c, p-axis*width*.5, p+axis*width*.5, r, n)


def hoop(c, p, r, wire):
    loft(c, [[V(p)+V((a*(r+wire*x), wire*y, b*(r+wire*x))) for x,y in circle(6)]
             for a,b in [(sin(i*pi/10), cos(i*pi/10)) for i in range(21)]])


def horn(spine, palette, ribs=10, n=13):
    """Fluted keratin, with growth ridges bending around the horn."""
    stations = list(curve([V(row) for row in spine], 8))
    rings = []
    for i, v in enumerate(stations):
        t = i/(len(stations)-1)
        axis = (stations[min(i+1,len(stations)-1)]-stations[max(0,i-1)]).xyz.normalized()
        if i:
            u = prev.rotation_difference(axis) @ u
        else:
            u = axis.cross(V((0,1,.17))).normalized()
        prev = axis
        w = axis.cross(u)
        r = v.w*(1+.068*sin(2*pi*ribs*(t*.71+.29*t*t))*(1-t))
        rings.append([v.xyz+(u*x+w*y*.89)*r*(1+.065*cos(5*j*2*pi/n+.72*t))
                      for j,(x,y) in enumerate(circle(n))])
    k = len(sc.colors)
    loft(palette[0],rings)
    for i in range(len(stations)-1):
        for j in range(n):
            t = (i+.75*sin(j*4))/(len(stations)-1)
            sc.colors[k+1+i*n+j] = palette[sum(t>v for v in (.19,.56,.81))%len(palette)]


def ear(s, skin, shade, length, lift):
    rows = []
    for x,y,z,r in curve([V(row) for row in [
            (.31,-.054,-.076,.121),(.435,-.032,-.046,.155),
            (.51,.003,.018,.126),(.68,.071,.121,.072),
            (.82,.16,.211,.028),(.881,.199,.249,.003)]],3):
        a = (x-.31)/.571
        rows.append([V((s*(.31+length*a), y+r*(.32*cos(q*pi)-.22), z+lift*a+r*q))
                     for q in [-1,-.87,-.68,-.25,.23,.6,.78,.94,1]])
    fabric(rows, lambda i,j: skin if i in (0,1,6,7) else shade, (0,.038,0))
    for k in (1,7):
        sweep(skin,*[(row[k],.027*(1-i/16)**.62) for i,row in enumerate(rows) if i%3==0],n=5)
    if s==1:
        hoop(brass, rows[4][0]+V((0,-.01,-.053)), .072,.014)


def visage(kind, alt, skin, shade):
    gob, devil, giant = kind==0, kind==1, kind==2
    jaw = (.82,1,1.37)[kind]
    snout = (.07,.012,.103)[kind]
    with clay(skin,.012,7900,5):
        shape(None,(-.497,.102*jaw,.115,-.318-snout),
              (-.419,.211*jaw,.256,-.222-snout),(-.298,.277*jaw,.33,-.147-snout),
              (-.15,.302*jaw,.351,-.121-snout),(-.035,.37,.39,-.041),
              (.082,.362,.409,.006),(.245,.368,.38,.029),
              (.383,.32,.338,.067),(.46,.22,.245,.065),(.492,.093,.128,.061),n=20)
        for s,_ in sides:
            sinew((s*.28,.035,.032),(s*.182*jaw,-.348,-.399),.128*jaw)
            sweep(None,((s*.074,-.389,-.137),.035),((s*.223,-.376,-.096),.087),
                  ((s*.327,-.268,-.03),.103),((s*.345,-.073,.061),.062))
            sweep(None,((s*.01,-.46,.064),.069),((s*.125,-.46,.1),.085),
                  ((s*.247,-.397,.139),.077),((s*.364,-.229,.15),.048),
                  ((s*.357,-.04,.132),.012))
            sinew((s*.044,-.46,.022),(s*.189,-.234,.366),.061)
            sinew((s*.075,-.422,-.167),(s*.284*jaw,-.321,-.29),.064)
        shape(None,(-.27 if gob else -.185,.035,.05,-.688-snout if gob else -.568-snout),
              (-.175 if gob else -.132,.067 if gob else .143 if giant else .098,.121,-.6-snout if gob else -.507-snout),
              (-.051,.066,.104,-.444),(.102,.057,.083,-.42),(.197,.035,.055,-.34))
        for s,_ in sides:
            gem(None,(s*(.126 if giant else .073),-.501-snout,-.147),.083 if giant else .064,.078,.061)
        if giant:
            gem(None,(0,-.384,.123),.343,.146,.137)
            gem(None,(0,-.314,-.378),.352,.25,.161)
        gem(None,(0,-.408-snout,-.24),.22*jaw,.104,.093)
        gem(None,(0,-.391-snout,-.381),.204*jaw,.117,.111)
    for s,_ in sides:
        ear(s,skin,shade,(.672,.269,.217)[kind],(.036,.016,-.144)[kind])
        gem(pitch,(s*(.142 if giant else .082),-.568-snout,-.169),.034,.014,.019,6)
        for c,r,depth in [(pitch,.04,0),("ffc348" if not devil else "ffde58",.022,.026)]:
            sweep(c,((s*.059,-.456-depth,-.024),.004),
                  ((s*.132,-.447-depth,-.004),r),((s*.19,-.427-depth,.012),r*.89),
                  ((s*.256,-.401-depth,.033),.002),n=6)
        if not devil:
            gem(pitch,(s*.142,-.494,.002),.008,.009,.025,5)
        arc(shade,(s*.081,-.46,-.041),(s*.182,-.449,-.06),(s*.301,-.373,.005),.013)
        arc(skin,(s*.094,-.469,-.053),(s*.187,-.445,-.076),(s*.302,-.37,-.023),.017)
        arc(shade,(s*.112,-.5-snout,-.179),(s*.213*jaw,-.44-snout,-.239),
            (s*.225*jaw,-.392-snout,-.345),.012)
    def lip(x):
        return V((jaw*x,-.507-snout+2.19*x*x,-.299+(.058 if gob else -.031)*(x/.25)**2+.009*sin(21*x)))
    sweep(pitch,*[(lip(i*.043),(.033 if devil else .018)*(1-.91*(i/6)**4)) for i in range(-6,7)], n=5)
    sweep(shade,*[(lip(i*.045)+V((0,.003,-.033)),.023*(1-.92*(i/5)**4)) for i in range(-5,6)],n=5)
    for i in range(-4,5):
        x = .033*i
        p = lip(x)
        if devil or i in (-3,-2,1,2):
            rod(tusk,p+V((0,-.023,.026)),p+V((.004*sin(i),-.039,-.018+.013*cos(i*5))),
                .016,.013 if giant else .004,4)
        if (giant or gob) and i in (-4,0,1,4):
            rod("b69972",p+V((0,-.017,-.032)),p+V((0,-.032,.015+.009*sin(i))),.017,.011,4)
    for s,_ in sides:
        p = lip(s*.159)
        h = (.105,.103,.245)[kind]*(.71 if s==1 and alt else 1)
        r = (.031,.032,.056)[kind]
        sweep(tusk,(p+V((0,.013,-.046)),r),(p+V((s*.019,-.048,.007)),r*.88),
              (p+V((s*.028,-.074,.56*h)),r*.61),(p+V((s*.009,-.057,h)),.002),n=6)
        if not devil:
            for j in range(2):
                arc(skin,(s*.037,-.398+.022*j,.157+.04*j),
                    (s*.138,-.37+.022*j,.209+.035*j),(s*.268,-.257+.024*j,.202+.036*j),.018)
        if devil:
            pal = [coal,"5d3030","a45d41","d19962"] if not alt else [coal,"9d2e23",ember,blaze]
            horn([(s*.275,-.096,.22,.194),(s*.507,.012,.386,.169),
                  (s*.699,.037,.649,.126),(s*(.896 if alt else .69),-.144,.916,.081),
                  (s*(1.12 if alt else .503),-.433,1.188,.004)],pal)
            horn([(s*.234,-.174,.11,.106),(s*.459,.086,.145,.101),
                  (s*.608,.263,.299,.056),(s*.641,.263,.557,.003)],pal,6,9)
            horn([(s*.039,-.448,.053,.069),(s*.159,-.426,.154,.091),
                  (s*.371,-.236,.282,.109),(s*.472,-.034,.368,.034)],[shade,shade,coal,coal],4,9)
            horn([(s*.179,-.24,-.398,.082),(s*.258,-.138,-.348,.092),
                  (s*.386,.063,-.207,.061),(s*.421,.194,-.046,.004)],[shade,coal,coal,bark],5,9)
            arc(ember,(s*.02,-.465,.104),(s*.129,-.514,.189),(s*.263,-.37,.247),.014)
    if devil:
        horn([(0,-.388,-.38,.129),(0,-.445,-.481,.089),(0,-.385,-.689,.003)],
             [shade,coal,coal,coal],5,9)
        horn([(0,-.376,.113,.076),(0,-.319,.307,.124),(0,-.102,.51,.114),
              (0,.174,.839 if alt else .615,.004)],pal,7)


def torso(kind, skin, size):
    gob, giant = kind==0, kind==2
    waist, chest = (.21,.222,.432)[kind], (.32,.386,.607)[kind]
    d = (.223,.251,.387)[kind]
    with local((0,0,0),size), clay(skin,.015,6300 if giant else 4900,6):
        shape(None,(.725,.71*waist,.64*d),(.837,waist*1.1,.82*d),
              (1.01,waist,.72*d,-.012),(1.16,chest*.758,.817*d,-.047),
              (1.314,chest,.942*d,-.069),(1.428,chest*.967,d,-.077),
              (1.513,chest*.78,.79*d,-.079),(1.581,.176,.154,-.097))
        neck = (.179,.193,.281)[kind]
        sweep(None,((0,-.077,1.371),neck*1.32),((0,-.128,1.539),neck*1.18),
              ((0,-.275,1.676 if gob else 1.57),neck),((0,-.418,1.739 if gob else 1.56),neck*.82))
        for s,_ in sides:
            x = chest*s
            sinew((x*1.196,-.026,1.425),(x*.091,-.157,1.667),chest*.304,.69)
            sinew((x*.91,-.013,1.428),(x*.39,.017,1.046),chest*.279)
            sinew((x*.839,.09,1.472),(x*.087,.08,1.243),chest*.301)
            sinew((x*.46,-.259,1.628),(x*.066,-d-.077,1.414),neck*.31)
            cx = x*.49
            shape(None,(1.201 if giant else 1.244,.088,.062,-d-.027,cx*.721),
                  (1.246 if giant else 1.287,chest*.391,d*.39,-d-.037,cx*.957),
                  (1.371,chest*.489,d*.438,-d-.041,cx*1.024),
                  (1.453,chest*.481,d*.361,-d+.001,cx*1.11),
                  (1.496,chest*.288,.043,-d+.046,cx*1.26))
            for i in range(3):
                y = -.72*d-.018-i*(d*.093+.017)
                z = .985+.101*i
                gem(None,(s*waist*.355,y,z),.374*waist,d*.241,.076)
                sinew((x*(.67+.061*i),-.51*d,z+.127),(x*.33,y,z-.076),.046 if not giant else .076)
        if giant:
            gem(None,(0,.193,1.526),.575,.438,.426)
            gem(None,(0,-.131,1.029),.438,.304,.321)


def limb_points(s,kind,size):
    a,b,g,h,k,f=[
        [(.212,-.09,.897),(.355,.008,.628),(.453,-.225,.516),
         (.129,0,.525),(.258,-.177,.331),(.363,.043,.114)],
        [(.407,-.093,1.444),(.641,-.126,1.023),(.758,-.45,.751),
         (.174,0,.826),(.332,-.247,.447),(.417,.025,.137)],
        [(.784,-.001,2.386),(1.119,-.398,1.528),(1.267,-.816,.751 if s==1 else 1.135),
         (.416,.082,1.194),(.63,-.249,.654),(.716,.033,.263)]
    ][kind]
    return [V((s*x,y,z))/size for x,y,z in (a,b,g,h,k,f)]


def fingers(s,g,axis,r,skin,nail,grip):
    if grip:
        u=axis
        v=u.cross(V((1,0,0))).normalized()
        w=v.cross(u)
        def p(x,y,z):
            return g+r*(.807*w*x+.823*v*y+u*z)
        with clay(skin,r*.087,910):
            sinew(p(-.513,.26,-.561),p(-.555,.187,.599),.631*r)
            for i in range(4):
                t = .563-.363*i
                sinew(p(-.511,.433,t),p(-.717,-.435,t),.233*r)
        for i in range(4):
            t=.561-.367*i
            sweep(skin,(p(-.719,.101,t),.206*r),(p(-.685,-.441,t),.204*r),
                  (p(-.288,-.731,t),.202*r),(p(.142,-.661,t),.181*r),
                  (p(.418,-.401,t),.143*r),(p(.395,-.231,t),.076*r),n=4)
        sweep(skin,(p(-.371,.481,.04),.421*r),(p(.044,.559,.288),.342*r),
              (p(.463,.298,.539),.269*r),(p(.511,-.15,.389),.215*r),
              (p(.316,-.513,.204),.155*r),n=6)
        return
    u = V((s,.078,0)).normalized()
    v = V((s*.095,-.73,-.677)).normalized()
    w = v.cross(u)*s
    def p(x,y,z):
        return g+r*(u*s*x+v*y+w*z)
    with clay(skin,r*.085,1170):
        profile(None,p(0,-.63,0),p(0,.72,0),(0,.451*r),(.55,.689*r),(1,.434*r))
        for i in range(4):
            x = (i-1.5)*.408
            sinew(p(x*.483,-.54,.142),p(x*1.667,.989-.47*x*x,0),r*.319,.694)
    for i in range(4):
        x = (i-1.5)*.408
        y = .821-.47*x*x+.073*sin(i*4.5)
        sweep(skin,(p(x*.741,.032,.173),r*.119),(p(x*1.273,y,.042),r*.212),
              (p(x*1.482,y+.448,-.052),r*.174),(p(x*1.519,y+.73,-.431),r*.151),
              (p(x*1.42,y+.775,-.668),r*.118),n=5)
        lock(nail,p(x*1.492,y+.714,-.388),p(x*1.446,y+.842,-.693),
             p(x*1.318,y+.61,-1.139),.134*r,4)
    sweep(skin,(p(-.16,-.13,0),r*.41),(p(-.69,.17,-.239),r*.321),
          (p(-.961,.407,-.657),r*.221),(p(-.853,.673,-.969),r*.164),n=6)
    lock(nail,p(-.898,.511,-.783),p(-.851,.676,-1.059),p(-.518,.82,-1.261),.156*r,4)


def arm(s,kind,a,b,g,skin,r):
    def off(x,y,z=0):
        return r*V((s*x,y,z))
    with clay(skin,r*.091,3650 if kind==2 else 2670,6):
        gem(None,a+off(.146,.046,.083),r*1.135,r*1.072,r*1.062)
        profile(None,a,b,(0,r*.97),(.329,r*.936),(.71,r*.809),(1,r*.657))
        sinew(a+off(.13,-.25,.02),b+off(-.129,-.31,-.081),r*.667,.61)
        sinew(a+off(.028,.481,.021),b+off(.068,.25,-.333),r*.621,.52)
        sinew(a+off(.82,.217,.188),a.lerp(b,.578)+off(.313,0),r*.481,.342)
        gem(None,b+off(.097,.128,.068),r*.707,r*.719,r*.73)
        profile(None,b,g,(0,r*.623),(.276,r*.813),(.713,r*.557),(1,r*.477))
        sinew(b.lerp(a,.214)+off(.669,-.163),g+off(.195,-.208),r*.441,.385)
        sinew(b+off(-.288,-.321),g+off(-.164,-.15),r*.447,.42)
        sinew(b+off(.256,.321),g+off(.389,.018,-.114),r*.419,.33)


def leg(s,kind,h,k,f,skin,r):
    def off(x,y,z=0):
        return r*V((s*x,y,z))
    with clay(skin,r*.083,3050,6):
        gem(None,h+off(-.113,.099,-.171),r*1.14,r*1.219,r*1.134)
        profile(None,h,k,(0,r*1.061),(.37,r*1.11),(.712,r*.992),(1,r*.666))
        sinew(h+off(0,-.519,.205),k+off(-.123,-.713,-.012),r*.621)
        sinew(h+off(.453,-.081),k+off(.414,-.239,-.213),r*.711,.501)
        sinew(h+off(-.391,0),k+off(-.342,-.563,-.151),r*.637,.61)
        gem(None,k+off(.092,-.182),r*.736,r*.704,r*.823)
        sinew(k+off(.186,-.74,.472),k+off(.219,-.537,-.721),r*.352)
        profile(None,k,f,(0,r*.703),(.364,r*.751),(.855,r*.439),(1,r*.493))
        sinew(k+off(.099,.25,.024),f+off(.02,.411),r*.585,.336)
        sinew(k+off(.461,-.187,.31),f+off(.061,-.184),r*.388,.356)
        gem(None,f,r*.573,r*.571,r*.552)
    with local((f.x,f.y,0),r):
        if kind==1:
            shape(coal,(.025,.55,.724,-.183),(.42,.692,.899,-.291),
                  (.792,.552,.677,-.076),(1.05,.398,.442,-.026))
            for d,_ in sides:
                shape(pitch,(0,.418,.743,-.937,d*.449),(.142,.464,.81,-.912,d*.451),
                      (.48,.402,.741,-.792,d*.391),(.72,.263,.457,-.481,d*.25),n=7)
        else:
            with clay(skin,.087,1130):
                shape(None,(0,.493,.94,-.348),(.151,.697,1.101,-.408),
                      (.37,.704,1.021,-.367),(.75,.511,.719,-.147),
                      (f.z/r+.209,.381,.491,0),n=9)
            for j in range(4):
                x = s*(j-1.5)*.379
                y = -1.223-.188*cos(.74*j)
                q = .274-.025*j
                profile(skin,(x*.76,y+.62,.305),(x,y-.421,.208),
                        (0,q*.633),(.48,q),(.881,q*.812),(1,q*.444),n=5)
                lock("816048",(x,y-.07,.326),(x,y-.347,.282),(x,y-.611,.092),.129,4)


def crag(p, r, h, slant, seed, alt):
    """Split basalt columns; bedding follows the local incline."""
    colors = ("253747","395566","557674","87aa91") if alt else ("2f303e","434559","646574","95917c")
    rings=[]
    for j,(t,w) in enumerate([(-.25,.66),(.12,1),(.68,.847),(.911,.703),(1,.548)]):
        ring=[]
        for i,(x,y) in enumerate(circle(7)):
            scale = w*r*(1+.164*sin(4*i+seed)+.086*sin(j*2+i))
            ring.append(V(p)+V((x*scale,y*scale*.956,h*t+r*(.157*x+.199*y+.058*cos(i+seed))))+V(slant)*t)
        rings.append(ring)
    first=len(sc.colors)
    loft(colors[0],rings)
    for j in range(4):
        for i in range(7):
            sc.colors[first+1+j*7+i]=colors[max(0,j-1+int(cos(seed+i*1.1)>.19))]
    sc.colors[-1]=colors[-1]


def weapon(g,u,r,giant,alt):
    w = u.cross(V((1,0,0))).normalized()
    v = w.cross(u)
    def p(t,y=0,x=0):
        return g+r*(u*t+w*y+v*x)
    length = 6.12 if giant else 6.91 if alt else 1.44
    rod(bark,p(-1.799),p(length),r*.364,r*.346)
    for z in (-1.713,-1.127,.937,1.22):
        band(brass if z<0 else worn,p(z),u,.424*r,.191*r)
    if giant:
        if alt:
            profile(metal,p(3.6),p(7.39),(0,.933*r),(.154,1.36*r),(.816,1.481*r),
                    (.913,1.404*r),(1,.967*r),n=6)
            for i in range(9):
                x,y = circle(9)[i]
                crag(p(4.954,y*1.048,x*1.048),r*.731,r*1.682,
                     r*(x*v*.588+y*w*.46+u*.966),i,alt)
            for t in (4.118,6.767):
                band(edge,p(t),u,1.525*r,.386*r)
        else:
            profile(leather,p(1.62),p(7.467),(0,r*.347),(.29,r*.539),
                    (.689,r*.987),(.946,r*1.134),(1,r*1.051))
            for i,(x,y) in enumerate(circle(12)):
                lock(worn if i%2 else bark,p(2.426,y*.387,x*.387),
                     p(5.623,y*.937,x*.937),p(7.409,y*1.106,x*1.106),.065*r,4)
            for t,k in [(3.499,.657),(5.234,1.024),(6.991,1.223)]:
                band(metal,p(t),u,r*k,.416*r)
                for i,(x,y) in enumerate(circle(8)):
                    gem(pewter,p(t,k*y,k*x),.104*r,n=4)
            for x,y in circle(6):
                rod(edge,p(5.919,y*.872,x*.872),p(6.328,y*1.66,x*1.66),.228*r,.014*r,6)
            rod(worn,p(7.399),p(7.485),r*1.048,r)
            for i,t in enumerate((.827,.591,.366)):
                rod(bark,p(7.481),p(7.495+i*.021),r*t,r*t)
                rod(worn,p(7.494+i*.021),p(7.505+i*.021),r*(t-.052))
    elif alt:
        profile(metal,p(6.28,-1.769),p(6.28,1.69),(0,.949*r),(.23,.805*r),
                (.61,.648*r),(.84,.516*r),(1,.409*r),n=5)
        for j,t in enumerate((-1.709,-1.313,1.345)):
            band(edge if not j else brass,p(6.28,t),w,(1.058-.276*j)*r,r*.306)
        band(worn,p(6.96),u,.513*r,r*.16)
        band(brass,p(5.539),u,.501*r,r*.281)
    else:
        w = (w*.69+v*.724).normalized()
        v = w.cross(u)
        rod(brass,p(1.363,-.968),p(1.363,1.095),.143*r,.099*r,5)
        blade = [(1.461,-.312,.31),(2.253,-.266,.501),(4.662,-.186,.55),
                 (5.387,-.364,.509),(5.267,-.709,.812),(6.349,-.088,.764),
                 (7.165,.641,.526),(8.018,1.691,.008)]
        for sign in (-1,1):
            rows=[[p(t,y-width),p(t,y-width*.509,sign*.166),p(t,y+width*.567,sign*.06),p(t,y+width)]
                  for t,y,width in blade]
            fabric(rows,lambda i,j:(edge,pewter,"cedacf")[i],v*(-sign*r*.031))


def leathers(kind,alt):
    gob,devil,giant = kind==0,kind==1,kind==2
    w,d,z = [(.339,.247,.918),(.339,.256,.882),(.538,.463,.931)][kind]
    color = ("843127" if not alt else "334357") if gob else "442030" if devil else "56302c"
    def ring(t,f,h):
        return V((w*f*sin(t), -d*f*cos(t)-(.041 if giant else 0), z+h+.041*sin(t+.4)))
    for a,b,f,c in [(-.24,.054,.936,pitch),(-.075,.075,1.036,bark),(-.056,.053,1.055,leather)]:
        loft(c,[[ring(i*pi/18,f*q,h) for i in range(36)] for h,q in
                ((a,.922),(a+.012,1),(b-.012,1),(b,.922))])
    for j in range(12):
        a = pi*j/6
        length = (.39 if giant else .353)+.054*sin(17*j)+.104*(j%3==0)
        def fold(q,t):
            p = ring(a+.289*q+.093*t*t,1.013+(.215+.138*cos(a))*t-.055*q*q,
                     -.048-length*t+(.069*abs(q)**1.8+.027*sin(q*11+j))*t**3)
            p.y -= (.144 if giant else .117)*(.48+.786*cos(a)+.359*sin(q*5))*sin(t*pi*.688)
            return p
        fabric([[fold(i*.25,k*.2) for i in range(-4,5)] for k in range(6)],
               lambda i,k:brass if devil and i in (0,7) else color if j%2==0 else bark,
               (-.022*sin(a),.022*cos(a),.003))
        if j or not devil:
            gem(brass,ring(a,1.046,.002),.019 if not giant else .027,n=4)
    p=ring(0,1.088,0)
    for j,c in enumerate((brass,pitch,ember if devil else brass)):
        r=(.117-.033*j)*(1.23 if giant else 1)
        if giant:
            panel(c,[p+V((1.37*r*x,-j*.009,r*y)) for x,y in circle(5)],(0,.026,0))
        elif gob:
            panel(c,[p+V((r*x,-j*.009,.705*r*y)) for x,y in circle(4)],(0,.026,0))
        else:
            panel(c,[p+V((r*x,-j*.009,r*y)) for x,y in circle(6)],(0,.026,0))
    if giant or gob:
        for j in range(5):
            p=ring(.409+.151*j,1.112,-.056+.015*sin(j))
            lock(tusk,p,p+V((.012,-.029,-.047)),p+V((.037,0,-.139+.034*sin(j*4))),.024,4)
    if gob:
        shape(color,(1.278,.285,.229,-.074),(1.334,.324,.244,-.09),
              (1.477,.363,.277,-.114),(1.576,.316,.236,-.142),
              (1.623,.231,.197,-.196))
        for j in range(3):
            sweep(color if j!=1 else "bd4332" if not alt else edge,
                  ((-.308,.062,1.496+.046*j),.032),((-.309,-.189,1.489+.022*j),.097),
                  ((-.146,-.31,1.427+.056*j),.084),((.108,-.331,1.376+.086*j),.073),
                  ((.291,-.211,1.466+.059*j),.074),((.283,.063,1.513+.038*j),.046),n=6)
        fabric([[(x+.052*i,y,z+.039*i) for i in (-1,0,1)] for x,y,z in [
            (-.231,-.274,1.509),(-.149,-.424,1.376),(-.018,-.38,1.239),
            (.113,-.294,1.091),(.188,-.197,.945)]],lambda i,j:leather,(0,.053,0))
        for j in range(3):
            gem(brass,(.007+j*.037,-.37+.024*j,1.21-.042*j),.018,n=4)
        for j in range(2):
            band(brass,V((.249,-.331,1.449)),V((0,-1,0)),.088-j*.036,.048+j*.028)
        if alt:
            profile(leather,(0,.361,.864),(0,.416,1.987),
                    (0,.261),(.159,.326),(.51,.346),(.83,.326),(1,.266),n=12)
            for x,y in circle(14):
                sweep(bark,((x*.259,.361+y*.259,.868),.011),((x*.325,.37+y*.325,1.047),.012),
                      ((x*.347,.39+y*.347,1.443),.012),((x*.325,.401+y*.325,1.801),.012),
                      ((x*.261,.416+y*.261,1.977),.011),n=4)
            for h in (.996,1.441,1.837):
                band(metal,V((0,.319+.05*h,h)),V((0,.05,1)),.365 if h==1.441 else .341,.092,10)
            rod(worn,(0,.416,1.984),(0,.416,2.004),.251)
            rod(brass,(0,.416,1.99),(0,.416,2.09),.092)
            sweep(bark,((0,.416,2.064),.036),((.063,.41,2.234),.029),
                  ((.208,.437,2.303),.024),n=5)
            lock(ember,(.184,.434,2.297),(.257,.442,2.344),(.251,.455,2.523),.079)
            lock(blaze,(.181,.423,2.285),(.232,.387,2.324),(.254,.401,2.409),.048)
    if giant:
        for j in range(3):
            for i in range(-4,5):
                x = .158*i+.067*sin(j*7)
                p = (x,-.083+.239*j,1.717-.747*x*x+.024*sin(7*i+j))
                crag(p,.213+.047*cos(i*3+j),(.246+.158*alt+.059*j)*(1+.298*sin(i*9+j)),
                     (.248*x,.112+.111*j,.009),i+j*7,alt)
        for j in range(11):
            t=(j-5)*.241
            p=V((.584*sin(t),-.569*cos(t)-.081,1.223+.19*t*t))
            q=V((.584*sin(t+.25),-.569*cos(t+.25)-.081,1.223+.19*(t+.25)**2))
            rod(bark,p,q,.023)
            lock(tusk if j%3 else worn,p,p+V((.009,-.023,-.052)),
                 p+V((-.041*t,-.008,-.152+.062*sin(j*4))),.033,5)
    if devil:
        for s,_ in sides:
            for j in range(3):
                z=1.392-.027*j
                sweep(ember if j!=1 else blaze,((s*.348,-.323,z+.039),.003),
                      ((s*.243,-.392,z),.013),((s*.191,-.401,z-.054),.009),
                      ((s*.078,-.339,z-.092),.002),n=4)
        if alt:
            for i in range(4):
                p=V((0,.093+.014*i,1.255+.087*i))
                horn([(*p,.096),(*(p+V((0,.186,.152))),.073),
                      (*(p+V((0,.283,.338+i*.021))),.002)],[coal,"8c2529",ember,blaze],5,9)


def armor(kind,alt,a,b,g,r,s):
    gob,devil,giant = kind==0,kind==1,kind==2
    colors = (coal,"742634",ember,blaze) if alt and devil else (pitch,coal,"52323a","986349")
    u=(g-b).normalized()
    profile(bark,b,g,(.289,r*.947),(.391,r*.998),(.827,r*.724),(.902,r*.631))
    for j in range(4):
        t=.371+j*.133
        band((brass if devil else worn) if j in (0,3) else leather if gob else metal,
             b.lerp(g,t),u,r*(1.096-.078*j),r*.473,7)
    if giant:
        for i in range(8):
            q = .811*i
            crag(a+V((s*(.243*cos(q)+.071),.227*sin(q),.149)),.167,.217+.117*sin(7*i),
                 (.147*s,.076,.036),i+7,alt)
        for i in range(4):
            crag(b.lerp(g,.118*i)+V((.12*s,.009,.097)),.111,.116,
                 (s*.132,.089,.04),i,alt)
    if devil or (gob and (s==1 or alt)):
        with local(a,r):
            for j in ((1,0) if s>0 or gob else (0,)):
                h=.38-j*.609
                x=s*(.106+.438*j)
                shape(metal if gob else coal,(h-.318,1.179,1.26,0,x),
                      (h,1.373,1.352,0,x),(h+.496,1.103,1.107,.04,x),
                      (h+.79,.616,.715,.14,x),(h+.885,.187,.215,.17,x),n=9)
                shape(brass,(h-.19,1.294,1.314,0,x),(h-.084,1.377,1.386,0,x),
                      (h+.016,1.379,1.374,0,x),n=9)
                for q in (-.227,.341,.883,1.432):
                    gem(brass,(x+s*1.262*sin(q),-1.263*cos(q),h+.223),.091,n=4)
            if devil:
                for i in range(3 if s>0 else 2):
                    y=-.75+.738*i
                    horn([(s*.493,y,.482,.417),(s*.968,y+.172,1.22,.369),
                          (s*1.671,y+.416,1.87+.221*i,.192),
                          (s*(1.731+.222*i),y+.678,1.891+.528*i+.887*alt,.022)],colors,5,9)
                for i in range(2 if s>0 else 1):
                    horn([(s*(1.011+i*.45),.148,.14-i*.533,.37),
                          (s*(1.79+i*.5),.313,.473-i*.61,.284),
                          (s*(2.462+i*.421),.493,.96-i*.727,.018)],colors,4,9)
    if devil:
        for i in range(3):
            p=b.lerp(g,.276+.203*i)
            horn([(*p,r*.519),(*(p+V((s*.161,.044,.049))),r*.352),
                  (*(p+V((s*.307,.181,.127-.026*i))),.004)],colors,5,8)
    if s==-1 and (gob or devil):
        for j in range(3):
            band(leather if gob else brass,a.lerp(b,.414+.111*j),(b-a).normalized(),
                 r*(1.153-.041*j),r*.247,8)


def headdress(kind,alt,shade):
    if kind==0:
        if alt:
            shape(metal,(.158,.447,.479),(.269,.442,.498),(.413,.366,.423,.029),
                  (.527,.26,.326,.061),(.607,.066,.143,.092))
            shape(brass,(.132,.459,.537),(.174,.471,.547),(.216,.448,.509))
            for x,y in circle(11):
                gem(pewter,(.464*x,.544*y,.172),.026,n=4)
                sweep(edge,((.434*x,.491*y,.201),.023),
                      ((.348*x,.417*y+.027,.436),.021),
                      ((.191*x,.226*y+.081,.569),.024),((0,.102,.609),.018),n=4)
            lock(brass,(0,.062,.535),(0,.092,.634),(0,.166,.873),.078)
        else:
            for i in range(9):
                y=-.237+.072*i
                q=.052*sin(4*i)
                lock(bark if i%2 else "56232a",(q,y,.316),(q,y+.126,.573-.075*y),
                     (q+.045,y+.436,.764-.611*y),.108)
            for s,_ in sides:
                for i in range(4):
                    lock(bark,(s*.091,.151+.036*i,.437),(s*.125,.316,.451-.041*i),
                         (s*.207,.459,.317-.039*i),.063)
    if kind==2:
        for j in range(2):
            for i in range(-3,4):
                x=.108*i
                crag((x,-.249+.25*j+.817*x*x,.353-.878*x*x),.137,.162+.068*cos(i*4+j)+.096*j,
                     (x*.497,.15,.011),i+j*9,alt)
        for s,_ in sides:
            for j in range(5):
                crag((s*.322,-.134+.062*j,-.186+.085*j),.092,.126,
                     (s*.072,.109,.029),j+s,alt)
            for j in range(3):
                lock(shade,(s*(.159+.069*j),-.422,-.361),(s*(.209+.059*j),-.395,-.503),
                     (s*(.241+.085*j),-.229,-.72+.081*j),.082)


def brute(name,kind,alt,skin,shade):
    size = (.626,1,1.59)[kind]
    part()
    torso(kind,skin,size)
    with local((0,0,0),size):
        leathers(kind,alt)
    for s,side in sides:
        a,b,g,h,k,f = limb_points(s,kind,size)
        part("leg_"+side,h*size)
        with local((0,0,0),size):
            leg_r = (.125,.156,.211)[kind]
            leg(s,kind,h,k,f,skin,leg_r)
            profile(bark,k,f,(.314,.923*leg_r),(.438,.968*leg_r),
                    (.721,.774*leg_r),(.854,.613*leg_r),n=6)
            for j in range(3):
                t=.41+.159*j
                band((leather if kind!=1 else metal) if j==1 else worn if kind==0 else brass,
                     k.lerp(f,t),(f-k).normalized(),leg_r*(1.021-.093*j),leg_r*.372,6)
        part("arm_"+side,a*size)
        with local((0,0,0),size):
            r = (.127,.179,.265)[kind]
            arm(s,kind,a,b,g,skin,r)
            armor(kind,alt,a,b,g,r,s)
            grip = kind!=1 and s<0
            axis = V((-.39,-.852,.397) if kind else (-.49,-.52,.7) if alt else (-.566,-.667,.516)).normalized()
            fingers(s,g,axis,r,skin,pitch if kind==1 else "866348",grip)
            if grip:
                weapon(g,axis,r,kind==2,alt)
    if name=="goblin":
        part("cape",(0,.16,1.059))
        def fold(t,q):
            return (.283*q*(.873+.654*t)+.056*t*t,
                    .079+1.025*t-.177*t*t-.111*q*q+.049*sin(13*q+t*2)*(.5+t),
                    1.057-.763*t-.114*abs(q)*(1-t)+(.13*q*q+.056*sin(11*q)+.024*sin(28*q))*t**4)
        fabric([[fold(i/12,j/17) for j in range(-17,18)] for i in range(13)],
               lambda i,j:"632032" if i in (0,33) or j==11 else "9e2930",(0,-.014,0))
    part("head",[(0,-.144,1.039),(0,-.226,1.504),(0,-.44,2.422)][kind])
    with local([(0,-.327,1.141),(0,-.395,1.655),(0,-.854,2.473)][kind],[.329,.414,.813][kind]):
        visage(kind,alt,skin,shade)
        headdress(kind,alt,shade)
    save(name)


def build():
    brute("goblin",0,False,"91963e","63542b")
    brute("sapper",0,True,"629352","4a502a")
    brute("demon",1,False,"b43628","6b1f2c")
    brute("cinder",1,True,"56253b","351728")
    brute("troll",2,False,"b29e76","786349")
    brute("stoneback",2,True,"78958b","485855")
