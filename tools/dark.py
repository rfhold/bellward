"""Undead court, plague dead, ossuary guards and bell spirits."""
from math import exp

import sculpt as sc
from sculpt import (V, Matrix, pi, sin, cos, part, face, loft, shape, sweep, gem,
                    profile, rod, panel, fabric, arc, lock, sides, circle, save)
from portrait import head_mesh


ebony, jet, claret, crimson = "21192a", "141322", "681631", "ae1837"
brass, gilt, copper, pearl = "c88949", "ffdb88", "865336", "fff2d1"
leather, russet, wool, coal = "37212a", "704032", "343750", "212339"
steel, silver, jade, rot = "52657a", "b8c9d1", "207970", "bddd50"
ivory, ochre, socket = "e3c994", "a98860", "180f1c"


def ring(c, a, b, r):
    profile(c, a, b, (0,r*.94), (.24,r), (.8,r), (1,r*.94), n=6)


def trim(c, *points, r=.006):
    sweep(c,*[(p,r) for p in points],n=4)


def fin(c, a, b, d, r):
    sweep(c,(a,r*.7),(V(a).lerp(V(b),.58),r),(b,r*.84),(d,.001),n=5)


def folded(c, rows, depth, waves=10, tear=0, edge=None):
    """Pleats fan out from the waist and break at the hem."""
    rings=[]
    for z,w,d,y,t in rows:
        loop=[]
        for i in range(64):
            a=i*pi/32
            ripple=cos(waves*a+.4*sin(5*a)+t*sin(3*a))
            u=t*depth*(ripple+.27*sin(2*waves*a+.3))
            drop=tear*t**4*(.52*sin(5*a)+.38*cos(13*a)+.21*sin(23*a)-.5*abs(cos(7*a)))
            loop.append(((w+u)*sin(a),y-(d+u)*cos(a),z+drop))
        rings.append(loop)
    loft(c,rings)
    if edge:
        sc.colors[-65:-1]=[edge]*64


def cape(z,length,width,c,lining,ragged):
    part("cape",(0,.16,z))
    def point(i,t):
        a=i/28
        x=width*(a*(.74+.79*t)+.27*sin(3*t)*t+.14*t*t)
        y=.164+t*(1.19-.3*t)-a*a*(.13+.23*t)
        y+=(.027+.057*t)*cos(16*a+t*sin(7*a))
        y+=.034*t*sin(33*a+.3)
        scallop=.074*abs(sin(6.28*a))+.125*a*a
        if ragged:
            scallop+=.092*cos(25*a)+.046*sin(50*a)+.075*sin(10*a)
        return (x,y,z-length*t-.088*a*a*(1-t)+t**4*scallop)
    rows=[0,.074,.18,.32,.48,.66,.8,.91,.969,.99,1]
    fabric([[point(i,t) for i in range(-28,29)] for t in rows],
           lambda i,j: lining if i in (0,1,54,55) or j>=8 else c,(0,-.013,0))
    part()


def badge(pos,r,c):
    x,y,z=pos
    for offset,size,color in ((0,1,brass),(-.008,.79,jet),(-.013,.62,c)):
        panel(color,[(x+r*size*a,y+offset,z+1.44*r*size*b)
                     for a,b in ((0,1),(.8,.16),(.65,-.4),(0,-1),(-.65,-.4),(-.8,.16))],
              (0,.016,0))
    gem(gilt,(x-.14*r,y-.015,z+.25*r),.11*r,n=4)


def joints(s,side,node,*coords):
    points=[V((s*x,y,z)) for x,y,z in coords]
    part(node+"_"+side,points[0])
    return points


def reach(g,s,skin,nail,scale=1):
    def p(x,y,z):
        return g+V((s*x,y,z))*scale
    sweep(skin,(p(0,.077,0),.039*scale),(p(0,.02,.002),.057*scale),
          (p(0,-.053,-.009),.052*scale),(p(0,-.082,-.015),.031*scale),n=6)
    for i in range(4):
        x=(i-1.5)*.029
        k=abs(i-1)
        a=p(x*.52,.03,.031)
        b=p(x,-.061+.007*k,.022-.008*k)
        d=p(1.42*x,-.121+.016*k,.007-.014*k)
        e=p(1.63*x,-.145+.018*k,-.047-.009*k)
        f=p(1.57*x,-.143+.017*k,-.078)
        sweep(skin,(a,.009*scale),(b,.018*scale),(d,.014*scale),
              (e,.012*scale),(f,.007*scale),n=4)
        fin(nail,e,f,p(x*1.41,-.119+.019*k,-.109),.009*scale)
    sweep(skin,(p(-.021,.025,-.008),.029*scale),(p(-.062,-.018,-.021),.025*scale),
          (p(-.086,-.074,-.046),.016*scale),(p(-.071,-.102,-.069),.009*scale),n=5)


def clutch(g,s,c):
    gem(c,g+V((s*.027,.016,0)),.042,.044,.062,6)
    for i in range(4):
        def pt(x,y,z=0):
            return g+V((s*x,y,.043-i*.028+z))
        sweep(c,(pt(.028,.035),.016),(pt(.052,-.012),.017),
              (pt(.028,-.045),.015),(pt(-.015,-.042),.015),(pt(-.033,-.02,-.005),.009),n=4)
    sweep(c,(pt(.02,.023,.1),.025),(pt(-.031,.012,.097),.021),
          (pt(-.048,-.027,.077),.017),(pt(-.019,-.048,.053),.012),n=5)


