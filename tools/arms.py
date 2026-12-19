from sculpt import *
import sculpt as sc

gold,shine="c88b49","f2c87b"
silver,steel,iron="dce7e6","7892a2","28313e"
tan,brown="824a32","42242a"
sea,mint="17787e","68e7d6"

grip = V((-.358,-.326,1.056))
edge,light,deep="f5fbff","92ccd9","174460"


def facets(rings,palette):
    """Colour bevels separately from the broad faces of a forging."""
    start=len(sc.colors)
    loft(palette[0],rings)
    for i in range(1,len(rings)):
        j=start+1+(i-1)*len(palette)
        sc.colors[j:j+len(palette)]=palette


def sword(p,w,big):
    width=.097 if big else .066
    length=1.93 if big else 1.51
    base=.566 if big else .413
    sections=[(.207,.754,.026),(.311,1.14,.029),(base,1.02,.024),
              (base+.074,1.09 if big else 1,.023),(length-.298,.733,.016),
              (length-.201,.614,.012),(length,.024,.001)]
    section=[(1,0),(.714,1),(.263,1.17),(.164,.88),(0,.9),(-.164,.88),
             (-.263,1.17),(-.714,1),(-1,0)]
    section+= [(-x,-y) for x,y in section[1:-1]]
    facets([[p(t,r*x*width,h*y) for x,y in section] for t,r,h in sections],
           [edge,edge,steel,deep,mint if big else light,deep,iron,silver]*2)
    for s,_ in sides:
        sweep(gold,(p(.202),.058),(p(.198,s*width*1.67),.032),
              (p(.267,s*width*2.81),.022),n=6)
        spike(shine,p(.267,s*width*2.81),p(.33,s*width*3.26),.029)
        arc(shine,p(.241),p(.258,s*width*1.44),p(.39,s*width*1.74),.009)
        for j in range(2 if big else 1):
            panel(shine if j else gold,[p(t,s*width*x,-.013) for t,x in
                  ((.199,.63),(.24+.029*j,2.35-.48*j),(.412+.032*j,2.84-.59*j),
                   (.32+.031*j,1.64-.43*j),(.324,.59))],w*.026)
        def inlay(c,y,t,r,h):
            panel(c,[p(t+dt,x,s*y) for dt,x in ((-h,0),(-.35*h,-r),(h,0),(-.35*h,r))],
                  -w*s*.012)
        inlay(gold,.038,.365,width*.74,.157 if big else .134)
        inlay(deep,.041,.365,width*.56,.118 if big else .101)
        inlay(shine,.045,.351,width*.245,.055)
        gem(gold,p(.204,0,s*.026),.088,.052,.057,n=7)
        gem(shine,p(.212,0,s*.057),.046,n=6)
        gem(sea,p(.214,0,s*.071),.039,n=7)
        gem(mint,p(.226,.011,s*.102),.012,n=5)


def arm(s, side):
    part("arm_"+side, (s*.234,0,1.558))


