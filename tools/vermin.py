"""Venomous creatures. Coordinates follow the crawler and coil rigs in bind.rs."""

from math import cos, sin, pi

import sculpt as sc
from sculpt import V, arc, curve, face, gem, part, save, sides


def casing(rings, paint):
    """Closed sections with a painted longitudinal seam at index zero."""
    prev = None
    for j, ring in enumerate(rings):
        n = len(ring)
        first = len(sc.verts)
        sc.verts.extend(map(V, ring))
        if not j:
            face(paint(0, 0), *reversed(range(first, first+n)))
        else:
            for i in range(n):
                k = (i+1) % n
                face(paint(j-1, i), prev+i, prev+k, first+k, first+i)
        prev = first
    face(paint(j-2, 0), *range(first, first+n))


def blade(c, *rows, n=10, flat=1, ridge=None, edge=None, steps=2):
    """Bent, keeled carapace; ridge follows the outward facing normal."""
    points = list(curve([V((*p,r)) for p,r in rows], steps))
    rings = []
    for j, p in enumerate(points):
        axis = (points[min(j+1,len(points)-1)]-points[max(j-1,0)]).xyz.normalized()
        if not j:
            up = V((0,0,1)) if abs(axis.z)<.975 else V((0,-1,0))
            u = (up-axis*axis.dot(up)).normalized()
        else:
            u = prev.rotation_difference(axis) @ u
        v = axis.cross(u)
        ring = []
        for i in range(n):
            a = 2*pi*i/n
            keel = 1.19 if ridge and not i else 1
            ring.append(p.xyz+(u*(cos(a)*flat*keel)+v*sin(a))*max(.001,p.w))
        rings.append(ring)
        prev = axis

    def paint(j,i):
        if edge and j >= (len(points)-1)*.65:
            return edge
        if ridge and i in (0,n-1):
            return ridge
        return c
    casing(rings, paint)


def spur(c, p, dp, r, bend=(0,0,0), edge=None):
    p, dp = V(p), V(dp)
    blade(c,(p,r),(p+dp*.48+V(bend),r*.59),(p+dp,.0018),
          n=6,flat=.81,steps=2 if edge else 1,edge=edge)


def crawler_leg(s, side, i, palette, crab, alt):
    dark, shell, ridge, color, light, tip, eye = palette
    a = V((s*.29,-.464+i*.267,.573))
    b = V((s*(.73+.181*sin(i*1.057)),-.832+i*.542,.823+sin(i*1.18)*.224))
    f = V((s*(1.138+.173*sin(i*1.21)),-1.157+i*.754,.006))
    part("leg_"+side+str(i+1),a)
    root = a.lerp(b,.34)+V((s*.045,0,-.064))
    bow = V((s*.117,.07*(i-1.5),.054))
    knee = b.lerp(f,.16)+bow*.62
    ankle = b.lerp(f,.54)+bow
    toe = b.lerp(f,.84)+bow*.53
    w = .104 if (crab or alt) else .091
    blade(dark,(a,.095),(root,.072),(b,.08),(knee,.062),n=8,steps=1)
    blade(shell,(a,.096),(a.lerp(root,.65),.119),(root,.079),ridge=ridge)
    blade(shell,(root,.064),(root.lerp(b,.24),w),(root.lerp(b,.61),w*1.12),
          (b,w*.79),(b+(b-root)*.116,w*.43),ridge=ridge,edge=color)
    blade(color,(b-V((s*.046,0,.022)),w*.66),(b+bow*.23,w*1.11),
          (b.lerp(knee,.61),w*.94),(knee,w*.6),ridge=light)
    blade(dark,(knee,w*.65),(ankle,w*.49),(toe,.033),n=8)
    blade(shell,(knee,w*.83),(knee.lerp(ankle,.28),w*1.08),
          (knee.lerp(ankle,.78),w*.81),(ankle,w*.58),ridge=ridge,edge=color)
    blade(shell,(ankle,.047),(ankle.lerp(toe,.24),.061),(toe,.032),ridge=ridge)
    blade(dark,(toe,.04),(toe.lerp(f,.63)+bow*.14,.025),(f,.003),edge=tip)
    spur(color,b+bow*.26,(s*.155,.045*(i-1),.207 if alt else .156),.061,
         (s*.02,0,0),tip)
    for j in range(4):
        p = knee.lerp(ankle,.19+.22*j)
        spur(ridge,p+V((s*.039,0,.025)),(s*(.104-.009*j),.018,.117-.01*j),
             .033-.004*j,(s*.014,0,-.012),light if j==0 else None)
    for j in range(8):
        p = ankle.lerp(toe,.095+j*.107)
        d = 1 if j%2 else -1
        spur(shell,p+V((s*.017,d*.013,0)),(s*.053,d*.054,.096-.005*j),.013)