def clothed_leg(s,side,dead,skin):
    a,b,g=joints(s,side,"leg",*((.166,0,.65),(.206,-.112,.367),(.246,.126*s,.138))
                 if dead else ((.132,0,.746),(.183,-.051,.416),(.206,.051,.11)))
    profile(leather if dead else coal,a,b,(-.23,.069),(.06,.108),(.31,.103),
            (.74,.076),(.84,.081),(.94,.071),(1.09,.057))
    c=skin if dead else leather
    profile(c,b,g,(-.1,.053),(.09,.069),(.31,.074),(.5,.065),(.79,.043),(1.1,.05))
    for t,r in ((.13,.079),(.21,.078),(.81,.056)):
        ring(russet if dead else ebony,b.lerp(g,t-.045),b.lerp(g,t+.04),r)
    if not dead:
        ring(brass,b.lerp(g,.105),b.lerp(g,.126),.081)
    x,y,z=g
    for top in (False,True):
        loops=[]
        for t,w,h in [(-.205,.01,.043),(-.189,.046,.059),(-.13,.067,.071),
                      (-.079,.063,.095),(-.031,.059,z+.029),(.022,.059,z+.042),(.066,.037,.11)]:
            loops.append([(x+w*u-.13*t*s,y+t,.022+(h-.022)*(.5+.5*v) if top else .014*(1+v))
                          for u,v in circle(16)])
        loft(leather if top else jet,loops)
    ring(russet if dead else leather,g-V((0,0,.033)),g+V((0,0,.022)),.063)


def portrait(lady=False,dead=False,plague=False):
    skin=("a4a052" if plague else "87a178") if dead else ("e4ced5" if lady else "cab8c7")
    hair=("42292e" if dead else "231729" if not lady else "e9d7ba")
    points,quads,eye=head_mesh("elder" if dead else "female" if lady else "male")
    start=len(sc.verts)
    for p in points:
        x,y,z=p
        if dead:
            # Draw down the jaw, hollow the cheeks and break the nose.
            p.z-=.031*min(1,max(0,(.058-z)*155))*min(1,max(0,(-y-.04)*12))
            p.y+=.018*exp(-((abs(x)-.064)/.028)**2-((z-.077)/.03)**2)
            if y<-.14 and .08<z<.118:
                p.x+=.009
        if y<-.09:
            p.z+=.007*(abs(x)-.035)/.03*exp(-((z-.148)/.028)**2)
        sc.verts.append(p)
    for q in quads:
        x,y,z=sum((points[i] for i in q),V())/len(q)
        c=skin
        if y<-.108:
            d=((abs(x)-eye.x)/.034)**2+((z-.149-.2*(abs(x)-.035))/.022)**2
            if d<(1.0 if dead else .69):
                c="404234" if dead else "976f81"
            if d<(.46 if dead else .25):
                c=socket if dead else "522c42"
            if (z-(.042 if dead else .065 if lady else .058))**2+.18*x*x<(.017 if dead else .01)**2:
                c="4a2829" if dead else claret
            if dead and (.007>abs(z-.109-1.35*(x+.064))) and x<-.018:
                c="653634"
        face(c,*(start+i for i in q))
    for s,_ in sides:
        x=s*eye.x
        gem("f7dbba" if not dead else "d4eb9c",(x,-.11,.15),.021,.022,.019)
        gem(rot if dead else "ed331d",(x,-.132,.15),.008,.003,.008)
        gem(socket,(x,-.135,.15),.003,.001,.006)
        gem(pearl,(x-.002,-.136,.154),.0016)
        offset=.005 if lady else 0
        sweep(ebony if not dead else "465035",
              ((s*.011,-.142-offset,.162),.002),((s*.028,-.141-offset,.165),.005),
              ((s*.057,-.135-offset,.18),.004),((s*.078,-.111-offset,.178),.001),n=4)
        if not dead:
            y=-.152 if lady else -.145
            fin(pearl,(s*.021,y,.065),(s*.021,y-.002,.055),(s*.019,y-.001,.038),.0047)
            fin(skin,(s*.092,-.009,.11),(s*.116,.007,.14),(s*.157,.068,.191),.018)
            trim(brass,(s*.101,-.018,.111),(s*.108,-.023,.087),r=.0024)
            gem(crimson,(s*.108,-.023,.081),.008,.009,.018)
        else:
            for i in range(3):
                if (i==1 and s>0) or (i==0 and s<0 and plague):
                    continue
                gem(ivory,(s*(.005+.011*i),-.142+.003*i,.052),.0056,.005,.01,n=4)
    if dead:
        gem("301a23",(0,-.127,.04),.04,.016,.022,6)
        if not plague:
            for i in range(9):
                t=i/8
                sweep(hair,((.046+.04*t,.068,.188),.012),
                      ((.021+.07*t,.004,.304-.058*t),.021),
                      ((-.012+.09*t,-.065,.303-.062*t),.019),
                      ((-.041+.117*t,-.108,.277-.056*t),.016),
                      ((-.081+.146*t,-.142+.032*abs(2*t-1),.147+.062*t+.022*sin(i)),.001),n=5)
            for s,_ in sides:
                for i in range(4):
                    fin(hair,(s*.047,.06,.235),(s*.088,.06,.19-.01*i),
                        (s*(.126-.014*i),.066+.016*i,.058+.019*sin(i)),.018)
    else:
        shape(hair,(.085,.081,.079,.064),(.181,.114,.118,.025),
              (.245,.106,.137,-.008),(.299,.071,.097),(.317,.021,.055,.023))
        for s,_ in sides:
            for i in range(7):
                u=i/6
                c=hair if i%3 else ("c29e87" if lady else "392237")
                sweep(c,((s*(.001+.09*u),-.14+.052*u,.216-.033*u),.014),
                      ((s*(.013+.091*u),-.106+.036*u,.28-.08*u),.03),
                      ((s*(.017+.086*u),.014,.309-.106*u),.031),
                      ((s*(.018+.072*u),.146,.241-.14*u),.028),
                      ((s*(.049+.063*u),.122+.01*sin(i),(-.13 if lady else .087)-.082*u),.002),n=5)
            fin(hair,(s*.08,-.077,.245),(s*.104,-.065,.193),
                (s*.106,-.102 if lady else -.044,.014 if lady else .11),.017)
        if lady:
            for a,b in circle(10):
                t=(a*.164,b*.184,.352-.047*b)
                fin(brass,(.112*a,.147*b,.229),(.132*a,.162*b,.287),t,.014)
                gem(gilt,t,.007)
            shape(brass,(.237,.129,.171),(.249,.134,.174),(.258,.132,.17))
            badge((0,-.176,.244),.026,crimson)
        else:
            fin(ebony,(-.024,-.122,.258),(0,-.146,.232),(.007,-.144,.193),.025)
            fin(ebony,(0,-.13,.015),(0,-.143,.004),(0,-.124,-.035),.016)
    origin=V((0,-.345,1.212) if dead else (0,-.042,1.488))
    rotmat=Matrix.Rotation(-.19 if dead else 0,3,"Y")
    for p in sc.verts[start:]:
        p[:]=origin+rotmat@p*(.91 if dead else .95)
    return skin