def gear(name):
    arm(-1,"r")
    u=V((-.45,-.67,.59)).normalized()
    v=V((-.67,.45,0)).normalized()
    w=u.cross(v).normalized()
    if name in ("sword","greatsword","wand","tidefork"):
        roll=radians(-27)
        v,w=v*cos(roll)+w*sin(roll),w*cos(roll)-v*sin(roll)
    def p(t,x=0,y=0):
        return grip+u*t+v*x+w*y
    if name not in ("moonspool","flask"):
        for i in range(6):
            t=-.184+.057*i
            rim(tan if i%2 else brown,p(t),p(t+.05),.039,6)
    if name=="moonspool":
        bow(grip,V((0,0,1)),V((0,-1,0)),1,True)
        for s,_ in sides:
            def limb(t,y,x=0):
                return grip+V((x,y,s*t))
            for k,_ in sides:
                panel(deep,[limb(t,y,k*.044) for t,y in
                      ((.186,-.029),(.351,-.04),(.534,.081),(.494,.147),(.316,.022))],
                      (-k*.025,0,0))
                sweep(shine,(limb(.184,-.03,k*.053),.011),(limb(.386,-.012,k*.058),.016),
                      (limb(.573,-.097,k*.034),.002),n=3)
                panel(mint,[limb(t,y,k*.068) for t,y in
                      ((.303,-.016),(.379,-.039),(.437,.008),(.361,.026))],(-k*.026,0,0))
            sweep(gold,(limb(.436,.029),.019),(limb(.565,-.024),.032),(limb(.713,.012),.003),n=3)
    elif name=="flask":
        rod(gold,grip,p(.181),.049)
        center=grip+V((-.079,-.124,.198))
        bottle(center,1.32)
        for x,y in circle(6):
            def glass(t,r):
                return center+V((x*r,y*r,t))
            sweep(gold,(glass(-.17,.113),.013),(glass(-.076,.208),.017),
                  (glass(.027,.216),.009),(glass(.2,.101),.012),n=4)
            gem(mint,glass(.019,.217),.022,n=5)
        rim(sea,center+V((0,0,.311)),center+V((0,0,.328)),.083,6)
    elif name=="censer":
        rod(wine,p(-.25),p(.94),.059)
        rod(gold,p(.7),p(1.12),.071,.212,8)
        rod(shine,p(1.1),p(1.18),.253,.229)
        sweep("ff6a15",(p(1.15),.153),(p(1.287,-.03),.169),
              (p(1.431,.034),.094),(p(1.652,-.02),.006))
        spike(shine,p(1.17,0,-.094),p(1.461,-.066,-.112),.099)
        for side,_ in sides:
            tip = p(1.19,side*.37)
            rod(gold,p(.84),tip,.049)
            gem(shine,tip,.078)
            rod(gold,tip,tip-V((0,0,.23)),.013)
            gem(scarlet,tip-V((0,0,.275)),.064)
        for a,b in circle(8):
            lock(gold,p(1.105,.174*a,.174*b),p(1.218,.216*a,.216*b),p(1.362,.189*a,.189*b),.037)
            gem(scarlet,p(1.136,.233*a,.233*b),.032,n=6)
            arc(shine,p(.786,.083*a,.083*b),p(.983,.17*a,.17*b),p(1.14,.206*a,.206*b),.014)
            lock("ffbf35",p(1.21,.153*a,.153*b),p(1.374,.159*a,.159*b),
                 p(1.528+.084*a,.101*a-.051,.098*b),.046,n=4)
        for t,r in ((-.21,.071),(.183,.068),(.573,.067),(.774,.114),(.825,.129)):
            rim(shine,p(t),p(t+.047),r,n=5)
    else:
        rod(hide,p(-.225),p(.352),.033)
        gem(gold,p(-.215),.052)
        rim(gold,p(.132),p(.197),.041,8)
        if name in ("sword","greatsword"):
            sword(p,w,name=="greatsword")
        if name in ("hammer","cinderheart"):
            fiery=name=="cinderheart"
            rod(tan,p(.16),p(.947),.062)
            rod(scarlet if fiery else gold,p(.831,-.292),p(.831,.292),.221,n=6)
            for s,_ in sides:
                rod(ink if fiery else slate,p(.831,s*.046),p(.831,s*.357),.297,.246,6)
                rim(iron if fiery else steel,p(.831,s*.327),p(.831,s*.443),.274,8)
                fire="ff811f" if fiery else shine
                rim(gold,p(.831,0,s*.248),p(.831,0,s*.321),.143,6)
                gem(scarlet if fiery else deep,p(.831,0,s*.311),.107,n=6)
                gem(fire if fiery else mint,p(.831,0,s*.371),.067,n=6)
                rim(fire,p(.831,s*.301),p(.831,s*.334),.275,6)
                if fiery:
                    spike(scarlet,p(.831,s*.12,-.224),p(.83,s*.295,-.23),.063)
                for a,b in circle(8):
                    panel(fire,[p(.831+a*r,s*x,b*r) for r,x in
                          ((.221,.34),(.271,.224),(.334,.116),(.303,.259),(.253,.374))],
                          (-b*u+a*w)*.033)
                    gem(gold if not fiery else "ff7c19",p(.831+.216*a,.413*s,.216*b),.028,n=6)
                    lock(iron if fiery else steel,p(.831+.263*a,.059*s,.263*b),
                         p(.831+.268*a,.203*s,.268*b),p(.831+.239*a,.365*s,.239*b),.035)
                rim(gold if not fiery else scarlet,p(.831,s*.438),p(.831,s*.451),.186)
                rim(steel if not fiery else iron,p(.831,s*.444),p(.831,s*.454),.136)
                for k in range(4):
                    a,b=sin(k*pi/2),cos(k*pi/2)
                    panel(fire,[p(.831+a*r-b*x,s*.459,b*r+a*x) for r,x in
                          ((0,0),(.054,-.025),(.119,0),(.054,.025))],-v*s*.009)
            for t in (.23,.36,.489):
                rim(gold,p(t),p(t+.049),.071,5)
        if name in ("wand","tidefork"):
            rod(tan,p(.17),p(.921),.043)
            rod(gold,p(.734),p(.92),.064)
            for t in (.241,.314,.639,.694,.811):
                rim(gold,p(t),p(t+.036),.062)
            if name=="wand":
                for i in range(6):
                    def knot(j):
                        return p(1.109+.219*cos(j*pi/3),.186*sin(j*pi/3))
                    rod(gold,knot(i),knot(i+1),.039)
                    gem(shine,knot(i),.053,n=6)
                    gem(sea,knot(i)+w*.041,.029,n=6)
                    arc(shine,knot(i),knot(i+.5)+w*.043,knot(i+1),.013)
                    a,b=cos(i*pi/3),sin(i*pi/3)
                    lock(shine,knot(i-.44),knot(i)+u*(.048*a)+v*(.048*b),
                         knot(i)+u*(.126*a)+v*(.126*b),.034,n=5)
                facets([[p(t,r*x,r*y) for x,y in circle(8)] for t,r in
                        ((.966,.008),(1.086,.107),(1.214,.036),(1.248,.004))],
                       [mint,sea,light,edge,mint,sea,deep,light])
            else:
                for s,_ in sides:
                    rod(gold,p(.885),p(1.054,s*.146),.07,.055)
                    rod(deep,p(1.038,s*.146),p(1.311,s*.179),.061,.069)
                    facets([[p(t,s*x+a*r,b*r) for a,b in circle(8)] for t,x,r in
                            ((1.293,.179,.078),(1.342,.183,.093),
                             (1.432+s*.084,.161,.062),(1.556+s*.143,.116,.004))],
                           [edge,mint,light,sea,edge,mint,light,sea])
                    rim(gold,p(1.226,s*.167),p(1.312,s*.179),.078)
                    lock(sea,p(.824),p(1.061,s*.216),p(1.237,s*.286),.043)
                    lock(shine,p(.889),p(1.01,s*.196),p(1.238,s*.291),.021)
                    for k,_ in sides:
                        lock(light,p(1.26,s*.17,k*.058),p(1.411+s*.05,s*.165,k*.063),
                             p(1.556+s*.143,s*.116),.018,n=4)
                    for a,b in circle(4):
                        arc(shine,p(1.046,s*.146+.061*a,.061*b),
                            p(1.151,s*.162+.069*a,.069*b),p(1.248,s*.17+.068*a,.068*b),.012)
                    gem(mint,p(1.179,s*.172,-.049),.033)
                gem(sea,p(.905),.105)
                for s,_ in sides:
                    gem(gold,p(.901,0,s*.077),.079,n=6)
                    gem(mint,p(.901,0,s*.104),.061,n=6)
    length,radius={
        "flask":(.54,.49),"moonspool":(.86,.86),"greatsword":(.728,.71),
        "tidefork":(.924,.62),"sword":(.691,.645),"wand":(.72,.65)
    }.get(name,(.75,.565))
    for p in sc.verts:
        axis=u*(p-grip).dot(u)
        p.xyz=grip+length*axis+radius*(p-grip-axis)
    save(name)