def prosoma(palette, crab):
    dark, shell, ridge, color, light, tip, eye = palette
    part()
    rows = [(-.82,.08,.056,.555),(-.783,.205,.138,.56),(-.68,.347,.23,.564),
            (-.48,.409,.269,.56),(-.24,.46,.236,.55),(-.061,.396,.197,.536),
            (.14,.285,.14,.55),(.236,.16,.108,.56)]
    rings = []
    for y,w,h,z in curve(list(map(V,rows)),3):
        ring = []
        for i in range(40):
            a = pi*i/20
            x = sin(a)
            split = .049*abs(x)**.61 if cos(a)>0 else 0
            ring.append((x*w,y,z+h*cos(a)+split))
        rings.append(ring)
    def paint(j,i):
        k = min(i,39-i)
        if k>11 or k==0:
            return dark
        if k==7 or k in (2,3) and j>7:
            return color
        return ridge if k in (1,4,6) else shell
    casing(rings,paint)
    for s,_ in sides:
        def p(x,y,z):
            return V((s*x,y,z))
        for j in range(3):
            y = -.482+.161*j
            blade(shell,(p(.06,y+.128,.788-.024*j),.02),
                  (p(.265,y+.065,.772-.019*j),.079),
                  (p(.405,y,.65),.062),(p(.429,y-.089,.558),.012),
                  ridge=color if j==0 else ridge,flat=.7)
        blade(shell,(p(.015,-.796,.675),.022),(p(.17,-.728,.748),.071),
              (p(.274,-.621,.786),.074),(p(.351,-.441,.836),.008),
              ridge=color,flat=.73)
        for x,y,z,r in ((.068,-.79,.64,.048),(.168,-.755,.676,.039),
                        (.254,-.71,.687,.031),(.333,-.627,.674,.029)):
            gem(dark,p(x,y,z),r*1.43,r,r*1.37,6)
            gem(eye,p(x+.005,y-.025,z),r*.99,r*.75,r*.97,8)
            gem("fff2cc",p(x,y-.025-r*.68,z+r*.32),r*.198,n=4)
        blade(dark,(p(.095,-.655,.555),.102),(p(.135,-.818,.491),.126),
              (p(.151,-.89,.394),.092),(p(.133,-.902,.348),.055),ridge=ridge)
        blade(tip,(p(.143,-.884,.394),.064),(p(.14,-.982,.33),.052),
              (p(.089,-1.011,.249),.032),(p(.022,-.965,.191),.002),n=12)
        for i in range(4):
            spur(shell,p(.218,-.771-.034*i,.495-.025*i),
                 (s*.047,-.085,-.079),.021)
        for j in range(6):
            spur(ridge,p(.19+.016*j,-.727+.012*j,.548),
                 (s*.023,-.112,-.098-.005*j),.014)
        for j in range(5):
            x = .065+.046*j
            blade(ridge,(p(x,-.677+.048*j,.748+.011*j),.022),
                  (p(x+.027,-.588+.046*j,.811+.004*j),.037),
                  (p(x+.052,-.473+.046*j,.865-.013*j),.003),
                  flat=.59,ridge=color if j==2 else shell)
        if not crab:
            blade(shell,(p(.248,-.615,.541),.084),(p(.345,-.772,.498),.069),
                  (p(.371,-.903,.532),.084),(p(.357,-.987,.444),.056),
                  ridge=color)
            blade(dark,(p(.361,-.973,.468),.056),(p(.305,-1.056,.36),.04),
                  (p(.25,-1.044,.315),.002),edge=tip)