def vampire(lady):
    part("head",(0,0,1.478))
    skin=portrait(lady)
    part()
    shape(skin,(1.343,.102,.095),(1.454,.073,.07),(1.574,.08,.086,-.015))
    coat=claret if lady else coal
    cape(1.468,1.395,.423,crimson if lady else claret,ebony,False)
    folded(coat,[(.96,.165,.13,0,0),(.796,.247,.177,0,.48),(.59,.322,.221,.008,.8),
                 (.26 if lady else .548,.411 if lady else .329,.287 if lady else .235,.06 if lady else .016,.99),
                 (.219 if lady else .531,.419 if lady else .334,.29 if lady else .244,.065 if lady else .018,1)],
           .025,12,.056 if lady else .025,brass)
    shape(coat,(.803,.199,.153),(.984,.153 if lady else .17,.128),
          (1.128,.182 if lady else .203,.148),(1.259,.226,.184,-.014),
          (1.35,.264,.165),(1.399,.249,.148),(1.46,.095,.092))
    shape(ebony,(.829,.25,.19),(.943,.177,.15),(1.081,.188,.153))
    for i in range(4):
        z=.896+.046*i
        gem(brass,(0,-.166+.003*i,z),.011,n=4)
    rows=[]
    for i in range(17):
        t=i/16
        z=.841-t*(.54 if lady else .284)
        w=.058+.069*t
        y=-.193-.082*sin(t*1.71)
        rows.append([(u*w,y+.022*u*u,z-.102*(1-abs(u))*t**6) for u in (-1,-.92,-.81,0,.81,.92,1)])
    fabric(rows,lambda i,j: brass if i in (0,5) or j==15 else crimson if i in (1,4) else ebony,(0,.036,0))
    badge((0,-.276,.527 if lady else .647),.027,crimson)
    for s,side in sides:
        part()
        # Raised collar with a rolled rim and long lapels.
        rows=[]
        for i in range(17):
            t=i/16
            a=t*pi
            x=s*(.082*(1-t)+.225*sin(a))
            y=-.151+.3*t
            z=1.387+.077*t
            rows.append([(x*(.75+.35*k),y+.069*k,z+k*(.034+.289*sin(2*t))) for k in (0,.31,.62,.94,1)])
        fabric(rows,lambda i,j: brass if i==3 else crimson,(0,.014,0))
        panel(ebony,[(s*.003,-.161,1.033),(s*.165,-.207,1.286),
                     (s*.212,-.121,1.421),(s*.089,-.171,1.443)],(0,.039,0))
        trim(brass,(s*.005,-.166,1.061),(s*.073,-.211,1.287),(s*.09,-.17,1.436))
        for i in range(3):
            z=1.354-i*.036
            arc(brass,(s*.019,-.213,1.361),(s*.132,-.225,z-.066),(s*.276,-.104,1.366-i*.016),.005)
        clothed_leg(s,side,False,skin)
        a,b,g=joints(s,side,"arm",(.277,0,1.367),(.415,-.042,1.1),(.544,-.349,1.024))
        profile(coat,a,b,(-.26,.048),(-.11,.091),(.11,.109),(.34,.094),(.78,.072),(1.08,.064))
        profile(ebony,b,g,(-.1,.056),(.18,.074),(.49,.065),(.68,.057),(.82,.081),(.87,.05),(1,.041))
        for i in range(3):
            t=i*.096
            profile(wool,a,b,(t-.19,.088),(t-.071,.116),(t+.12,.117),(t+.16,.107),n=6)
            ring(brass,a.lerp(b,t+.084),a.lerp(b,t+.124),.119)
        for t,r in ((.36,.074),(.676,.066),(.805,.083)):
            ring(brass,b.lerp(g,t),b.lerp(g,t+.029),r)
        if s==1:
            reach(g,s,skin,ebony)
        else:
            clutch(g,s,leather)
            u=V((-.51,-.826,.24))
            rod(ebony,g-u*.17,g+u*.119,.023)
            gem(brass,g-u*.168,.039)
            ring(brass,g+u*.082,g+u*.124,.081)
            for d,_ in sides:
                trim(brass,g+u*.116,g+u*.083+V((0,0,d*.151)),g+u*.031+V((0,0,d*.17)),r=.012)
            profile(silver,g,g+u,(.116,.037),(.21,.033),(.8,.019),(1.34,.001),n=3)
            arc(brass,g-u*.122,g+V((-.013,-.088,-.095)),g+u*.094,.012)
    part()
    badge((0,-.211,1.361),.041,crimson)
    badge((0,-.2,.859),.037,crimson)
    save("countess" if lady else "vampire")


