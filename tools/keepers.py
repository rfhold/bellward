"""Modular keeper studies. Z up, -Y forward. Share the bind pose across all outfits."""
from math import exp, sqrt
from mathutils.bvhtree import BVHTree
from portrait import head_mesh
from sculpt import *
import sculpt as sc

brass, gilt, rimlight = "b07736", "daaa55", "ffdc94"
charcoal, indigo, oxblood = "211e27", "243045", "522330"
styles = {
    "keeper": ("male", "cf865b", "a35440", "361e20", "4a2621", "773d2e", "356566"),
    "scholar": ("elder", "c58152", "8c4836", "998d82", "c7bfb3", "eee7d8", "623225"),
    "apothecary": ("herbalist", "9f5137", "7b302c", "1a121d", "2b1b22", "573138", "945424"),
    "merchant": ("elder", "ce865c", "8b493e", "572c23", "88412b", "ca7450", "517875"),
}


def linear(c):
    return V([(x/255)**2.2 for x in bytes.fromhex(c)])


def strand(c, points, width, normal, *, depth=.5, ridge=None, sides=9):
    """Swept ribbon with a soft ridge and tapered ends."""
    data = list(curve([V((*p, w*width)) for p, w in points], 3))
    rings, edge = [], []
    for i, v in enumerate(data):
        t = (data[min(len(data)-1,i+1)].xyz-data[max(i-1,0)].xyz).normalized()
        a = t.cross(V(normal)).normalized()
        b = a.cross(t)
        if i and a.dot(old) < 0:
            a, b = -a, -b
        old = a
        rings.append([v.xyz + (a*x + b*(y*depth+.11*(1-abs(x))))*v.w for x,y in circle(sides)])
        edge.append((v.xyz+(a*.26+b*(depth+.065))*v.w,v.w*.053))
    loft(c,rings)
    if ridge:
        sweep(ridge,*edge[::2],n=3)