def widow(palette, alt):
    dark, shell, ridge, color, light, tip, eye = palette
    rows = [(-.12,.142,.167,.57),(.083,.384,.306,.637),(.326,.532,.438,.744),
            (.619,.593,.494,.815),(.894,.534,.429,.86),(1.104,.36,.313,.837),
            (1.231,.158,.175,.773),(1.271,.036,.044,.728)]
    rings = []
    for j,(y,w,h,z) in enumerate(curve(list(map(V,rows)),6)):
        ring = []
        width = max(.052,min(.644,.069+abs(j-20)*.063,(13-abs(j-20))*.185))
        for i in range(64):
            k = min(i,64-i)
            a = k*width/5 if k<=5 else width+(k-5)*(1.032-width)/5 if k<10 else pi*k/32
            if i>32:
                a = -a
            x = abs(sin(a))
            ripple = sin(j*pi/4-.69*x)*.008
            flank = .116*sin((k-7)*pi/16) if 7<=k<23 else 0
            ring.append((w*sin(a), y-.126*x*w*(1+cos(a))-flank, z+(h+ripple)*cos(a)))
        rings.append(ring)
    def paint(j,i):
        k = min(i,63-i)
        if k>20:
            return dark
        t = abs(j-20)
        if 7<=j<33 and k<5:
            return light if k==0 and t>5 else color
        if 8<=j<36 and 8<k<17:
            phase=j%8
            if 1<=phase<4:
                return light if phase==2 and k>11 else color
            if phase in (0,4):
                return ridge
        return ridge if k in (17,18) else shell
    casing(rings,paint)
    for s,_ in sides:
        for j in range(9,34):
            for k in range(5+j%2,21,3):
                p = V(rings[j][s*k])
                dy = V(rings[j+1][s*k])-V(rings[j-1][s*k])
                da = V(rings[j][s*(k+1)])-V(rings[j][s*(k-1)])
                d = (s*da.cross(dy)).normalized()
                length = .039+.012*cos(j*3+k*7)+.014*sin(k*5-j*7)
                dp = d*(length+.017)+dy.normalized()*.068
                spur(ridge if (j+k)%4==0 else shell,p-d*.017,dp,.012)
        if alt:
            for j in (10,17,24,31):
                p = V(rings[j][s*9])
                blade(shell,(p-V((s*.065,0,.062)),.112),(p,.106),
                      (p+V((s*.089,.056,.118)),.066),
                      (p+V((s*.141,.215,.201)),.002),ridge=color,edge=light)
        p = V((s*.091,1.137,.674))
        blade(dark,(p,.076),(p+V((s*.02,.143,-.042)),.064),
              (p+V((s*.009,.204,-.116)),.017),ridge=ridge)


def chela(s,side,palette,alt):
    dark, shell, ridge, color, light, tip, eye = palette
    def p(x,y,z):
        return V((s*x,y,z))
    a = p(.341,-.491,.514)
    part("arm_"+side,a)
    blade(dark,(a,.121),(p(.51,-.716,.423),.1),(p(.728,-1.16,.493),.108))
    blade(shell,(a,.12),(p(.51,-.687,.417),.147),(p(.575,-.819,.409),.092),
          ridge=color)
    blade(shell,(p(.562,-.783,.402),.089),(p(.629,-.866,.434),.134),
          (p(.712,-1.094,.486),.118),ridge=ridge)
    w = .271 if alt else .212
    blade(shell,(p(.704,-.975,.473),.103),(p(.724,-1.115,.499),w*.89),
          (p(.752,-1.296,.519),w),(p(.809,-1.437,.523),w*.68),
          (p(.902,-1.596,.53),.088),(p(.929,-1.772,.559),.063),
          (p(.828,-1.953,.612),.039),(p(.71,-2.025,.649),.003),
          n=18,flat=.89,ridge=ridge,edge=tip,steps=3)
    blade(color,(p(.625,-1.233,.502),.115),(p(.535,-1.393,.488),.126),
          (p(.476,-1.589,.493),.075),(p(.49,-1.772,.51),.045),
          (p(.583,-1.903,.565),.003),ridge=light,edge=tip,n=14,steps=3)
    for j in range(6):
        y = -1.46-j*.071
        x = [.817,.856,.886,.907,.909,.895][j]
        if j>=2 or not alt and j:
            spur(tip,p(x,y,.526+j*.008),(-s*(.138-.009*j),-.034,.012),.036-.003*j)
        if j<5:
            spur(tip,p([.544,.516,.498,.496,.502][j],y,.499),
                 (s*(.124-.009*j),-.024,0),.034-.003*j)
    for j in range(3):
        x = .675+.09*j
        blade(color,(p(x-.065,-1.066,.611),.017),(p(x,-1.229,.51+w*(.77-.071*j)),.038),
              (p(x+.043,-1.409,.651),.025),(p(.87,-1.585,.584),.007),
              ridge=light)
        spur(shell,p(.742+w*.7,-1.22-.09*j,.541),
             (s*(.199 if alt else .115),-.159,.101),.06,edge=tip)
    if alt:
        blade(shell,(p(.81,-1.166,.529),.137),(p(.952,-1.354,.604),.127),
              (p(1.045,-1.617,.691),.066),(p(1.028,-1.856,.753),.002),
              ridge=color,edge=tip,flat=.713,steps=3)


