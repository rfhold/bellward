"""Bellward drakes. Coordinates are in the large dragon's bind pose."""

from math import cos, sin, pi
import sculpt as sc
from sculpt import V, part, face, curve, fabric, sides, loft


skins = {
    # Hide, scute, edge, shadow, throat, keel, horn, point, eye, membrane.
    "dragon": "802338 ad3631 d35832 391e30 ba5b26 f1a64a 563243 f3cc8f ffc124 7d1c31 b63021 df4c23 f36626",
    "frost": "214377 326895 5798bc 152746 74bdd9 b5f4f5 427fa9 dbfcff 7effff 275893 458dbb 72cbe2 9fe6f3",
    "wyvern": "2d405f 415676 647899 161d33 9e7447 e6c586 313043 d4bb91 ff8d16 591833 8c1d32 c93a2e e95431",
    "barbtail": "44254f 683862 97517c 25172f c47931 fdd260 763e3e fdc458 e9ff61 47204e 783774 a34d86 c96c95",
}
black, tooth = "150f1e", "ffe5b5"


def shade(a,b,t):
    return bytes(round(x+(y-x)*t) for x,y in zip(bytes.fromhex(a),bytes.fromhex(b))).hex()


def rings(rows, tint):
    for j, row in enumerate(rows):
        start = len(sc.verts)
        n = len(row)
        sc.verts.extend(row)
        if not j:
            face(tint(0, 0), *range(start, start+n))
        else:
            for i in range(n):
                a, b = start+i, start+(i+1)%n
                face(tint(j-1, i), a-n, b-n, b, a)
    face(tint(j-1, n//2), *range(start, start+n))


def sections(data, steps=2):
    return list(curve([V(row) for row in data], steps))


def blade(color, *path, flat=1, n=8, steps=2, axis=(0,0,1), tip=None, fluted=False):
    """Tapered ridges and hooks with an elliptic, fluted cross section."""
    spine = sections(path, steps)
    rows = []
    for j, p in enumerate(spine):
        t = (spine[min(j+1,len(spine)-1)]-spine[max(0,j-1)]).xyz.normalized()
        if j:
            u = previous.rotation_difference(t) @ u
        else:
            u = V(axis).cross(t)
            if u.length < .1:
                u = V((0,1,0)).cross(t)
            u.normalize()
        v = t.cross(u)
        previous = t
        rows.append([p.xyz+p.w*(u*(flat*cos(a))+v*sin(a))*
                     (1+(.098*cos(6*a)+.045*sin(j*2.17) if fluted else .046*cos(4*a)))
                     for a in (2*pi*i/n for i in range(n))])
    def tint(j, i):
        if not tip:
            return color
        if fluted:
            age=(j+1.39*cos(6*pi*i/n)-6)/12
            return shade(color,tip,min(1,max(0,round(age*6)/6)))
        return tip if j+.45*cos(4*pi*i/n) >= .45*(len(rows)-1) else color
    rings(rows, tint)


def shield(c, center, length, width, height):
    """Overlapping keeled scale in a local tangent plane."""
    contour = [(-.62,0),(-.37,-.77),(.05,-1),(.56,-.58),(1,0),(.56,.58),(.05,1),(-.37,.77)]
    loft(c, [[center+length*(a*k+d)+width*b*k+height*(h-.35*abs(b))
              for a,b in contour] for k,d,h in ((.87,0,-1),(1,0,.45),(.51,.24,.93))])


def skull():
    part("head", (0,-1.712,2.418))
    # Stations from the rostrum to the occiput. The teeth must clear the jaw blend zone.
    upper = [(3.201,.052,2.367,2.48),(3.151,.161,2.377,2.565),
             (3.04,.222,2.421,2.626),(2.89,.235,2.413,2.619),
             (2.70,.213,2.382,2.615),(2.52,.254,2.402,2.684),
             (2.34,.319,2.385,2.785),(2.186,.365,2.329,2.857),
             (1.99,.422,2.262,2.889),(1.786,.377,2.205,2.851),
             (1.596,.231,2.368,2.746),(1.501,.088,2.514,2.642)]
    lower = [(3.142,.031,2.023,2.108),(3.061,.149,1.985,2.146),
             (2.927,.192,1.976,2.137),(2.683,.198,1.997,2.163),
             (2.436,.225,2.023,2.172),(2.235,.285,2.064,2.237),
             (2.046,.351,2.099,2.321),(1.871,.329,2.168,2.432),
             (1.738,.147,2.287,2.47)]
    profile = [(0,0),(.41,0),(.75,.018),(.918,.036),(1,.131),
               (.98,.32),(.894,.578),(.733,.796),(.399,.948),(0,1)]
    outline = profile+[(-x,z) for x,z in profile[-2:0:-1]]
    for mandible, data in enumerate((upper,lower)):
        def paint(j,i):
            i = min(i,17-i)
            if j==0: return throat if mandible else hide
            if i<2: return "611831"
            if i==2: return black
            if mandible: return keel if i>5 else throat
            return scale if i==3 or i>6 else hide
        rings([[V((x*w,-y,hi-z*(hi-lo) if mandible else lo+z*(hi-lo))) for x,z in outline]
               for y,w,lo,hi in sections(data,3)], paint)
    blade("a8313c",(0,-2,2.22,.256),(0,-2.381,2.17,.171),(0,-2.654,2.164,.14),
          (0,-2.947,2.143,.087),(0,-3.035,2.132,.01),flat=.25,axis=(1,0,0),n=12)
    for s,_ in sides:
        def ridge(c, *data, **options):
            blade(c,*[(s*x,-y,z,r) for x,y,z,r in data],**options)
        for i in range(10):
            y = 3.114-.089*i
            x = [.115,.166,.18,.177,.17,.169,.184,.209,.23,.251][i]
            z = [2.416,2.443,2.445,2.426,2.411,2.403,2.417,2.42,2.416,2.401][i]
            r = .036 if i in (1,2,7) else .026
            # Jaw weights interpolate across z 2.1834..2.3314.
            h = [.084,.124,.111,.093,.078,.069,.073,.103,.079,.063][i]
            ridge(tooth,(x,y,z,r),(x+.009,y-.01,z-.47*h,r*.64),
                  (x+.004,y-.036,z-h,.002),n=7)
            if i==9:
                continue
            y-=.046
            z=2.115+i*.005
            x=.104+.006*i+.004*max(i-5,0)**2
            h=min(.722*h,2.204-z)
            ridge(tooth,(x,y,z,r*.762),(x+.008,y-.008,z+.52*h,r*.48),
                  (x,y-.038,z+h,.002),n=6)
        # Flared nasal openings.
        ridge(black,(.107,3.151,2.55,.006),(.15,3.085,2.582,.041),(.194,2.979,2.56,.006),flat=.75)
        ridge(edge,(.062,3.169,2.527,.009),(.117,3.101,2.609,.026),
              (.173,2.985,2.601,.029),(.195,2.886,2.546,.005))
        ridge(scale,(.129,3.083,2.479,.017),(.196,2.941,2.53,.038),
              (.174,2.727,2.529,.027),(.25,2.417,2.703,.053))
        # Recessed, sloping lids. Eye surface and slit share the same tangent frame.
        p = V((s*.294,-2.34,2.641))
        u, v, normal = V((s*.585,.811,.252)), V((0,0,1)), V((s*.811,-.585,0))
        def lens(c,origin,width,height,depth):
            loft(c, [[origin+normal*d+k*(u*(width*cos(a))+v*(height*sin(a)))
                      for a in (2*pi*i/16 for i in range(16))]
                     for k,d in ((.8,-.022),(1,0),(.81,depth*.72),(.36,depth))])
        lens(black,p,.128,.065,.023)
        lens(iris,p+normal*.018,.062,.049,.018)
        lens(black,p+normal*.033,.014,.049,.008)
        lens("fffada",p+normal*.039-u*.017+v*.018,.011,.011,.003)
        ridge(scale,(.163,2.577,2.61,.017),(.222,2.446,2.678,.042),
              (.325,2.291,2.724,.073),(.39,2.097,2.818,.104),(.478,1.842,2.923,.009),flat=1.27,n=12)
        ridge(edge,(.184,2.548,2.642,.005),(.255,2.432,2.708,.022),
              (.334,2.303,2.779,.031),(.422,2.015,2.9,.006))
        ridge(scale,(.21,2.451,2.593,.016),(.293,2.321,2.574,.039),
              (.39,2.134,2.63,.067),(.51,1.892,2.74,.006))
        for i in range(3):
            z = 2.637-i*.141
            x = .667+.088*i if frost or barb else .618-.032*i
            ridge(scale,(.251,2.251,z-.056,.051),(.392,2.03,z,.113),
                  (.49,1.841,z+.014,.088),(x,1.512+i*.055,z+.191-i*.147,.004),
                  flat=.727,tip=point if frost or barb else horn)
        ridge(throat,(.158,2.689,2.07,.033),(.222,2.365,2.112,.058),(.331,2.071,2.226,.097),
              (.386,1.86,2.251,.062),(.456,1.696,2.193,.003),tip=point)
        ridge(hide,(.089,3.08,2.103,.012),(.174,2.928,2.118,.019),
              (.189,2.625,2.141,.018),(.247,2.343,2.182,.029),(.286,2.216,2.241,.015))
        crown = {
            "dragon":[(.401,1.762,3.021,.161),(.601,1.406,3.138,.111),(.628,1.133,3.249,.066),(.55,.976,3.544,.004)],
            "frost":[(.352,1.821,3.111,.146),(.465,1.64,3.362,.088),(.478,1.483,3.594,.045),(.435,1.324,3.816,.004)],
            "wyvern":[(.37,1.766,2.972,.132),(.524,1.504,3.008,.083),(.601,1.272,2.99,.052),(.791,.839,3.094,.004)],
            "barbtail":[(.403,1.886,3.063,.15),(.672,1.745,3.183,.119),(.836,1.529,3.355,.066),(.749,1.439,3.615,.004)],
        }[species]
        ridge(horn,(.164,2.288,2.708,.081),(.248,2.052,2.855,.164),
              *crown,tip=point,n=18 if wyvern else 24,steps=5,fluted=True)
        if frost or barb:
            ridge(horn,(.324,2.014,2.721,.108),(.506,1.708,2.913,.135),
                  (.697,1.505,3.05,.072),(.958,1.169,3.257,.003),tip=point,n=10)
        for i in range(6):
            x=[.223,.222,.208,.213,.242,.288][i]
            shield(scale,V((s*x,-2.95+i*.106,2.484+.01*cos(i*1.7))),
                   V((s*.006,.099,-.027)), V((0,.011,.047)), V((s*.023,0,0)))
    for i,(y,z,r) in enumerate([(2.77,2.614,.055),(2.6,2.641,.087),(2.435,2.721,.115),
                                (2.265,2.812,.146),(2.07,2.878,.139),(1.875,2.871,.104)]):
        shield(scale if i%2 else edge,V((0,-y,z)),V((0,.144,.049)),V((r,0,0)),V((0,0,.052)))
    if not wyvern:
        blade(horn,(0,-3.011,2.556,.088),(0,-3.024,2.661,.068),
              (0,-2.97,2.839 if frost else 2.763,.003),flat=.71,axis=(0,1,0),tip=point)
    else:
        blade(scale,(0,-2.35,2.718,.086),(0,-2.025,2.888,.167),
              (0,-1.703,3.124,.11),(0,-1.198,3.269,.003),flat=.57,tip=edge)
    blade(throat,(0,-3.084,2.074,.075),(0,-2.876,1.994,.094),
          (0,-2.663,1.901,.058),(0,-2.398,1.869,.004),tip=point)


def mantle():
    part()
    # Paired dorsal and ventral contours, sampled together to carry the scute rows.
    spine = sections([(-1.708,2.771,-2.003,2.219),(-1.486,2.792,-1.967,2.135),
                      (-1.267,2.681,-1.849,2.011),(-1.102,2.511,-1.726,1.819),
                      (-.947,2.291,-1.615,1.576),(-.749,2.107,-1.461,1.303),
                      (-.527,2.012,-1.242,1.039),(-.283,1.96,-.936,.803),
                      (.003,1.882,-.531,.659),(.289,1.81,-.131,.712),
                      (.563,1.768,.301,.826),(.83,1.696,.692,.805),
                      (1.035,1.539,.883,.773),(1.19,1.32,1.031,.691)],4)
    radius = sections([(r,0) for r in (.295,.313,.304,.299,.336,.405,.515,.608,
                                        .631,.545,.506,.475,.401,.289)],4)
    def at(i,a,h=0):
        yd,zd,yv,zv = spine[i]
        r = radius[i].x*(.88 if wyvern else 1)
        k = .5-.5*cos(a)
        return V((r*sin(a)*(1+.113*cos(a)),yd+(yv-yd)*k,zd+(zv-zd)*k))+h*V(
            (sin(a),cos(a)*(yd-yv),cos(a)*(zd-zv))).normalized()
    rings([[at(i,j*pi/16) for j in range(32)] for i in range(len(spine))],
          lambda j,i: throat if 12<=i<=19 else shadow if i==11 or i==20 else hide)
    for i in range(2,50,3):
        # V-shaped overlapping throat plates.
        w=.74-.13*max(0,sin(i*.168-3.54))
        fabric([[at(i+j+(0 if abs(k)>2 or j==-1 else 1),pi+k*w/6,h*(1-.014*k*k))
                 for k in range(-6,7)] for j,h in [(-1,.008),(0,.037),(1,.063),(2,.058)]],
               lambda k,j: keel if 1<=k<=10 and j else throat,
               (0,.067 if i<25 else 0,.055))
    for i in range(3,51,3):
        p = at(i,0,-.091)
        size = .28+.109*cos(i*.127)+(.21 if frost else .035)
        if wyvern: size *= .72 if i%2 else 1
        blade(horn if not frost else scale,(*p,.089),
              (*(p+V((0,size*.32,size*.507))),.087),
              (*(p+V((0,size*.88,size*.946))),.039),
              (*(p+V((0,size*1.429,size*1.062))),.003),flat=.746,tip=point if frost or barb else edge)
    for s,_ in sides:
        for row in range(5):
            a = s*(.326+row*.419)
            for i in range(2+row%2,51 if row<2 else 32,3):
                p = at(i,a)
                u = (at(i+2,a)-at(i-2,a))*.554
                v = (at(i,a+.29)-at(i,a-.29))*.489
                n = (at(i,a,.042)-p)
                shield(edge if row==1 and i%5==0 else scale if row<4 else hide,
                       p,u+v*s*.17,v,n)
                if row==2 and i<25 and i%2:
                    blade(hide,(*p,.064),(*(p+u*.66+n*1.47),.059),
                          (*(p+u*1.95+n*2.97),.002),tip=point if barb or frost else horn)


def tail():
    part("tail",(0,.756,1.169))
    path = sections([(0,.469,1.304,.42),(0,.756,1.208,.468),(.075,1.2,.91,.381),
                     (.149,1.668,.644,.282),(.768,2.231,.396,.204),(1.56,2.428,.467,.136),
                     (2.252,2.272,.902,.081),(2.513,1.78,1.392,.018)],7)
    def at(i,a,h=0):
        p = path[i]
        t = (path[min(len(path)-1,i+1)]-path[max(0,i-1)]).xyz.normalized()
        x = t.cross(V((0,0,1))).normalized()
        z = x.cross(t)
        return p.xyz+(sin(a)*x+cos(a)*z)*(p.w+h)
    rings([[at(i,j*pi/10) for j in range(20)] for i in range(len(path))],
          lambda j,i: throat if 8<=i<12 else hide)
    for i in range(7,46,3):
        r=path[i].w
        for k in range(-2,3):
            a=k*.706
            u=(at(i+2,a)-at(i-2,a))*.57
            v=(at(i,a+.458)-at(i,a-.458))*.5
            p=at(i,a)
            up=at(i,a,.012+r*.13)-p
            shield(scale if k else edge,p,u,v,up)
            if k==0 or barb and abs(k)==2:
                blade(horn,(*p,.03+r*.161),(*(p+up*2+u*.56),.023+r*.102),
                      (*(p+up*(8 if barb else 5)+u*1.69),.002),flat=.65,tip=point if barb or frost else edge)
    for s in (-1,0,1):
        p=path[41].xyz
        q=path[46].xyz
        end=path[-1].xyz
        blade(horn, (*p,.07),(*(q+V((s*.103,.021,0))),.121 if not s else .074),
              (*(end+V((s*.123,.131*abs(s),-.094*abs(s)))),.07 if not s else .035),
              (*(end+V((s*.282,-.367+.421*abs(s),.21-.126*abs(s)))),.003),tip=point,flat=.67)
    if barb:
        for i in range(7):
            a=i*2*pi/7
            d=V((cos(a),sin(a)*.723,sin(a)*.691))
            p=path[43].xyz
            blade(horn, (*p,.113),(*(p+d*.182+V((0,-.049,.051))),.098),
                  (*(p+d*.383+V((0,.083,-.074))),.043),
                  (*(p+d*.51+V((0,.312,-.215))),.003),tip=point)


def limb(s, side, front):
    # The hock folds back over the heel. Keep muscle volume to the outside of the knee.
    if front:
        part("arm_"+side,(s*.484,-.669,1.396))
        x,y=.845,-1.243
        mass=[(1.751,.46,-.672,.064,.11),(1.582,.545,-.703,.226,.308),
              (1.359,.616,-.705,.295,.341),(1.123,.694,-.696,.262,.298),
              (.885,.781,-.632,.188,.239),(.761,.819,-.704,.221,.265),
              (.615,.851,-.836,.207,.292),(.482,.868,-1.024,.179,.284),
              (.321,.856,-1.182,.142,.176)]
    else:
        part("leg_"+side,(s*.408,.471,1.284))
        x,y=.764,.507
        mass=[(1.619,.398,.481,.079,.162),(1.514,.476,.458,.247,.361),
              (1.274,.593,.371,.338,.437),(1.062,.697,.228,.319,.439),
              (.871,.747,.091,.253,.381),(.717,.753,.049,.221,.291),
              (.587,.764,.202,.208,.331),(.451,.767,.467,.166,.294),
              (.343,.769,.594,.121,.172)]
    mass += [(.238,x,y,.154,.178),(.147,x,y-.084,.208,.252),
             (.057,x,y-.146,.214,.264),(.006,x,y-.134,.166,.214)]
    rows=[]
    for (z,cx,cy,w),(d,_) in zip(sections([m[:4] for m in mass]),sections([(m[4],0) for m in mass])):
        row=[]
        for i in range(18):
            a=pi*i/9
            t=1+.064*sin(3*a+z*4)
            row.append(V((s*(cx+w*cos(a)*t),cy+d*sin(a)*t,z)))
        rows.append(row)
    rings(rows,lambda j,i: shadow if j>=18 else hide)
    for i in range(3,18,2):
        for j in (0,15,12):
            u=(rows[i+2][j]-rows[i-2][j])*.421
            v=(rows[i][j+1]-rows[i][j-1])*.78
            p=rows[i][j]
            n=v.cross(u).normalized()*(-.044*s)
            shield(scale if i<12 else hide,p,u,v,n)
    bx,by,bz=mass[5][1],mass[5][2],mass[5][0]
    direction=1 if front else -1
    blade(horn,(s*bx,by,bz-.104,.111),(s*(bx+.087),by+.189*direction,bz+.017,.12),
          (s*(bx+.162),by+.336*direction,bz+.108,.053),
          (s*(bx+.187),by+.441*direction,bz+.246,.003),tip=point)
    for i in [-1,0,1]:
        def toe(k,h,r):
            return (s*(x+i*(.081+.253*k)+.047*k), y-k*(1-.17*abs(i)),h,r)
        blade(hide,toe(.069,.131,.089),toe(.244,.123,.112),toe(.337,.092,.089),
              toe(.427,.115,.103),toe(.507,.082,.074),toe(.536,.059,.024),flat=.93,n=10)
        blade(horn,toe(.461,.095,.073),toe(.566,.126,.067),toe(.67,.094,.043),
              toe(.744,.008,.003),flat=.76,tip=point,n=9)
        for k in (.271,.402):
            shield(scale,V(toe(k,.209,.0)[:3]),V((s*i*.02,-.078,-.013)),
                   V((.066,s*i*.021,0)),V((0,0,.024)))
    blade(horn,(s*x,y+.064,.163,.065),(s*(x+.044),y+.216,.169,.059),
          (s*(x+.071),y+.307,.121,.041),(s*(x+.053),y+.33,.031,.003),tip=point)


def wing(s,side):
    root = V((s*.379,-.454,1.628))
    wrist = V((s*1.88,-1.352,3.183))
    part("wing_"+side,root)
    # First and last curves are the folded elbow and leading edge.
    def finger(tip,bend):
        x,y,z=tip
        a,b,c=bend
        return V((s*x,y,z)), V((s*a,b,c))
    rays=[(root,V((s*.089,.268,-.006))),
          finger((.396,.71,1.379),(.02,.075,.17)),
          finger((1.306,2.009,1.076),(.098,.149,.185)),
          finger((2.284,1.829,1.162),(.198,.047,.204)),
          finger((3.172,1.122,1.302),(.26,.032,.187)),
          finger((3.779,-.014,1.348),(.254,-.304,.442))]
    if frost:
        rays[2]=finger((1.441,1.824,1.269),(.085,.061,.27))
        rays[4]=finger((2.957,1.364,1.383),(.266,.035,.182))
    if wyvern:
        rays[2]=finger((1.151,1.791,1.12),(.108,.102,.196))
        rays[3]=finger((2.165,1.589,1.21),(.138,.024,.265))
        rays[-1]=finger((3.894,.106,1.347),(.276,-.308,.472))
    if barb:
        rays[3]=finger((2.197,1.945,1.05),(.237,.005,.218))
        rays[-1]=finger((3.756,.347,1.302),(.363,-.409,.465))
    def ray(i,t):
        end,bend=rays[i]
        return wrist.lerp(end,t)+bend*sin(pi*t)
    def sail(i,u,t):
        wave=sin(u*pi)
        inset=.255 if barb else .163 if wyvern else .209
        k=t-(inset if i>0 else .022)*wave*t**3
        p=ray(i,k).lerp(ray(i+1,k),u)
        p.z+=sin(t*pi)*(.166*wave+.019*sin(5*pi*u))+.022*wave*t
        return p
    # Follow the arc of the light through each panel. The two thin folds frame
    # the broad central lobe, fading to the opaque ribs and trailing hem.
    rows=[.021,.097,.184,.27,.37,.465,.56,.66,.75,.826,.893,.947,.982,1]
    for i in range(len(rays)-1):
        def strip(t):
            w=(sin(t*pi)**.56)*.47 + .02
            knots=[0,.049,.5-.843*w,.5-.616*w,.5-.523*w,.5-.263*w,.5]
            return [sail(i,u,t) for u in knots+[1-k for k in knots[-2::-1]]]
        def tint(j,k):
            d=min(j,11-j)
            if k==12 or d==0: return web[0]
            if k<=1 or k==11 or d==1: return web[1]
            return web[3 if d>=4 and 4<=k<=9 else 2]
        fabric([strip(t) for t in rows],tint,(0,0,-.019))
        if i>0:
            for u in (.221,.765):
                blade(web[1],*[(*sail(i,u+(u-.5)*.45*(.6-t),t),.013-.009*t)
                               for t in rows[1:-1]],n=5,steps=1)
            blade(web[0],*[(*sail(i,j/16,1),.016) for j in range(17)],n=6,steps=1)
    for i,(end,bend) in enumerate(rays):
        if i==0:
            sizes=[.127,.108,.092,.124,.141,.124,.158,.207,.214,.192,.137]
        elif i==len(rays)-1:
            sizes=[.123,.114,.088,.071,.069,.086,.065,.043,.031,.023,.018]
        else:
            sizes=[.073,.061,.048,.037,.033,.038,.029,.025,.017,.015,.011]
        blade(hide if i==0 else shadow,*[(*ray(i,j/10),r) for j,r in enumerate(sizes)],
              steps=2 if i==0 else 1,n=12 if i==0 else 8)
        if i>=2:
            d=(end-ray(i,.9)).normalized()
            if frost or barb:
                blade(horn,(*ray(i,.88),.034),(*end,.061),
                      (*(end+d*.141+V((s*.021,0,-.032))),.05),
                      (*(end+d*.308+V((s*.03,0,-.127))),.002),tip=point)
            else:
                blade(horn,(*ray(i,.933),.027),(*end,.038),
                      (*(end+d*.104+V((s*.021,0,-.032))),.021),
                      (*(end+d*.171+V((s*.03,0,-.127))),.002),tip=point)
    for j in range(9):
        t=.183+.084*j
        p=ray(0,t)+V((0,-.093-.071*t,.041))
        shield(scale if j%2 else hide,p,V((s*.143,-.102,.108)),V((s*.094,0,-.086)),V((0,-.061,.044)))
        if j in (2,5,8):
            blade(horn,(*p,.071),(*(p+V((s*.072,-.092,.065))),.054),
                  (*(p+V((s*.141,-.251,.132))),.003),tip=point)
    blade(horn,(*ray(0,.11),.116),(*wrist,.136),(s*1.841,-1.521,3.355,.089),
          (s*1.827,-1.72,3.422,.046),(s*1.819,-1.857,3.361,.002),tip=point,n=11)


def build():
    global species, frost, wyvern, barb, hide, scale, edge, shadow, throat, keel, horn, point, iris, web
    for species, palette in skins.items():
        hide, scale, edge, shadow, throat, keel, horn, point, iris, *web = palette.split()
        frost = species=="frost"
        barb = species=="barbtail"
        wyvern = species=="wyvern" or barb
        skull()
        mantle()
        tail()
        for s,side in sides:
            limb(s,side,False)
            if not wyvern:
                limb(s,side,True)
            wing(s,side)
        if wyvern:
            for pivot, points, _, _ in sc.parts.values():
                pivot *= .718
                for p in points:
                    p *= .718
        sc.save(species)