def hair(name, base, mid, high):
    if name=="apothecary":
        shape(base,(.086,.078,.087,.048),(.135,.105,.113,.03),(.211,.108,.14,.009),
              (.271,.101,.129,.013),(.308,.071,.088,.025),(.327,.024,.045,.042))
        for j in range(23):
            a = 2*pi*j/23
            x,y = sin(a),-cos(a)
            z = .153-.079*y+.008*cos(j*4)
            path=list(curve([V((r*x,d*y+t,h,w)) for r,d,t,h,w in (
                    (.08,.113,.003,z-.018,.004),(.106,.142,.014,z+.029,.014),
                    (.102,.137,.018,.246-.028*y,.017),(.084,.105,.025,.291-.014*y,.016),
                    (.046,.057,.055,.339,.009))],5))
            for k in range(2):
                sweep(mid if k==0 else base,*[
                    (p.xyz+V((y,-x,.14))*p.w*.48*cos(i*1.45+k*pi),p.w*.83)
                    for i,p in enumerate(path)],n=4)
        for j in range(11):
            a = 2*pi*j/11
            for k,c in enumerate((mid,base)):
                sweep(c,*[((.086*sin(a+.94*t)*sin(pi*t)+.009*cos(t*21+k*pi),
                    .06+.085*cos(a+.94*t)*sin(pi*t)+.008*sin(t*21+k*pi),
                    .351-.062*cos(pi*t)+.012*sin(2*a+t*4)),.023+.005*sin(t*8+a)) for t in (0,.16,.3,.44,.58,.72,.86,1)],n=5)
        gem(base,(0,.063,.353),.081,.079,.062)
        for j in range(4):
            shape(brass if j%2 else gilt,(.303+.006*j,.083,.102,.05),(.308+.006*j,.083,.102,.05))
        for s,_ in sides:
            for j in range(3):
                x=(.071+.011*j)*s
                tip=.023*j-.01+.014*s
                sweep(mid,((x,-.078,.256),.014),((x*1.17,-.111+.023*j,.19),.012),
                      ((x*1.26,-.097+.022*j,.122),.009),((x*1.14,-.11+.028*j,.059+.009*j),.008),
                      ((x*1.17,-.117+.031*j,tip),.001),n=5)
                for d in (0,.01):
                    rim(gilt,(x*1.18,-.109+.022*j,.075+.009*j+d),(x*1.16,-.111+.024*j,.068+.009*j+d),.011,6)
            gem(gilt,(s*.112,-.018,.085),.012)
            gem("3cb8a8",(s*.112,-.019,.062),.01,.009,.019)
        for k in range(3):
            sweep(gilt if k==0 else "176463",*[
                ((.115*sin(t),-.159*cos(t)+.015,.216+.008*k+.014*sin(t+.4)),.003 if k==0 else .006)
                for t in [i*pi/12 for i in range(-13,14)]],n=4)
        gem(gilt,(-.038,-.137,.23),.018,.009,.019)
        gem("44bcaa",(-.038,-.147,.23),.012,.006,.014)
        arc(brass,(-.038,-.146,.225),(-.037,-.147,.214),(-.035,-.146,.199),.002)
        gem(gilt,(-.035,-.147,.2),.004,.004,.009)
        return

    elder = name=="scholar"
    shape(base,(.055,.066,.053,.076),(.114,.09,.088,.05),
          (.184,.103,.117,.016),(.238,.099,.128,.003),
          (.284,.082,.099,.008),(.312,.046,.059,.017),(.316,.015,.03,.02))
    for s,_ in sides:
        for j in range(9):
            a = 1.72*j/8
            def along(t,h,r):
                return s*.106*r*cos(t),.011+.141*r*sin(t),h
            strand(mid if j%3==1 else base,[
                (along(a-.67,.241,.78),.31),(along(a-.52,.212,1),1),
                (along(a-.21,.171,1.02),1),(along(a+.15,.119-.025*sin(a),1.03),.82),
                (along(a+.28,.053-.016*sin(a)-.023*cos(j*2),1.11),.018)],
                .027,(s*cos(a-.3),sin(a-.3),0),ridge=high if j%3==1 else None)
        strand(mid,[((s*.074,-.064,.252),1),((s*.096,-.065,.178),1),
                    ((s*.092,-.057,.112),.64),((s*.085,-.059,.076),.12)],
               .026,(s,0,0),ridge=high)
    if elder:
        for s,_ in sides:
            for j in range(7):
                x=.005+j*.013
                strand(mid if j%4 else base, [((s*x,-.083,.227-.003*j),.6),((s*x*1.1,-.124+.005*j,.268-.007*j),.95),
                       ((s*x*1.3,-.065,.316-.011*j),1),((s*x*1.37,.018,.324-.009*j),.91),
                       ((s*x*1.26,.112,.288-.015*j),.78),((s*x*.78,.154,.204-.009*j),.054)],
                       .022,(s*.3,-.05,1),ridge=high)
            arc(brass,(0,-.14,.19),(s*.084,-.116,.225),(s*.103,-.036,.205),.008)
            arc(gilt,(0,-.143,.197),(s*.081,-.116,.233),(s*.105,-.034,.215),.004)
            arc(brass,(0,-.14,.212),(s*.064,-.124,.213),(s*.092,-.084,.205),.003)
        gem(gilt,(0,-.141,.204),.013,.009,.022)
        gem("39789c",(0,-.149,.205),.009,.006,.015)
    else:
        for j in range(9):
            t=j/8
            x=.044-.122*t
            strand(mid if j%3 else base,[
                ((x,-.081+.065*t,.204),.12),((x,-.13+.048*t,.254-.015*t),.78),
                ((x-.032,-.113+.093*t,.302-.058*t+.009*sin(8*t)),1),
                ((x-.047,-.039+.092*t,.324-.071*t),1.1),
                ((x-.027,.061+.064*t,.306-.066*t),.89),
                ((x+.006,.136+.019*t,.229-.073*t+.021*cos(j*2)),.02)],
                .027,(-.74,-.18,1),depth=.78,ridge=high if j%2 else None)
        for j in range(5):
            x=.054+.009*j
            strand(mid,[((x,-.081,.214),.65),((x,-.119+.01*j,.246-.006*j),.78),
                        ((x+.024,-.066,.282-.017*j),1),((x+.031,.022,.26-.013*j),.91),
                        ((x+.018,.13,.163-.012*j),.03)],.024,(1,-.06,.72),ridge=high if j%2 else None)
        for j in range(7):
            x=.012*j-.023
            strand(mid,[((x-.039,-.098,.264),.3),((x-.01,.003,.316-.005*j),1),
                  ((x+.018,.078,.296-.006*j),.81),((x+.042,.158,.189-.006*j),.02)],
                  .024,(.42,.67,1),depth=.77)
        for j in range(3):
            strand(mid,[((.045,-.117,.276),.34),((.015-.016*j,-.142,.281-.011*j),1),
                   ((-.072-.008*j,-.138+.01*j,.237-.008*j),.65),
                   ((-.074-.014*j,-.132+.009*j,.176+.012*j),.028)],.019,(0,-1,.2),ridge=high)


def beard(elder,base,mid,high):
    for s,_ in sides:
        for j in range(13):
            t=j/12
            a=t*pi*.46
            x,y=.08*sin(a),-.132*cos(a)-.012
            z=.037+.076*t**3+.006*cos(8*t)
            end = -.018+.075*t*t+.006*sin(14*t)
            if elder:
                end -= .137*(1-t**1.45)
            off=(.01*sin(7*t+.4*s) if elder else .002)
            strand(base if j%3==0 else mid,[
                ((s*x*.94,y+.02,z),.13),((s*x*1.02,y+.004,z-.018),.8),
                ((s*x*1.04+off,y-.005,.54*z+.46*end),1),
                ((s*x*.98+off,y+.009-.03*elder,.24*z+.76*end),.79),
                ((s*x*.86+.012*elder,y+.012-.039*elder,end),.06)],.016,(s*sin(a),-cos(a),0),
                depth=.61,ridge=high if j%4==1 else None)
        for j in range(4):
            strand(mid if j else base,[
                ((s*.002,-.142,.071),.38),((s*.021,-.15,.073-.003*j),1),
                ((s*.043,-.136,.061-.003*j),.86),
                ((s*(.056+.003*j),-.118,.046-.006*j),.56),
                ((s*(.061+.021*elder),-.097,.023-.004*j-.048*elder),.028)],
                .009,(s*.35,-1,0),depth=.75,ridge=high if j==1 else None)