def scorpion(palette,alt):
    dark, shell, ridge, color, light, tip, eye = palette
    blade(dark,((0,-.277,.519),.325),((0,.231,.536),.458),
          ((0,.632,.586),.351),((0,.911,.791),.17),flat=.66,n=16)
    for j in range(6):
        y = -.158+.153*j
        w = .502-.009*(j-1)**2
        z = .569+.023*j
        rings = []
        for offset,k in [(-.134,.82),(-.073,.99),(.038,1.028),(.096,1),(.11,.93)]:
            ring = []
            for i in range(28):
                a = 2*pi*i/28
                ring.append((sin(a)*w*k,y+offset+.119*abs(sin(a))**1.25,
                             z+cos(a)*w*k*.656+.059*(i==0)))
            rings.append(ring)
        def paint(t,i):
            k = min(i,27-i)
            if t==3 or k>8:
                return dark
            if k in (1,4):
                return light if t==2 else color
            return ridge if t==2 else shell
        casing(rings,paint)
        for s,_ in sides:
            spur(shell,(s*w*.86,y+.044,z+.078),(s*.143,.244,.057),
                 .079,(s*.022,0,.027),color)
            blade(ridge,((s*w*.236,y-.048,z+w*.604),.026),
                  ((s*w*.388,y+.036,z+w*.624),.049),
                  ((s*w*.672,y+.132,z+w*.497),.045),
                  ((s*w*.895,y+.213,z+w*.342),.003),ridge=color,flat=.771)
    for s,side in sides:
        chela(s,side,palette,alt)
    part("tail",(0,.713,.727))
    spine=list(map(V,[(0,.678,.679),(0,1.104,1.074),(.019,1.147,1.541),
                      (.093,.83,1.918),(.162,.431,2.019),(.2,-.081,1.846)]))
    blade(dark,*[(p,.115) for p in spine],n=12)
    for j,(a,b) in enumerate(zip(spine,spine[1:])):
        axis = (b-a).normalized()
        u = axis.cross(V((1,0,0))).normalized()
        rings = []
        for t,r in [(-.075,.086),(.091,.128),(.311,.173),(.657,.182),
                    (.732,.184),(.808,.171),(.937,.115),(1.047,.085)]:
            ring = []
            for i in range(24):
                angle = pi*i/12
                k = 1.115 if i%4==2 else 1
                ring.append(a.lerp(b,t)+(V((1,0,0))*sin(angle)+u*cos(angle))*r*k)
            rings.append(ring)
        def paint(t,i):
            if t in (0,6):
                return dark
            if i%4 in (1,2):
                return light if t==3 else color
            return ridge if t==3 else shell
        casing(rings,paint)
        for s,_ in sides:
            normal = (u+V((s*.8,0,0))).normalized()
            spur(shell,a.lerp(b,.575)+normal*.141,normal*(.151 if alt else .095)+axis*.156,
                 .058,normal*.023,tip)
            lateral = V((s,0,0))
            blade(shell,(a.lerp(b,.193)+lateral*.122,.037),
                  (a.lerp(b,.61)+lateral*.157,.061),
                  (a.lerp(b,.802)+lateral*.179,.039),
                  (a.lerp(b,.953)+lateral*(.263 if alt else .202),.002),
                  ridge=color,edge=tip if alt else ridge,flat=.817)
    blade(shell,(spine[-1]+V((0,.138,.059)),.101),(spine[-1],.172),
          ((.213,-.25,1.761),.148),((.21,-.364,1.634),.071),
          n=16,ridge=color)
    blade(dark,((.21,-.309,1.703),.089),((.21,-.418,1.572),.061),
          ((.21,-.446,1.411),.033),((.209,-.384,1.243),.003),ridge=ridge,edge=tip,n=12)