def outbreak(p,r):
    gem("5c572c",p,r,r,r*.95)
    gem("96a638",p+V((0,0,.23*r)),.91*r,.89*r,.93*r)
    for i in range(8):
        a=i*2.4
        b=.39+.129*i
        axis=V((sin(a)*sin(b),cos(a)*sin(b),cos(b)))
        q=p+axis*r*.97+V((0,0,.16*r))
        ring("717421",q-axis*r*.22,q,r*.31)
        gem(rot,q,.236*r,n=6)
        fin("dee783",q+axis*r*.14,q+axis*r*.271,q+axis*r*(.38+.24*sin(i)),.104*r)


def zombie(plague):
    part("head",(0,-.229,1.25))
    skin=portrait(dead=True,plague=plague)
    if plague:
        outbreak(V((.062,-.31,1.452)),.064)
    part()
    cloth="635036" if plague else "404d63"
    shape(skin,(.824,.176,.134),(.982,.193,.148,-.036),(1.164,.28,.17,-.088),
          (1.242,.258,.16,-.114),(1.311,.176,.144,-.139),(1.34,.06,.078,-.179))
    profile(skin,(0,-.168,1.206),(0,-.357,1.32),(0,.144),(.51,.101),(1,.071))
    for s,_ in sides:
        arc(skin,(s*.208,-.112,1.246),(s*.112,-.251,1.293),(s*.061,-.341,1.304),.039)
    folded(cloth,[(1.313,.173,.159,-.132,.28),(1.296,.216,.17,-.105,.32),(1.236,.319,.22,-.094,.35),
                  (1.124,.285,.209,-.086,.62),(.972,.226,.188,-.036,.32),
                  (.856,.206,.16,0,0),(.719,.273,.191,0,.43),(.64,.31,.214,0,.76),
                  (.572,.328,.23,0,1)],.018,9,.116,coal if not plague else leather)
    for s,_ in sides:
        for i in range(3):
            x=s*(.056+.072*i)
            panel(cloth,[(x-.05,-.202+i*.028,.682),(x+.056,-.203+i*.029,.68),
                         (x*1.18+.038,-.226+i*.028,.539),
                         (x*1.32,-.241+.04*i,.391+.08*cos(i*2+s)),
                         (x*1.1-.046,-.228+i*.029,.511)],(0,.042,0))
    shape(leather,(.766,.239,.186),(.82,.232,.184),(.86,.225,.178))
    panel(copper,[(-.131,-.188,.86),(-.02,-.195,.85),(-.036,-.195,.768),(-.142,-.188,.78)])
    panel(leather,[(-.121,-.193,.848),(-.035,-.201,.84),(-.045,-.201,.783),(-.131,-.193,.79)])
    rod(brass,(-.089,-.199,.817),(-.025,-.204,.808),.007)
    trim(leather,(-.241,-.114,1.269),(-.147,-.281,1.192),(-.073,-.293,1.104),
         (.031,-.246,1.02),(.157,-.14,.85),r=.028)
    trim(leather,(-.241,-.114,1.269),(-.186,-.086,1.293),(-.125,.111,1.22),
         (-.052,.132,1.123),(.043,.163,1.018),(.165,.12,.817),r=.028)
    for i in range(3):
        x=-.195+.036*i
        trim(ochre,(x-.006,.012+.034*i,1.276-i*.031),
             (x+.034,.041+.034*i,1.271-i*.031),r=.005)
    for i in range(3):
        gem(copper,(-.147+.026*i,-.308-.006*i,1.192-.031*i),.009,n=4)
    for i in range(4):
        z=1.178-i*.04
        x=.059+i*.038
        y=-.295+i*.021
        arc("4d2029",(x-.046,y,z-.03),(x,y-.004,z),(x+.089,y+.04,z+.022),.016)
        arc(ochre,(x-.034,y-.009,z-.018),(x,y-.021,z+.002),(x+.062,y+.017,z+.02),.009)
    if plague:
        for p,r in [((-.105,.066,1.269),.218),((.18,.107,1.121),.167),
                    ((.231,-.105,1.284),.103),((.104,.102,1.347),.091),
                    ((-.211,.191,1.126),.115),((-.209,.142,1.366),.127)]:
            outbreak(V(p),r)
    for s,side in sides:
        clothed_leg(s,side,True,skin)
        a,b,g=joints(s,side,"arm",(.322,-.147,1.174),(.441,-.454,1.081),(.434,-.821,1.198+s*.134))
        profile(skin,a,b,(-.2,.091),(.21,.098),(.63,.078),(.87,.059),(1.1,.066))
        profile(skin,b,g,(-.14,.044),(.19,.074),(.41,.068),(.84,.041),(1,.038))
        for i in (-1,1):
            lock(skin,b+V((i*.036,0,.01)),b.lerp(g,.324)+V((i*.044,0,.041)),
                 g+V((i*.023,0,.032)),.023)
        profile(cloth,a,b,(-.34,.052),(-.179,.108),(.106,.133),(.368,.107),
                (.413,.118),(.518,.103),(.581,.107))
        for i in range(7):
            v=V((cos(i*.9),0,sin(i*.9)))
            fin(cloth,a.lerp(b,.409)+v*.093,a.lerp(b,.566)+v*.099,
                a.lerp(b,.711+.123*sin(i*1.66))+v*.105,.021)
        if s==1:
            ring(leather,b.lerp(g,.676),b.lerp(g,.842),.057)
            ring(copper,b.lerp(g,.704),b.lerp(g,.748),.06)
        else:
            for i in range(3):
                p=b.lerp(g,.33+i*.079)+V((-.043,0,.049-.008*i))
                if plague:
                    outbreak(p,.041-i*.005)
                else:
                    gem("60633d",p,.02-i*.002,n=4)
        reach(g,s,skin,"46402e",1.13)
    save("plague" if plague else "zombie")