def head(name):
    morph, skin, lip, base, mid, high, iris = styles[name]
    herbal = name=="apothecary"
    elder = name=="scholar"
    part("head",(0,-.02,1.692))
    pts, quads, eye = head_mesh(morph)
    sc.verts.extend(pts)
    for q in quads:
        face("ffffff", *q)
    surface = BVHTree.FromPolygons(pts,quads)
    def front_pt(x,z):
        pt,*_=surface.ray_cast(V((x,-.36,z)),V((0,1,0)))
        return pt if pt else V((x,-.108,z))
    colors = []
    for x,y,z in pts:
        u=abs(x)
        def stain(a,b,w,h):
            return exp(-((u-a)/w)**2-((z-b)/h)**2)
        c=linear(skin)
        if y<-.07:
            c=c.lerp(linear("ae4132" if not herbal else "9b3428"),
                     .38*stain(.064,.12,.038,.029)+.25*stain(0,.097,.021,.013))
            c*=1-.43*stain(.041,.154,.028,.016)-.42*stain(.014,.089,.011,.006)
            c*=1+.14*stain(.035,.193,.073,.024)
            if not herbal:
                c=c.lerp(linear(base),min(.45,max(0,(.052+.052*(u/.08)**2-z)*18)))
            h=.062 if herbal else .052 if elder else .056
            a=((z-h-.002*sin(u*180))/(.019 if herbal else .012))**2+(u/.038)**2
            c=c.lerp(linear(lip), min(1,max(0,2-1.6*a)))
            c*=1-.56*stain(.012,h,.033,.0028)
            if u<.02 and .08<z<.098 and y>-.141:
                c*=.39
        colors.append((*c,1))
    for s,_ in sides:
        ex=(eye.x+.0008)*s
        y=-.132 if herbal or elder else -.13
        gem("e6d8be",(ex,y+.02,.147),.022,.02,.019,12)
        gem("281623",(ex,y+.002,.147),.009,.0026,.009,9)
        gem(iris,(ex,y+.0006,.147),.0074,.002,.0074,8)
        gem("160f1a",(ex,y-.0006,.148),.0049,.0014,.0058,7)
        gem("fff7cd",(ex-.002,y-.002,.151),.00155)
        arc("462730",(ex-s*.015,y+.006,.147),(ex,y+.0001,.154),(ex+s*.019,y+.008,.148),.0013)
        brow="372731" if herbal else "654339" if elder else base
        z=.171+.0015*s
        strand(brow,[(front_pt(s*x,z+dz)+V((0,-.002,0)),w) for x,dz,w in
                ((.013,.0005,.22),(.023,.001,1),(.04,.006,1),(.057,.009,.72),
                 (.07,.009,.45),(.079,.002,.04))],.0048 if herbal else .0068,(0,-1,0),depth=.31)
        for j in range(3):
            p=front_pt(s*(.021+.006*j),z+.002*j)
            arc(brow,p+V((0,-.002,-.008)),p+V((.003*s,-.005,0)),p+V((.006*s,-.004,.008)),.0015)
        if herbal:
            gem(gilt,front_pt(s*.016,.098),.0035)
    if name=="keeper":
        scar=[front_pt(x,z)-V((0,.002,0)) for x,z in
              ((-.061,.192),(-.056,.18),(-.052,.165),(-.046,.131),(-.04,.11))]
        arc("b66a4e",*scar[:3],.0019)
        arc("f2ae80",*scar[2:],.0015)
    if not herbal:
        beard(elder,base,mid,high)
    hair(name,base,mid,high)
    for v in sc.verts:
        v *= .88
        v += V((0,-.043,1.674))
    def paint(key,mesh):
        if key!="head":
            return
        attr=mesh.color_attributes.new(name="Paint",type="FLOAT_COLOR",domain="POINT")
        for i,v in enumerate(attr.data):
            v.color=colors[i] if i<len(colors) else (1,1,1,1)
        tree=material("ffffff").node_tree
        if not any(n.type=="VERTEX_COLOR" for n in tree.nodes):
            node=tree.nodes.new("ShaderNodeVertexColor")
            node.layer_name="Paint"
            shader=next(n for n in tree.nodes if n.type=="BSDF_PRINCIPLED")
            tree.links.new(node.outputs[0],shader.inputs["Base Color"])
    return paint