def scales(point, rows, n, paint, depth):
    """Diamond lattice. Each scale shares its entire edge with its neighbours."""
    start = len(sc.verts)
    for j in range(rows+1):
        for i in range(n):
            sc.verts.append(point(j,2*i+j%2,0))

    def idx(j,i):
        return start+j*n+i%(2*n)//2

    for j in range(1,rows):
        for i in range(1-j%2,2*n,2):
            corners = [idx(j-1,i),idx(j,i+1),idx(j+1,i),idx(j,i-1)]
            mid = len(sc.verts)
            p = point(j,i,depth)
            sc.verts.append(p)
            c = paint(j,min(i,2*n-i))
            k = min(i,2*n-i)
            relief = ((k<14 and rows>100 and j<131)
                      or (n==36 and 2<k<16 and 7<j<38)
                      or (n==19 and rows<100 and k>6))
            if relief:
                for a in corners:
                    sc.verts.append(sc.verts[a].lerp(p,.264)+(p-point(j,i,0))*.506)
            for k in range(4):
                if relief:
                    a,b = mid+(k-1)%4+1, mid+k+1
                    face(c,mid,a,b)
                    face(c,a,corners[k-1],corners[k],b)
                else:
                    face(c,mid,corners[k-1],corners[k])
    for j,d in [(0,1),(rows,-1)]:
        for i in range(j%2,2*n,2):
            face(paint(j,min(i,2*n-i)),idx(j,i),idx(j+d,i+1),idx(j,i+2))
        face(paint(j,0),*range(start+j*n,start+(j+1)*n))