def skull(pike):
    part("head",(0,0,1.441))
    start=len(sc.verts)
    # Carve sockets, temples and nasal cavity in the facial plate.
    rows=[(.055,.044,.041,-.083),(.066,.052,.055,-.074),(.083,.06,.067,-.059),
          (.095,.072,.094,-.024),(.113,.089,.116,.001),(.132,.095,.119,.003),
          (.162,.099,.127,.002),(.197,.103,.128,.004),(.226,.1,.124,.008),
          (.25,.09,.114,.013),(.273,.07,.09,.015),(.288,.043,.062,.017),(.296,.01,.021,.014)]
    rings=[]
    shadows=[]
    for z,w,d,y in sc.curve([V(r) for r in rows],5):
        ring_points=[]
        for i in range(128):
            a=2*pi*i/128
            x=w*sin(a)
            u=abs(x)
            v=y-d*cos(a)
            dz=z-.144-(u-.043)*.25
            orbit=((u-.043)/.035)**2+(dz/.032)**2
            nose=((u-.006)/(.006+max(.132-z,0)*.19))**2+((z-.104)/.023)**2
            if v<-.04:
                v+=.039*exp(-1.25*orbit**2)+.026*exp(-1.86*nose**2)
                v-=.014*exp(-((z-.178-.32*(u-.04))/.017)**2-(u/.074)**4)
                v-=.017*exp(-((z-.107)/.023)**2-((u-.065)/.024)**2)
                v-=.017*exp(-((z-.14)/.034)**2-(x/.011)**2)
            ring_points.append((x,v,z))
            shadows.append(min(orbit,nose) if v<-.043 else 10)
        rings.append(ring_points)
    loft(ivory,rings)
    for i,f in enumerate(sc.faces):
        d=sum(shadows[j-start] for j in f)/len(f)
        if d<1.12:
            sc.colors[i]=socket if d<.81 else "614636" if d<.97 else ochre
    gem(socket,(0,-.076,.05),.051,.044,.028,6)
    shape(ivory,(-.004,.021,.018,-.097),(.004,.039,.027,-.09),
          (.023,.048,.032,-.087),(.032,.046,.031,-.088),n=8)
    fire="4be4c8" if pike else "fe5422"
    for s,_ in sides:
        arc(ivory,(s*.009,-.131,.166),(s*.049,-.115,.186),(s*.091,-.044,.175),.009)
        trim(ivory,(s*.018,-.121,.123),(s*.042,-.112,.11),(s*.074,-.089,.124),
             (s*.079,-.073,.15),r=.006)
        gem(fire,(s*.042,-.093,.142),.008,.005,.011,n=5)
        gem(pearl,(s*.041,-.097,.145),.004,n=4)
        sweep(ivory,((s*.023,-.105,.014),.012),((s*.052,-.064,.019),.015),
              ((s*.069,-.031,.038),.014),((s*.075,-.02,.091),.012),n=6)
        arc(ivory,(s*.068,-.086,.112),(s*.092,-.052,.102),(s*.088,-.003,.122),.011)
        for i in range(5):
            x=s*(.006+.011*i-.00024*i*i)
            y=-.125+.002*i*i
            z=.054+.0007*i
            gem(pearl,(x,y,z),.0057,.007,.011+.004*(i==2),n=4)
            gem(ivory,(x,y+.006,.035+.0007*i),.0056,.007,.009,n=4)
    if pike:
        shape(steel,(.186,.164,.198),(.198,.17,.207),(.225,.126,.155),
              (.278,.111,.13),(.312,.066,.082),(.32,.016,.028))
        shape(brass,(.187,.167,.202),(.196,.173,.21))
        shape(coal,(.22,.13,.158),(.238,.129,.156))
        for a,b in circle(16):
            gem(brass,(a*.129,b*.157,.229),.006)
        for i in range(14):
            t=i/13
            sweep(jade if i%3 else "46ae93",((0,-.086+.2*t,.285-.028*t),.017),
                  ((.009*sin(i),-.066+.238*t,.389-.061*t*t),.028),
                  ((.013*sin(i),.018+.214*t,.428-.104*t*t),.024),
                  ((.016*sin(i),.154+.198*t,.402-.211*t*t),.001),n=5)
        badge((0,-.189,.21),.021,jade)
    else:
        trim(ochre,(-.025,-.068,.272),(-.045,-.102,.241),
             (-.029,-.118,.222),(-.04,-.118,.195),r=.003)
    for p in sc.verts[start:]:
        p[:]=V((0,-.062,1.449))+p*1.04