def trousers(s,side,accent):
    part("leg_"+side,(.107*s,0,1.025))
    def section(z,w,d,x,y=0):
        return z,w,d,y,s*x
    def cloth(c,*rows):
        shape(c,*[section(*row) for row in rows],n=10)
    cloth("383341",(.394,.067,.073,.156,.008),(.488,.082,.089,.145,-.038),
          (.512,.072,.091,.146,-.045),(.564,.08,.095,.141,-.059),
          (.627,.086,.104,.137,-.042),(.652,.095,.104,.138,-.038),
          (.677,.09,.102,.132,-.033),(.778,.113,.128,.12,-.023),
          (.858,.121,.136,.11,-.013),(.962,.125,.142,.1), (1.054,.089,.11,.097))
    for i in range(3):
        z=.579+i*.045
        strand("413947",[((s*.073,-.078,z),.15),((s*.128,-.148,z+.029),.68),
                          ((s*.2,-.122,z+.024),.72),((s*.224,-.042,z+.037),.01)],.009,(s*.3,-1,.3))
    cloth("422529",(.061,.063,.08,.167,.014),(.114,.069,.083,.167,.027),
        (.167,.057,.07,.162,.027),(.188,.069,.074,.162,.021),(.204,.066,.071,.16,.022),
        (.228,.072,.084,.159,.026),(.289,.071,.082,.157,.025),
        (.385,.089,.104,.155,.019),(.465,.088,.105,.149,-.009),
        (.506,.092,.107,.145,-.029))
    for z,x,y,r in ((.176,.163,.025,.07),(.235,.157,.025,.075),(.433,.153,.004,.093),(.482,.146,-.021,.095)):
        cloth("744331",(z-.015,r,.016+r,x,y),(z-.012,.004+r,.018+r,x,y),
              (z+.012,.004+r,.018+r,x,y),(z+.015,r,.016+r,x,y))
        gem(brass,(s*(x+r),y-.018,z),.009,.019,.014)
    cloth("502c2a",(.427,.102,.12,.152,.006),(.461,.097,.111,.152,-.003),
          (.482,.1,.118,.146,-.015),(.536,.103,.122,.144,-.042))
    cloth("985a36",(.523,.102,.123,.144,-.039),(.534,.107,.125,.144,-.041),
          (.543,.099,.114,.143,-.044))
    for k,_ in sides:
        rows=[]
        for x,y,z,w in ((.161,-.071,.208,.013),(.159,-.077,.25,.043),(.156,-.098,.39,.065),
                        (.148,-.141,.482,.079),(.144,-.178,.522,.081),(.143,-.177,.58,.058)):
            rows.append([(x*s+k*w*t,y+.036*t**1.6,z+(.042*(1-t) if z>.57 else 0))
                         for t in (0,.07,.22,.88,1)])
        fabric(rows,lambda i,j: gilt if i==0 else brass if i==3 else indigo if i==1 else "46546a",
               (0,.018,0))
        arc(gilt,(.144*s,-.18,.49),(.144*s+.041*k,-.172,.521),
            (.144*s+.082*k,-.14,.538),.006)
    gem(brass,(.144*s,-.182,.553),.026,.009,.034)
    gem(accent,(.144*s,-.191,.553),.018,.009,.024)
    def boot(c,*rows):
        rings=[]
        for y,z,x,w,h in rows:
            rings.append([(s*(x+w*a),y,z+h*b) for a,b in circle(18)])
        loft(c,rings)
    boot(charcoal,(.111,.023,.16,.051,.023),(.095,.023,.16,.069,.023),(.015,.023,.166,.07,.023),
         (-.074,.027,.176,.064,.017),(-.137,.022,.183,.078,.02),(-.224,.026,.193,.069,.019),
         (-.252,.035,.2,.043,.017),(-.257,.041,.201,.026,.01))
    boot("522c29",(.102,.075,.16,.058,.042),(.062,.087,.163,.067,.057),
        (-.016,.1,.168,.07,.071),(-.081,.084,.176,.069,.062),(-.155,.068,.184,.077,.043),
        (-.228,.06,.195,.065,.034),(-.255,.058,.202,.033,.022))
    boot("46546a",(-.154,.07,.184,.078,.047),(-.2,.066,.192,.077,.044),
        (-.235,.061,.195,.064,.037),(-.259,.056,.201,.036,.024))
    boot(brass,(-.151,.07,.184,.078,.046),(-.158,.07,.185,.081,.049),
         (-.164,.069,.186,.078,.046))
    for k,_ in sides:
        arc(gilt,(.201*s,-.244,.093),(.191*s+k*.044,-.2,.103),
            (.184*s+k*.066,-.156,.091),.004)
    for i in range(4):
        y=.017-i*.034
        arc("945637",(.103*s,y,.091),(.168*s,y-.008,.178-.015*i),(.234*s,y-.017,.093),.007)


def arm(s, side, accent, skin):
    a,b,wrist,palm=[V((s*x,y,z)) for x,y,z in
                    ((.234,0,1.558),(.347,.025,1.22),(.354,-.236,1.086),(.358,-.326,1.056))]
    part("arm_"+side,a)
    sweep("372f37",(a,.093),(a.lerp(b,.35),.092),(a.lerp(b,.64),.079),(b,.071),
          (b.lerp(wrist,.21),.084),(b.lerp(wrist,.49),.079),(b.lerp(wrist,.76),.064),
          (wrist,.054),n=10)
    for t in (.74,.81,.91):
        rim("473743",a.lerp(b,t),a.lerp(b,t+.067),.087-.034*(t-.74))
    def band(c,t,t1,r,r1=None):
        rod(c,b.lerp(wrist,t),b.lerp(wrist,t1),r,r1,n=11)
    band("55302c",.22,.99,.093,.058)
    for t,r in ((.25,.096),(.32,.093),(.76,.073),(.94,.068)):
        band("8c5030",t-.038,t+.038,r)
        gem(brass,b.lerp(wrist,t)+V((s*(r-.007),-.015,.015)),.012)
    band(brass,.202,.233,.097)
    band(brass,.968,1.005,.068)
    up=V((0,-.457,.889))
    def guard(t,theta,r):
        return b.lerp(wrist,t)+(up*cos(theta)+V((s,0,0))*sin(theta))*r
    rows=[]
    for t,r in ((.228,.098),(.27,.104),(.31,.103),(.57,.089),(.83,.075),(.86,.075)):
        rows.append([guard(t+.087*cos(i*pi/12),.47+i*.11,r+.009*cos(i*pi/12)) for i in range(-12,13)])
    fabric(rows,lambda i,j: gilt if i in (0,23) or j==4 else brass if j==0 else indigo,
           (-s*.006,.004,-.008))
    for k,_ in sides:
        strand(gilt,[(guard(t,.47+k*a,r),w) for t,a,r,w in
               ((.83,0,.088,.03),(.64,.33,.101,.88),(.48,.61,.101,1),(.36,.79,.106,.02))],
               .011,up,sides=5)
    gem(brass,guard(.57,.47,.096),.031)
    gem(accent,guard(.57,.47,.119),.019)
    glove="321f24"
    sweep(glove,(wrist.lerp(b,.12),.044),(wrist,.049),(palm+V((s*.022,.027,.004)),.058),
          (palm+V((s*.031,-.021,0)),.052),(palm+V((s*.016,-.043,.003)),.034))
    forward=V((s*.45,-.67,.59)).normalized() if s<0 else V((0,0,1))
    radial=V((s*.9,.22,-.2))
    radial=(radial-forward*radial.dot(forward)).normalized()
    out=radial.cross(forward)*s
    for i in range(4):
        def f(x,y,z):
            return palm+radial*x+out*y+forward*((1.46-i)*.026+z)
        sweep(skin,(f(.047,-.017,0),.016),(f(.048,.027,.002),.017),
              (f(.013,.047,0),.015),(f(-.023,.038,-.003),.013),
              (f(-.029,.011,-.008),.011),(f(-.02,.002,-.009),.005),n=5)
        gem("623829",f(.05,.018,.003),.015,.015,.014)
    sweep(skin,(palm+radial*.01-out*.032,.024),(palm-radial*.033-out*.026+forward*.023,.022),
          (palm-radial*.046+out*.009+forward*.029,.018),(palm-radial*.029+out*.044+forward*.012,.016),
          (palm-radial*.013+out*.044+forward*.006,.009))