def shield(name):
    arm(1,"l")
    def crest(c,y,r):
        outline=((0,-.591),(.201,-.445),(.311,-.291),(.351,.31),(.319,.387),
                 (0,.526),(-.319,.387),(-.351,.31),(-.311,-.291),(-.201,-.445))
        loft(c,[[(.596+x*r*k,y+d,1+z*r*k) for x,z in outline]
                for k,d in ((.934,.102),(1,.071),(1,.021),(.962,0))])
    blue=name=="shield"
    field="1e4280" if blue else wine
    shadow="101e47" if blue else "451426"
    crest("905527",-.609,1)
    crest(shine,-.618,.979)
    crest(shadow,-.632,.925)
    crest(gold,-.637,.898)
    crest(field,-.642,.875)
    crest("462729",-.589,.94)
    for i in range(-3,4):
        k=abs(i)
        x=.596+.083*i
        lo,hi=.511+k*.083,1.449-.036*k
        panel(tan if i%2 else "593327",[(x-.038,-.474,lo),(x+.038,-.474,lo),
                    (x+.041,-.474,hi),(x-.041,-.474,hi)],(0,.014,0))
    for s,_ in sides:
        def relief(c,y,points):
            front(c,y,[(.596+s*x,z) for x,z in points],.023)
        relief(shadow,-.651,[(.012,.555),(.247,.851),(.261,1.246),(.013,1.021)])
        relief(gold,-.667,[(.006,.532),(.237,.784),(.278,1.077),(.204,.815)])
        relief(shine,-.669,[(.009,1.432),(.26,1.315),(.266,1.251),(.224,1.3)])
        gem(gold,(.596+s*.292,-.629,1.33),.031,n=5)
        for i in range(5):
            gem(shine,(.596+s*(.292+.008*i),-.623,.744+.116*i),.016,n=5)
        for j in range(3):
            z=1.089-.089*j
            relief(shine if j==0 else gold,-.681,[(.054,z),(.169,z+.043),
                   (.267-.013*j,z+.149),(.217-.013*j,z+.025),(.075,z-.054)])
    if name=="pilgrim":
        shape(gold,(.82,.236,.166,-.666,.596),(.905,.163,.117,-.654,.596),
              (1.127,.133,.121,-.654,.596),(1.232,.064,.059,-.654,.596))
        gem(shine,(.596,-.722,.769),.075)
        arc(shine,(.391,-.728,.857),(.596,-.816,.851),(.801,-.728,.857),.018)
        gem(shine,(.596,-.692,1.235),.046)
        for z,w,d in ((.893,.18,.13),(1.096,.146,.129),(1.124,.138,.124)):
            shape(shine,(z,w,d,-.654,.596),(z+.014,w-.003,d-.001,-.654,.596),n=8)
        gem(wine,(.596,-.779,1.011),.048,.012,.072,n=6)
        gem(shine,(.596,-.793,1.011),.027,.009,.049,n=6)
    else:
        front(gold,-.702,[(.596,.669),(.497,.993),(.596,1.321),(.695,.993)],.068)
        front(shine,-.71,[(.596,.726),(.529,1.018),(.596,1.254),(.663,1.018)],.026)
        front(shadow,-.715,[(.596,.786),(.542,1.015),(.596,1.202),(.65,1.015)],.016)
        for z,r in ((1.052,.101),(1.312,.038),(.689,.029)):
            gem(gold,(.596,-.723,z),r,.027,r,n=6)
            gem(shine,(.596,-.738,z),r*.81,.021,r*.81,n=6)
        gem(sea,(.596,-.756,1.052),.069,.028,.069)
        gem(mint,(.575,-.783,1.076),.015,.008,.016)
    p=V((.596,-.44,1.01))
    q=V((.358,-.326,1.056))
    for point in sc.verts:
        point.y+=.46*(point.x-p.x)**2-.058
        point.xyz=q+Matrix.Rotation(.36,3,"Z")@((point-p)*.795)
    rim(tan,q-V((0,0,.12)),q+V((0,0,.12)),.023)
    for z in (-.092,.092):
        rod(iron,q+V((0,0,z)),q+V((0,-.14,z)),.016)
    save(name)



def build():
    for name in ("sword","greatsword","hammer","wand","flask","moonspool","tidefork","cinderheart","censer"):
        gear(name)
    shield("shield")
    shield("pilgrim")