def bone_segment(a,b,r,paired):
    profile(ivory,a,b,(-.061,.68*r),(.021,r),(.142,.713*r),(.47,.522*r),
            (.741,.57*r),(.905,.846*r),(.986,1.015*r),(1.066,.58*r),n=6)
    for s,_ in sides:
        gem(ivory,a.lerp(b,.966)+V((s*.51*r,0,0)),.64*r,.93*r,.846*r,5)
    if paired:
        offset=V((r*1.01*paired,0,0))
        sweep(ochre,(a+offset*.69,r*.39),(a.lerp(b,.431)+offset*1.18,r*.248),
              (b+offset*.95,r*.42),n=5)


def archer(g):
    part("bow",g)
    u,v=V((0,0,1)),V((0,-1,0))
    def xy(x,y):
        return g+x*u+y*v
    for s,_ in sides:
        sweep(russet,(g,.024),(xy(s*.201,.062),.029),(xy(s*.375,.055),.025),
              (xy(s*.613,-.145),.018),(xy(s*.709,-.253),.014),(xy(s*.772,-.235),.004),n=5)
        trim(brass,xy(s*.139,.064),xy(s*.361,.085),xy(s*.581,-.082),r=.005)
        ring(brass,xy(s*.135,.035),xy(s*.182,.056),.032)
    rod(leather,xy(-.132,.018),xy(.132,.018),.028)
    part()
    a,b=V((.082,.233,1.015)),V((.298,.262,1.482))
    rod(leather,a,b,.066,.082)
    ring(brass,a.lerp(b,.879),b,.085)
    for i in range(6):
        x,y=circle(6)[i]
        p=b+V((x*.053,y*.052,0))
        end=p+V((.068+.06*x,.054*y,.217+.041*cos(i)))
        rod("c39962",p,end,.009)
        for s,_ in sides:
            panel(crimson,[p.lerp(end,.55),end,end+V((s*.024,0,-.016)),
                           p.lerp(end,.731)+V((s*.023,0,-.014))],(0,.008,0))


def spear(g):
    u=V((-.236,-.931,.278))
    rod(russet,g-u*.776,g+u*1.839,.026)
    rod(steel,g+u*1.534,g+u*1.869,.038)
    ring(brass,g+u*1.808,g+u*1.855,.044)
    profile(silver,g,g+u,(1.853,.029),(1.951,.079),(2.393,.001),n=3)
    fabric([[g+u*(1.767-j*.032-.331*t)+V((.046*sin(t*6),0,-.111*t-j*.018*t-.066*t*t))
             for j in range(6)] for t in (0,.21,.39,.56,.7,.86,1)],
           lambda i,j: jade if i!=4 else brass,(.012,0,0))


def buckler(g):
    p=g+V((.074,-.077,.107))
    u=V((0,-1,0))
    rod(leather,g,p,.039)
    for t,r,c in ((0,.354,steel),(.025,.344,brass),(.041,.319,coal),(.054,.294,jade),(.061,.218,coal)):
        ring(c,p+t*u,p+(t+.031)*u,r)
    gem(steel,p+u*.09,.125,.069,.125)
    for i,(a,b) in enumerate(circle(16)):
        gem(gilt,p+V((a*.329,-.059,b*.329)),.011,n=4)
        if i%2:
            fin(brass,p+V((a*.091,-.107,b*.091)),p+V((a*.164,-.102,b*.164)),
                p+V((a*.278,-.083,b*.278)),.021)