def embroidery(name, fold):
    # Raised bands follow the pleats even across the valleys.
    def stitch(c, *knots):
        path=[]
        for a,b in zip(knots,knots[1:]):
            n=max(1,int(abs(b[0]-a[0])*52+abs(b[1]-a[1])*50))
            path.extend(V(a).lerp(V(b),i/n) for i in range(n))
        path.append(V(knots[-1]))
        rows=[]
        for i,(x,t,r) in enumerate(path):
            tx,ty,_=path[min(len(path)-1,i+1)]-path[max(0,i-1)]
            dx,dt=V((ty*4,-tx)).normalized()
            rows.append([fold(x+k*r*dx,t+k*r*dt/4)+V((0,.005,0)) for k in (-1,0,1)])
        fabric(rows,lambda i,j:c,(0,-.005,0))
    for s,_ in sides:
        stitch(gilt,(s*.82,.06,.006),(s*.82,.811,.008),(s*.708,.915,.023),
               (s*.55,.827,.014),(s*.405,.908,.006))
        stitch(rimlight,(s*.865,.815,.005),(s*.86,.924,.031),(s*.79,.911,.003))
        stitch(gilt,(s*.08,.49,.012),(s*.18,.45,.021),(s*.28,.385,.004))
        if name=="keeper":
            for j in range(3):
                x=.24+j*.04
                t=.365-.048*j
                stitch(gilt,(s*x,t,.009),(s*.46,t-.017,.059),(s*(.59+j*.072),t-.073,.004))
            stitch(rimlight,(0,.217,.017),(s*.116,.24,.04),(s*.148,.324,.035),
                   (s*.231,.368,.028),(0,.371,.026))
        elif name=="scholar":
            stitch(gilt,(s*.199,.168,.007),(s*.47,.22,.05),(s*.549,.295,.09),
                   (s*.394,.388,.052),(0,.409,.015))
            stitch(rimlight,(s*.417,.28,.004),(s*.117,.304,.057),(0,.355,.005))
        else:
            stitch(gilt,(0,.399,.008),(s*.33,.382,.071),(s*.549,.334,.072),
                   (s*.689,.254,.009))
            stitch(rimlight,(0,.347,.012),(s*.241,.298,.064),(s*.37,.216,.006))
    def jewel(t,w,h):
        for s,_ in sides:
            stitch(rimlight if s<0 else gilt,(s*w*.05,t-h,.005),(s*w*.5,t,w*.52),
                   (s*w*.05,t+h,.005))
    jewel(.521,.077,.037)
    if name=="keeper":
        jewel(.184,.066,.024)
        jewel(.4,.073,.026)
    else:
        jewel(.266,.112,.117 if name=="scholar" else .082)