def coil(palette, adder):
    dark, base, sheen, pale, fleck, belly = palette
    part("tail",(0,.156,.357))
    path = [V((-.128,-.393,.362,.129)), V((-.073,-.497,.234,.246))]
    path.extend(V((.854*sin(t),.132-.686*cos(t),.224+.024*sin(t*1.5),
                   .276-.012*t-.039*max(t-3.75,0))) for t in (i*.25 for i in range(1,24)))
    path.extend([V((-.335,-.61,.223,.122)),V((-.342,-.804,.175,.101)),
                 V((-.46,-.971,.161,.079)),V((-.685,-1.018,.211,.053)),
                 V((-.874,-.945,.325,.019)),V((-.906,-.89,.4,.003))])
    spine = list(curve(path,5))
    def point(j,i,r):
        p = spine[j]
        axis = (spine[min(len(spine)-1,j+1)]-spine[max(0,j-1)]).xyz.normalized()
        u = axis.cross(V((0,0,1))).normalized()
        v = u.cross(axis)
        a = pi*i/19
        return p.xyz+(u*sin(a)+v*cos(a))*(p.w*(1+r))
    def paint(j,k):
        if k>=14:
            return belly if k>15 else dark
        if j>114:
            return [dark,pale,base][(j//5)%3]
        d = abs((j+2)%16-8)+k
        if adder:
            d = abs(abs((j+3)%18-9)-k)
        if d<=3:
            return dark
        if d==5 or d==4:
            return pale
        if k>=8 and (j+4)%16<6:
            return fleck if k<11 else dark
        return sheen if (j*3+k*7)%10<3 else base
    scales(point,len(spine)-1,19,paint,.054)


def throat(palette,adder):
    dark, base, sheen, pale, fleck, belly = palette
    part()
    rows = [(.176,-.549,.205,-.011),(.297,-.467,.261,-.054),
            (.507,-.256,.238,-.091),(.776,-.061,.204,-.073),
            (1.026,-.008,.188,-.006),(1.26,-.064,.181,.042),
            (1.443,-.196,.21,.043),(1.609,-.354,.227,0),
            (1.691,-.432,.146,0)]
    spine = list(curve(list(map(V,rows)),5))
    def point(j,i,d):
        z,y,w,x = spine[j]
        a = pi*i/19
        return V((x+w*sin(a)*(1+d),y-w*cos(a)*(1+d),z-.027*cos(a)))
    def paint(j,k):
        if k<5:
            return belly
        if k==5:
            return dark
        if k in (6,7):
            return fleck if j%10<6 else pale
        if (j+k)%12<=3:
            return dark
        return sheen if j%4==1 else base
    scales(point,len(spine)-1,19,paint,.04)
    for j in range(6,36,2):
        z,y,w,x = spine[j]
        rings = []
        for dy,t in [(.038,-1.13),(0,-.89),(-.011,.41),(-.006,.875),(.027,1.15)]:
            ring = []
            for i in range(24):
                a = pi*i/12
                u = sin(a)*.741
                ring.append((x+w*u,y-w*(1-.51*u*u)+dy+.028*(1-cos(a)),
                             z+.043*t+.071*u*u-.025))
            rings.append(ring)
        casing(rings,lambda t,i: fleck if t==0 else belly)
    if adder:
        for s,_ in sides:
            for j in range(14,35,3):
                z,y,w,x = spine[j]
                p = V((x+s*w*.673,y+.044,z))
                size = .18+.102*sin(j*.49)
                blade(base,(p,.068),(p+V((s*.082,.078,.082)),.079),
                      (p+V((s*size,.21,.165)),.039),
                      (p+V((s*size*1.18,.324,.281)),.002),ridge=sheen,edge=pale)
        return
    hood = [(.569,.181,-.167,-.089),(.864,.286,-.04,-.055),
            (1.171,.517,-.045,.009),(1.482,.654,-.13,.044),
            (1.711,.594,-.18,.021),(1.826,.421,-.236,0),(1.83,.104,-.279,0)]
    sections = list(curve(list(map(V,hood)),7))
    def web(j,i,d):
        z,w,y,x = sections[j]
        a = pi*i/36
        u = sin(a)
        ripple = .009*sin(.79*j-5*u*u)
        return V((x+w*u*(1+d),y+u*u*.174-cos(a)*(.125+ripple+d),z-.108*u*u))
    def pattern(j,k):
        front = k<18
        k = min(k,36-k)
        if k>=15:
            return dark if k<18 else fleck
        disk = ((k-9)/4)**2+((j-22)/8.7)**2
        if disk<.146:
            return sheen
        if disk<.742:
            return dark
        if disk<1.268:
            return pale
        if j<17 and (j-k)%8<2:
            return sheen
        if not front and k<3:
            return dark
        return base
    scales(web,len(sections)-1,36,pattern,.007)


def viper_eye(s,palette):
    dark, base, sheen, pale, fleck, belly = palette
    p = V((s*.241,-.817,1.796))
    u = V((s*.673,.724,.181))
    v = V((-s*.116,-.126,.984))
    axis = V((s*.734,-.679,.028))
    for c,w,h,d,r in [("160f20",.103,.067,.029,.012),("ffaf25",.078,.046,.022,.025),
                      ("281522",.014,.047,.009,.044),("fff6c8",.009,.009,.009,.048)]:
        rings = []
        for t in [-1,-.63,0,.56,.9,.996]:
            ring = []
            for j in range(24):
                a = pi*j/12
                k = (1-t*t*.999)**.5
                lid = 1-.31*abs(cos(a))
                offset = v*.019-u*.023 if c=="fff6c8" else V()
                ring.append(p+offset+axis*(r+d*t)+u*(w*k*cos(a))+v*(h*k*sin(a)*lid))
            rings.append(ring)
        casing(rings,lambda j,i: c)


def serpent(adder):
    palette = ("42172d 903248 c54b40 ffad47 c17a37 f3c783" if adder else
               "0b3036 136355 248563 b5d65c bf9144 eec677").split()
    dark, base, sheen, pale, fleck, belly = palette
    coil(palette,adder)
    throat(palette,adder)
    part("head",(0,-.29,1.525))
    upper = [(-1.087,.056,1.765,.034),(-1.067,.131,1.767,.069),
             (-.976,.185,1.77,.094),(-.823,.244,1.774,.124),
             (-.689,.309,1.766,.155),(-.479,.375,1.737,.183),
             (-.333,.327,1.707,.172),(-.185,.144,1.656,.126),(-.164,.069,1.633,.05)]
    jaw = [(-1.006,.076,1.435,.026),(-.96,.143,1.448,.049),
           (-.822,.174,1.474,.061),(-.661,.211,1.521,.068),
           (-.477,.261,1.565,.082),(-.309,.246,1.591,.094),(-.231,.087,1.616,.044)]
    for lower,rows in enumerate((upper,jaw)):
        rings=[]
        for j,(y,w,z,h) in enumerate(curve(list(map(V,rows)),4)):
            ring = []
            for i in range(48):
                a = pi*i/24
                u = sin(a)
                v = cos(a)
                x = w*u*(1+.32*v*v)
                height = v*(1+.419*u*u)
                ring.append((x,y,z+h*height))
            rings.append(ring)
        def paint(j,i):
            k = min(i,47-i)
            if lower:
                return "9f424c" if k<9 else fleck if k==10 else belly
            if k>18:
                return "772437"
            if k>13:
                return belly if j%4 or j<4 else fleck
            if k in (11,12,13) or (k==2 and j>16):
                return dark
            return sheen if k in (6,7) else base
        casing(rings,paint)
        if not lower:
            for j in range(5,27,4):
                for i in range(-4,5,2):
                    def surface(q,k,h):
                        p = V(rings[q][k%48])
                        return p+V((0,0,h))
                    plate = [surface(j,i,-.009),surface(j+1,i+1,-.008),
                             surface(j+3,i+1,-.008),surface(j+5,i,-.008),
                             surface(j+3,i-1,-.008),surface(j+1,i-1,-.008)]
                    center = surface(j+2,i,.019)
                    casing([plate,[v.lerp(center,.18)+V((0,0,.011)) for v in plate],
                            [v.lerp(center,.91) for v in plate]],
                           lambda q,k: sheen if i==0 or q==0 else base)
    blade("521e30",((0,-.416,1.591),.163),((0,-.664,1.596),.133),
          ((0,-.81,1.61),.056),flat=.593)
    for s,_ in sides:
        def p(x,y,z):
            return V((s*x,y,z))
        viper_eye(s,palette)
        blade(base,(p(.122,-.978,1.818),.016),(p(.201,-.844,1.837),.054),
              (p(.263,-.688,1.881),.076),(p(.319,-.493,1.878),.069),
              (p(.274,-.304,1.817),.019),ridge=sheen,n=14,flat=.821)
        blade(dark,(p(.238,-.823,1.771),.028),(p(.314,-.667,1.756),.047),
              (p(.371,-.465,1.705),.046),(p(.303,-.305,1.651),.014),
              ridge=pale)
        gem(dark,p(.13,-1.05,1.816),.027,.026,.022,6)
        arc(sheen,p(.062,-1.053,1.825),p(.126,-1.011,1.834),p(.151,-.959,1.835),.022)
        blade("ae5653",(p(.112,-.947,1.693),.058),(p(.126,-.965,1.661),.054),
              (p(.138,-.984,1.624),.041))
        blade("ffeec5",(p(.132,-.976,1.662),.044),(p(.144,-1.013,1.578),.034),
              (p(.136,-1.027,1.483),.019),(p(.11,-.998,1.391),.001),n=14,steps=3)
        for i in range(6):
            y = -.91+i*.047
            spur("ffeec5",p(.131+i*.016,y,1.693-.007*i),(s*.002,.027,-.089+.005*i),.016)
        if adder:
            blade(sheen,(p(.204,-.736,1.851),.067),(p(.243,-.673,1.919),.074),
                  (p(.296,-.557,2.051),.039),(p(.322,-.472,2.174),.001),
                  ridge=pale,edge=belly)
            for j in range(4):
                spur(base,p(.303,-.579+.048*j,1.781-.042*j),
                     (s*(.136-.008*j),.196,.119-.017*j),.068,edge=sheen)
        blade("de3a43",((.016,-1.209,1.507),.016),
              (p(.047,-1.319,1.513),.011),(p(.097,-1.422,1.557),.001),n=8)
    blade("c72f4e",((0,-.758,1.548),.041),((0,-.966,1.559),.034),
          ((.016,-1.209,1.507),.02),flat=.6)
    save("adder" if adder else "serpent")


def build():
    for name,colors in [
        ("spider","120f1f 2c2439 52405c cf3023 ff8840 ffb975 ffb621"),
        ("brood","120f22 302340 594475 9453b2 e3baff bca1ff 6bf8ee"),
        ("scorpion","231622 69312a 9a4930 c35926 f7a94f 261729 ffb82e"),
        ("sandstalker","291b2b 935132 b77940 e0a447 ffe098 ffe1aa bfff59"),
    ]:
        palette = colors.split()
        crab = name in ("scorpion","sandstalker")
        alt = name in ("brood","sandstalker")
        prosoma(palette,crab)
        if crab:
            scorpion(palette,alt)
        else:
            widow(palette,alt)
        for s,side in sides:
            for i in range(4):
                crawler_leg(s,side,i,palette,crab,alt)
        save(name)
    serpent(False)
    serpent(True)