def skeleton(pike):
    skull(pike)
    part()
    color=jade if pike else crimson
    cape(1.421,.949,.329,color,coal if pike else claret,True)
    sweep(ochre,((0,.016,.749),.045),((0,.091,1.168),.039),((0,-.021,1.536),.035))
    for i in range(15):
        z=.813+.045*i
        gem(ivory,(0,.071*sin((z-.74)*4.4),z),.049,.046,.024,5)
    shape(ivory,(1.03,.012,.011,-.153),(1.128,.024,.014,-.171),
          (1.266,.035,.018,-.153),(1.325,.028,.013,-.116),n=7)
    for s,side in sides:
        part()
        sweep(ivory,((0,-.056,.777),.024),((s*.096,-.039,.773),.042),
              ((s*.148,.023,.825),.065),((s*.091,.064,.864),.053),((0,.013,.839),.036),n=6)
        for i in range(8):
            t=i/7
            w=s*(.155+.051*sin(3.17*t))
            z=.933+t*.308
            sweep(ivory,((s*.009,-.156,z+.094*(1-t)),.012),
                  ((w*.592,-.16,z+.064*(1-t)),.014),
                  ((w,-.031,z+.027),.016),((w*.79,.098,z+.078),.016),
                  ((s*.028,.066,z+.091),.013),n=5)
        arc(ivory,(0,-.124,1.297),(s*.136,-.121,1.34),(s*.272,0,1.328),.023)
        a,b,g=joints(s,side,"leg",(.146,0,.778),(.256,-.068,.426),(.319,.061,.113))
        bone_segment(a,b,.044,0)
        bone_segment(b,g,.039,s)
        gem(ivory,b+V((0,-.039,0)),.03,.023,.035)
        gem(ochre,g+V((0,.006,-.051)),.04,.052,.06,6)
        for i in range(5):
            x=s*(i-2)*.028
            tip=g+V((x,-.198+.012*i,-.094))
            q=g+V((x*.87,-.128,-.079))
            rod(ivory,g+V((x*.34,0,-.027)),q,.014,.012,n=4)
            gem(ivory,q,.016,.018,.017,n=4)
            rod(ochre,q,tip,.011,n=4)
            gem(ivory,tip,.014,.024,.019,n=4)
        a,b,g=joints(s,side,"arm",(.266,0,1.323),(.393,-.146,1.063),
                     (.364,-.522,1.237) if s==-1 else (.359,-.291,.858))
        bone_segment(a,b,.037,0)
        bone_segment(b,g,.03,s)
        profile(steel if pike else leather,b,g,(.32,.046),(.39,.048),(.83,.039),(.87,.034),n=6)
        for t in (.37,.789):
            ring(brass,b.lerp(g,t),b.lerp(g,t+.036),.058-t*.019)
        profile(steel if pike else russet,a,b,(-.164,.052),(-.056,.085),(.13,.091),(.211,.076))
        ring(brass,a.lerp(b,.113),a.lerp(b,.17),.093)
        clutch(g,s,ivory)
        if s<0:
            (spear if pike else archer)(g)
        elif pike:
            buckler(g)
    part()
    for i in range(3):
        z=1.391-i*.031
        shape(color if i!=1 else coal if pike else claret,
              (z-.03,.192+i*.032,.14+i*.019),(z+.009,.214+i*.032,.159+i*.019),
              (z+.058,.121+i*.023,.11+i*.021),n=9)
    badge((-.094,-.188,1.341),.032,jet)
    for s,_ in sides:
        arc(color,(-.09,-.194,1.341),(s*.152,-.178,1.299),(s*.287,-.031,1.348),.028)
        arc(brass,(-.09,-.205,1.334),(s*.151,-.198,1.285),(s*.277,-.058,1.337),.005)
    folded(leather,[(.899,.141,.101,0,.2),(.844,.198,.121,0,.51),(.735,.221,.14,0,1)],.017,8,.052)
    shape(russet,(.828,.201,.137),(.887,.191,.119))
    for s,_ in sides:
        panel(color,[(s*.009,-.142,.829),(s*.118,-.112,.84),(s*.137,-.136,.703),
                     (s*.088,-.154,.636+s*.026),(s*.076,-.155,.686),
                     (s*.041,-.165,.585-s*.02)],(0,.02,0))
        trim(brass,(s*.018,-.144,.831),(s*.042,-.168,.624),r=.004)
    badge((0,-.144,.859),.029,color)
    save("pikeman" if pike else "skeleton")


def bell(g):
    x,y,z=g
    rod(leather,g+V((0,0,.091)),g-V((0,0,.248)),.022)
    for t in (.083,-.118,-.224):
        ring(brass,(x,y,z+t-.012),(x,y,z+t+.013),.035)
    rod(brass,g-V((0,0,.213)),g-V((0,0,.271)),.06)
    shape(brass,*[(z-h,r,r,y,x) for h,r in ((.254,.066),(.278,.119),(.318,.153),
           (.444,.172),(.51,.191),(.579,.249),(.601,.257),(.609,.25),(.601,.216),
           (.548,.173),(.452,.143),(.324,.104))],n=18)
    for t,r in ((.313,.161),(.359,.174),(.511,.204),(.561,.25),(.592,.265)):
        shape(gilt if t!=.359 else copper,(z-t,r,r,y,x),(z-t-.014,r+.004,r+.004,y,x),n=18)
    rod(leather,g-V((0,0,.311)),g-V((0,0,.61)),.017)
    gem(gilt,g-V((0,0,.614)),.046)
    for a,b in circle(14):
        fin(copper,(x+a*.166,y+b*.166,z-.374),(x+a*.182,y+b*.182,z-.419),
            (x+a*.193,y+b*.193,z-.486),.018)