def cloak(name):
    part("cape",(0,.128,1.596))
    hem=1.11 if name=="keeper" else 1.23 if name=="scholar" else .94
    def fold(x,t):
        d=.013+.023*t+.018*sin(t*pi)
        pleat=d*(cos(5*pi*x+.6*sin(5*t+3*x))+.24*sin(9*pi*x-3*t))
        wind=t**2*(.097+.045*sin(x*5))
        split=max(0,1-abs(abs(x)-.5)*5)
        return V((x*(.222+.192*t)+wind,
            .156+.455*t-.103*x*x+pleat+.065*sin(6*x+4*t)*t*t,
            1.601-hem*t-.062*x*x+.18*x*x*t*t+(.104*split+.055*sin(6*x+.56))*t**3))
    grid=[-1+i/36 for i in range(73)]
    rows=[i/30 for i in range(29)]+[.948,.958,.98,.991,1]
    def lining(i,j):
        edge=min(i,71-i)
        if j in (29,31) or edge in (1,3):
            return gilt if edge!=1 and j!=31 else brass
        return wine if edge<4 or j>=28 else "dd2228"
    fabric([[fold(x,t) for x in grid] for t in rows],
           lining,(0,-.011,0))
    embroidery(name,fold)
    shape(wine,(1.519,.234,.182,.012),(1.56,.276,.195,.008),
          (1.602,.222,.177,.004),(1.649,.135,.121,-.005))
    for i in range(6):
        strand("dd2228" if i!=2 else wine,[
            ((.26*sin(a)*(1-i*.106),-.19*cos(a)*(1-i*.049),1.562+.024*i-.064*cos(a-.6)+.012*sin(a*3+i)),
              1+.25*sin(2*a+.7*i)) for a in [j*pi/15 for j in range(-16,17)]],
              .027,(0,0,1),depth=.84,ridge=gilt if i==1 else None)
    if name=="scholar":
        for s,_ in sides:
            for i in range(3):
                arc(gilt,(s*.156,-.138,1.51+i*.01),(s*.1,-.183,1.453+i*.014),
                    (0,-.193,1.437+i*.014),.003)
        gem(gilt,(0,-.187,1.43),.036,.016,.054)
        gem("306bb3",(0,-.206,1.43),.024,.011,.04)
    if name=="apothecary":
        for i in range(7):
            a=.66*i
            strand("458779" if i%2 else "76a768",[
               ((-.168,-.162,1.541),.16),((-.211-.025*sin(a),-.148+i*.009,1.555+.05*cos(a)),.88),
               ((-.256-.022*sin(a),-.096+.006*i,1.567+.076*cos(a)),.02)],.023,(-.15,-1,.3))
    if name=="keeper":
        for k,_ in sides:
            for i in range(3):
                strand(rimlight if i==0 else gilt,[
                    ((-.16,-.184,1.542),.6),((-.16+k*.061,-.166-.031*k,1.55-.014*i),.86),
                    ((-.16+k*(.126-.016*i),-.13-.071*k,1.586-.026*i),.01)],.013,(0,-1,0))
    rim(brass,(-.149,-.103,1.542),(-.16,-.184,1.542),.049)
    gem(gilt,(-.16,-.188,1.542),.036,.009,.036)
    gem(jewels[name],(-.16,-.195,1.542),.024,.009,.024)
    gem(ivory,(-.166,-.204,1.554),.005)
    for j in range(10):
        gem(rimlight,(-.16+.042*sin(.6283*j),-.185,1.542+.042*cos(.6283*j)),.0046)


jewels={"keeper":"1ca8ab","apothecary":"47d694","scholar":"4392ee"}


def keeper(name):
    part()
    shape(styles[name][1],(1.479,.116,.11),(1.597,.085,.085,-.009),
          (1.68,.078,.083,-.018),(1.748,.078,.086,-.021))
    shape("2c2430",(.905,.176,.115),(1.001,.178,.114),(1.142,.148,.108),
          (1.381,.194,.119),(1.529,.211,.121),(1.604,.1,.083))
    for s,side in sides:
        trousers(s,side,jewels[name])
        arm(s,side,jewels[name],styles[name][1])
    cloak(name)
    paint=head(name)
    def finish(key,mesh):
        paint(key,mesh)
        if key=="cape":
            attr=mesh.color_attributes.new(name="Paint",type="FLOAT_COLOR",domain="POINT")
            for v,datum in zip(mesh.vertices,attr.data):
                t=max(0,min(1,-v.co.z))
                f=1-.57*t*t-.14*exp(-((t-.12)/.07)**2)
                datum.color=(f,f,f+.13*t,1)
    save(name,finish)


def pouch(s):
    x=s*.184
    shape("553027",(.902,.056,.042,-.106,x),(.919,.076,.058,-.106,x),
          (1.006,.082,.058,-.106,x),(1.046,.066,.041,-.106,x))
    shape("78452d",(.965,.046,.035,-.142,x),(.987,.078,.053,-.126,x),
          (1.032,.082,.056,-.114,x),(1.054,.065,.042,-.109,x))
    gem(brass,(x,-.18,.98),.015,.006,.015)
    for i in (-1,1):
        arc("754330",(x+i*.042,-.097,1.043),(x+i*.042,-.11,1.08),
            (x+i*.033,-.094,1.115),.013)


def harness():
    shape("4b2826",(1.022,.195,.148),(1.037,.211,.167),
          (1.115,.199,.16),(1.124,.182,.14))
    for z in (1.041,1.11):
        shape("875335",(z,.212,.166),(z+.006,.212,.167))
    for j in range(9):
        a=(j-4)*.31
        gem(brass,(.207*sin(a),-.161*cos(a),1.079),.008)
    for s,_ in sides:
        rod(gilt,(-.057,-.171,1.078+.035*s),(.057,-.171,1.078+.035*s),.007)
        rod(gilt,(s*.054,-.171,1.043),(s*.054,-.171,1.113),.007)
    rod(gilt,(0,-.17,1.076),(.065,-.177,1.076),.008)
    pouch(1)
    for i in range(3):
        x=-.126-.042*i
        y=-.14+.033*i
        rim("355863",(x,y,.94),(x,y,1.052),.03)
        rim("633527",(x,y,.971),(x,y,1.013),.034)
        rim(brass,(x,y,1.035),(x,y,1.047),.029)
        rod("a47242",(x,y,1.042),(x,y,1.069),.021)


def padded(c, textile):
    # Inset stitching follows two opposing bias cuts across the gambeson.
    for s,_ in sides:
        for direction in (1,-1):
            for j in range(7):
                band=[]
                for i in range(23):
                    t=i/22
                    z=.987+j*.08+t*.182*direction
                    if 1.123<z<1.515:
                        w=.173+.067*min(1,max(0,(z-1.175)/.257))
                        d=.139+.02*min(1,max(0,(z-1.176)/.216))
                        band.append(((s*w*sin(t*1.29),-d*cos(t*1.29),z),.003))
                if len(band)>1:
                    sweep(textile,*band[::2],n=3) if len(band)>2 else rod(textile,band[0][0],band[-1][0],.003)
    for j in range(3):
        z=1.155+.059*j
        arc(c,(-.066,-.134,z-.006),(0,-.155,z),(.066,-.134,z+.017),.01)
        gem(brass,(.022,-.157,z),.009)


def pauldron(name,s,point,r,c,d,trim):
    steel=name=="steel"
    mail=name=="mail"
    w=r*(1.16 if steel else 1.07)
    def shell(a,h,k):
        return point+V((s*((w*k+.034*h)*sin(a)-.073*h),r*k*-cos(a),
                        h+.032*sin(a)**2*(1 if steel else .51)))
    sections=[(-.046,.972),(-.042,1.04),(-.026,1.053),(-.019,1.013),
              (.018,1),(.063,.917),(.094,.759),(.121,.526),(.135,.18)]
    rings=[[shell(j*pi/16,h,k) for j in range(32)] for h,k in sections]
    start=len(sc.colors)
    loft(c,rings)
    for i,color in enumerate((brass,trim,brass,d if mail else c,c,c,c,c)):
        j=start+1+32*i
        sc.colors[j:j+32]=[color]*32
    for a in (0,pi/2,pi):
        sweep(trim,*[(shell(a,h,k),.007) for h,k in sections[3:]],n=4)
    for a in (.33,.79,1.28,1.86,2.35,2.81):
        gem(gilt,shell(a,-.008,1.008),.0065)
    if mail:
        for i in range(5):
            a=i*.32+.13
            strand("a3c5d7",[(shell(a,h,k),t) for h,k,t in
                  ((.115,.61,.06),(.075,.92,.73),(.043,1.034,.89),(.012,1.05,.03))],
                  .024,(s*sin(a),-cos(a),.4),sides=6)
    elif steel:
        for i in range(3):
            x=.022*i
            strand(trim,[(shell(.33,.008+x,1.028),.37),
                (shell(.96,.044+x,.994),1),(shell(1.43,.077+x,.919),.87),
                (shell(1.65,.093+x*1.9,.986),.01)],.018,(s,-.4,.4),sides=7)
    else:
        for i in range(3):
            a=.25+.41*i
            arc(trim,shell(a,.026,1.018),shell(a+.2,.067,.93),shell(a+.41,.026,1.018),.005)
    for color,k,size in [(brass,1.012,.034),(trim,1.065,.029),
                         ("157d8e" if steel else d,1.113,.021)]:
        gem(color,shell(.07,.041,k),size,.011,size*1.26,n=6)


def tabard(c,d,trim,drop):
    def point(t,u):
        w=.083+.021*t
        return (u*w+.023*t*t,-.171-.044*t+.015*u*u+.009*sin(6*u+t),
                1.047-drop*t+.078*t**3*abs(u))
    fabric([[point(t/14,i/8) for i in range(-8,9)] for t in range(15)],
           lambda i,j: trim if i in (1,14) or j==12 else d if i in (0,15) or j==13 else c,
           (0,.008,0))
    for s,_ in sides:
        strand(trim,[(V(point(t,s*u))+V((0,-.004,0)),r) for t,u,r in
               ((.43,.021,.04),(.59,.29,.9),(.691,.49,.81),(.81,.01,.04))],
               .011,(0,-1,0),sides=5)