def ghost(thief):
    veil,shade,light,glow=(("24798a","163e55","54c6bb","a3fff4") if thief else
                            ("684796","372750","ae81cb","eedfff"))
    part("head",(0,0,1.419))
    # Cowl: rolled rim around a recessed funeral mask.
    def hood_point(a,t):
        x=.179*sin(a)*(1+.24*t)
        z=1.588+.214*cos(a)+.046*abs(cos(a))**14*cos(a)
        y=-.21+.043*abs(sin(a))+.084*t
        k=1+.052*cos(8*a+t)*t
        return (x*k*(1-.74*t**3),y+.408*t-.17*t*t,
                1.617+(z-1.617)*k*(1-.72*t**3)+.089*t)
    rings=[[hood_point(i*pi/32,t) for i in range(64)]
           for t in (0,.05,.12,.22,.41,.598,.71,.824,.92,.981,1)]
    loft(veil,rings)
    sc.colors[0]=jet
    for s,_ in sides:
        trim(light,*[hood_point(s*pi*i/16,.013) for i in range(17)],r=.012)
        trim(shade,*[hood_point(s*pi*i/16,.144) for i in range(17)],r=.009)
        for i in range(4):
            x=s*(.141+.014*i)
            sweep(veil if i%2 else shade,((x*.51,-.084+.031*i,1.74),.021),
                  ((x,-.117+.043*i,1.652),.035),
                  ((x*1.127,-.129+.038*i,1.486),.043),
                  ((x*1.521,-.156+.062*i,1.325+.014*i),.028),
                  ((x*2.17,.05+.095*i,1.19+.028*i),.002),n=5)
        if thief:
            sweep(light,((s*.147,-.089,1.687),.042),((s*.228,-.083,1.728),.035),
                  ((s*.261,-.008,1.824),.018),((s*.225,.072,1.913),.002),n=6)
    shape("1c172e",(1.397,.018,.029,-.205),(1.477,.074,.063,-.173),
          (1.579,.121,.081,-.15),(1.663,.126,.072,-.15),(1.754,.071,.042,-.166))
    for s,_ in sides:
        panel(shade,[(s*.006,-.24,1.623),(s*.115,-.22,1.674),
                     (s*.072,-.215,1.728),(0,-.225,1.762)],(0,.035,0))
        fin(glow,(s*.019,-.239,1.605),(s*.052,-.233,1.612),(s*.098,-.218,1.645),.012)
        fin(light,(s*.057,-.235,1.586),(s*.052,-.239,1.542),(s*.021,-.234,1.445),.006)
        fin(shade,(s*.088,-.215,1.589),(s*.085,-.226,1.556),(s*.048,-.219,1.474),.009)
    badge((0,-.224,1.788),.032,light)
    for s,_ in sides:
        trim(brass if thief else light,(0,-.205,1.794),(s*.062,-.195,1.784),
             (s*.133,-.181,1.721),r=.004)
    part()
    folded(veil,[(1.487,.132,.14,0,.41),(1.394,.274,.174,0,.6),(1.282,.263,.177,0,.5),
                 (1.149,.194,.121,0,.29),(.981,.174,.12,.011,.23),(.803,.19,.141,.038,.42),
                 (.597,.192,.141,.116,.76),(.366,.114,.091,.32,.96),(.291,.091,.074,.443,1)],
           .021,11,.119,light)
    for s,_ in sides:
        for i in range(6):
            t=i/5
            x=s*(.041+.211*t)
            y=-.154+.103*t*t
            sweep([shade,veil,light,veil][i%4],((x,y+.018,1.296),.042),
                  ((x*.74,y+.016,1.039),.032),((x*.929,y+.055,.723),.049),
                  ((x*1.144,y+.241,.398+.167*t),.039),
                  ((x*1.53,y+.465,.143+.304*t+.056*sin(i)),.022),
                  ((x*1.94,y+.723,.052+.428*t+.061*sin(i)),.001),n=5)
        sweep(light,((s*.04,.182,.513),.061),((s*.137,.331,.301),.067),
              ((s*.146,.526,.112+.063*s),.038),((s*.061,.793,.089+.081*s),.003))
    for i in range(3):
        h=1.421-.033*i
        shape(veil if i!=1 else shade,(h-.104,.26+.038*i,.194+.011*i),
              (h-.067,.293+.036*i,.213+.016*i),(h+.034,.179,.164))
    for s,side in sides:
        part()
        for i in range(2):
            arc(brass if thief else light,(s*.24,-.135,1.363),(s*.128,-.221,1.305-i*.033),
                (0,-.239,1.259-i*.039),.006)
        a,b,g=joints(s,side,"arm",(.254,0,1.347),(.434,-.254,1.108),(.61,-.481,1.102))
        profile(veil,a,b,(-.195,.064),(.085,.129),(.387,.119),(.708,.092),(1.127,.108))
        for i in range(3):
            v=V((s*.082,-.069,.044-i*.031))
            arc(shade,a+V((s*.029,-.058,.089)),a.lerp(b,.407)+v,b+v*.816,.015)
        profile(shade,b,g,(-.092,.101),(.416,.127),(.5,.092),(.834,.049),(1.052,.04))
        for i in range(4):
            t=i/3
            x=s*(.393+.139*t)
            sweep(veil if i%2 else shade,((x,-.223-.09*t,1.189),.057),
                  ((x*1.11,-.297-.062*t,1.057),.048),
                  ((x*1.156,-.212-.085*t,.795+.082*t),.036),
                  ((x*1.25,.086-.157*t,.499+.134*t+.109*sin(i*2)),.001),n=5)
        ring(light,b.lerp(g,.355),b.lerp(g,.409),.134)
        if thief and s<0:
            clutch(g,s,light)
            bell(g)
        else:
            reach(g,s,light,glow,1.241)
    part()
    badge((0,-.247,1.273),.044,glow)
    save("thief" if thief else "ghost")


def build():
    for alt in (False,True):
        vampire(alt)
        zombie(alt)
        skeleton(alt)
        ghost(alt)