def suit(name):
    part()
    coat=name=="coat"
    plate=name=="steel"
    mail=name=="mail"
    metal=plate or mail
    c,d,trim={
        "coat":("217470","113649","dfb66e"),
        "jack":("984931","451f27","d69548"),
        "mail":("315790","162443","c2dfed"),
        "steel":("89a7be","233650","ffd185")
    }[name]
    shape(c,(.919,.209,.143),(.984,.204,.153),(1.101,.18,.139),
          (1.194,.174,.135),(1.292,.193,.148),(1.389,.232,.158),
          (1.49,.244,.154),(1.552,.23,.142),(1.599,.162,.118),(1.614,.089,.105),n=18)
    for s,side in sides:
        def p(t,a):
            z=1.059-(.379 if coat else .306)*t
            r=.218+.091*t+.008*sin(5*a+.34*t)
            r+=.016*sin(9*a+.84*t)*t
            return (s*r*sin(a+.055+t*.069),-(.161+.038*t)*cos(a)+.012*sin(8*a+2*t),
                    z+.059*t*t*abs(cos(a))+.014*sin(2*a*t)-.066*t**3*cos(3*a-.92))
        fabric([[p(t/12,i*pi/32) for i in range(33)] for t in range(13)],
               lambda i,j: trim if i==1 or j==10 else d if i<3 or j>10 else c,(0,.009,0))
        if not metal:
            for j in range(3):
                a=.32+j*.22
                strand(trim,[(V(p(t,a+dt))+V((.005*s,-.006,0)),w) for t,dt,w in
                       ((.607,0,.04),(.751,.06,.93),(.815,.134,.02))],.012,(s*.5,-1,0),sides=5)
        if metal:
            for i in range(3):
                z=1.008-.067*i
                outline=[(s*rx*sin(t),-ry*cos(t),z-.024*sin(t)) for rx,ry in
                         [(.244+.021*i,.181+.012*i)] for t in [.748+.11*k for k in range(17)]]
                fabric([[V(p)+V((0,0,-t*.076)) for p in outline] for t in (0,1)],lambda i,j:d,(-s*.022,0,0))
                sweep(trim,*[(V(p)+V((0,0,-.075)),.004) for p in outline],n=3)
                for k in (1,15):
                    gem(brass,V(outline[k])+V((0,0,-.055)),.007)
        if not plate and (s<0 or mail):
            path=[(s*.153,-.09,1.577),(s*.115,-.141,1.47),(s*.034,-.161,1.37),
                  (-s*.049,-.147,1.271),(-s*.123,-.091,1.081)]
            strand("432427",[(p,w) for p,w in zip(path,[.92,1,1,1,.6])],.033,(0,-1,0),depth=.51)
            for j in (-1,1):
                sweep("a6663d",*[(V(p)+V((j*.017,-.01,-j*s*.014)),.003) for p in path],n=4)
            for i in range(3):
                gem(brass,(s*(.056+.02*i),-.172,1.394+i*.023),.006)
    if plate:
        for j in range(3):
            z=1.133+j*.067
            shape(d,(z,.199,.153),(z+.01,.206,.157),(z+.068,.195,.145))
            shape(brass,(z,.2,.155),(z+.008,.205,.158))
        shape(c,(1.26,.198,.154),(1.344,.227,.17),(1.407,.246,.186),
              (1.49,.249,.17),(1.554,.219,.152),(1.587,.139,.114))
        for s,_ in sides:
            for i in range(3):
                strand(trim,[((0,-.16,1.28+i*.036),.1),((s*.063,-.18,1.377+i*.03),.93),
                     ((s*.138,-.15,1.428+i*.039),.67),((s*.19,-.098,1.51+i*.031),.02)],.014,(0,-1,0))
        strand("b6cbd4",[((0,-.16,1.266),.12),((0,-.19,1.401),1),
                          ((0,-.157,1.539),.23)],.022,(0,-1,0))
        gem(brass,(0,-.194,1.401),.044,.018,.062)
        gem(trim,(0,-.208,1.401),.034,.012,.051)
        gem("148298",(0,-.218,1.401),.025,.012,.038)
        gem("8be6ee",(-.007,-.227,1.417),.008)
    elif mail:
        for s,_ in sides:
            for i in range(7):
                for j in range(8):
                    a=.55+.131*j+.064*(i%2)
                    z=1.17+i*.031
                    x=(.176+i**1.57*.0023)
                    def link(t,h):
                        return (s*x*sin(a+t),-(.146+.002*i)*cos(a+t),z+h)
                    sweep("8b999f" if i%2 else "5f717f",(link(-.069,.011),.004),(link(0,-.008),.005),(link(.069,.011),.004),n=3)
    else:
        padded(d,"8e4f34" if not coat else "376b6a")
    if metal or coat:
        tabard(d,c,trim,.453 if coat else .37)
    if not plate:
        x,z=(0,1.316) if mail else (-.015,1.338) if coat else (-.04,1.38)
        for col,r,y in ((brass,.046,-.175),(trim,.036,-.187),(d,.025,-.196)):
            gem(col,(x,y,z),r,.012,r,n=6)
        front(gilt,-.21,[(x,z+.02),(x+.012,z),(x,z-.02),(x-.012,z)],.01)
    harness()
    for s,side in sides:
        a=V((s*.234,0,1.558))
        part("arm_"+side,a)
        b=V((s*.347,.025,1.22))
        sleeve="4b5663" if mail else d
        sweep(sleeve,(a+V((0,0,.05)),.06),(a,.102),(a.lerp(b,.33),.11),
              (a.lerp(b,.61),.098),(a.lerp(b,.713),.086))
        for t in (.598,.69):
            rim(trim,a.lerp(b,t),a.lerp(b,t+.043),.101 if t<.6 else .096)
        if coat:
            for j in range(3):
                t=.11*j+.107
                rim(c,a.lerp(b,t),a.lerp(b,t+.104),.116)
            for j in range(8):
                y=j*pi/7
                strand(trim if j in (1,6) else "389082",[
                    (a.lerp(b,t)+V((s*r*sin(y),-r*cos(y),.04*sin(y))),w)
                    for t,r,w in ((.049,.066,.08),(.16,.099,.92),(.313,.111,1),
                                  (.58,.099,.68),(.688,.084,.04))],.021,(s*sin(y),-cos(y),.3),sides=5)
            continue
        for j in range(3 if metal else 2):
            t=.18+j*.162
            point=a.lerp(b,t)
            r=.129-.011*j+(.008 if plate else 0)
            if s<0 and not plate:
                r*=.88
            if j==0:
                pauldron(name,s,point,r,c,d,trim)
                continue
            shape(c if j==0 else d,*[(point.z+z,r*k,r*k,point.y,point.x+s*off) for z,k,off in
                ((-.074,.956,.014),(-.061,1.017,.009),(.022,1,0),(.092,.8,-.013),
                 (.122,.523,-.018),(.131,.125,-.022))])
            shape(trim,(point.z-.074,r*.983,r*.983,point.y,point.x+.011*s),
                  (point.z-.061,r*1.036,r*1.036,point.y,point.x+.01*s))
            for i in range(5):
                u=i*.49
                gem(gilt,(point.x+s*(r*sin(u)+.007),point.y-r*cos(u),point.z-.043),.008)
    save(name)


def build():
    for name in styles:
        if name != "merchant":
            keeper(name)
    for name in ("coat","mail","jack","steel"):
        suit(name)
