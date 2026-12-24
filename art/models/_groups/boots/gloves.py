"""Glove family: hollow hand shell with a seam lip, turned cuff, four jointed fingers and a thumb."""
from craft import *
SHELL = [(-.74,.07), (-.30,0), (.36,0), (.74,.06), (.95,.26), (1,.56), (.88,.88), (.58,1), (-.58,1), (-.88,.88), (-1,.56), (-.95,.26)]
OVAL = [(-.80,.15), (-.36,.02), (.36,.02), (.80,.15), (1,.38), (1,.64), (.80,.86), (.36,.98), (-.36,.98), (-.80,.86), (-1,.64), (-1,.38)]
DIGIT = [(-.56,0), (.56,0), (1,.32), (1,.70), (.56,1), (-.56,1), (-1,.70), (-1,.32)]

def plan(P, x0, x1, y0, y1, z, dz=0):
    return [((x0+x1)/2 + u*(x1-x0)/2, y0 + v*(y1-y0), z + dz*(1-v)) for u, v in P]
def tube(path):
    """Eight-sided rings square to a bent centre line of (x, y, z, width, depth)."""
    r = []
    for k, (x, y, z, w, d) in enumerate(path):
        a, b = path[max(k-1, 0)], path[min(k+1, len(path)-1)]; t = Vector((b[0]-a[0], b[1]-a[1], b[2]-a[2])).normalized()
        s = (Vector((1, 0, 0)) - t*t.x).normalized(); n = t.cross(s); n = n if n.y > 0 else -n
        r.append([tuple(Vector((x, y, z)) + s*u*w/2 + n*(v-.5)*d) for u, v in DIGIT])
    return r

def glove(tag, D):
    S = Item(tag, .0003, 535, 415, 1, 552); plate = D['style'] == 'plate'; hard = plate or D.get('hard')
    for k, v in D['colors'].items(): S.mats[k] = S.mats.pop(S.mat(f"{D['label']} {k}", v))
    H = D['hand']; h = Part(S, 'Hand'); o = [plan(OVAL if n < 2 else SHELL, *r[1:3], *r[3:5], r[0]) for n, r in enumerate(H)]; z, a, b, y0, y1 = H[-1]
    g = 6 if plate else 3
    o += [plan(SHELL, a-g, b+g, y0-g-3, y1+g, z+4), plan(SHELL, a-g+4, b+g-4, y0-g+3, y1+g-4, z+14), plan(SHELL, a+9, b-9, y0+15, y1-10, z+15)]
    n = len(H)-1; m = ['shell']*n + ['shell', 'edge', 'seam']
    i = [plan(OVAL if n < 2 else SHELL, r[1]+15, r[2]-15, r[3]+15, r[4]-15, r[0]) for n, r in enumerate(H[:3])] + [plan(SHELL, H[-1][1]+22, H[-1][2]-22, H[-1][3]+20, H[-1][4]-20, H[-2][0])]
    h.loft(o, lambda j, k: ('back' if k <= 2 else 'side') if m[j] == 'shell' else m[j], (None, 'seam'))
    h.loft([o[0]] + i, ['lining']*len(i), (None, 'lining')); h.done(16 if hard else 26)
    # cuff
    C = D['cuff']; c = Part(S, 'Cuff'); (a, b), (y0, y1), zt, zb, ch, w, f = (C[k] for k in ('x', 'y', 'top', 'bottom', 'chamfer', 'rim', 'flare'))
    q = lambda g, z: plan(OVAL, a+g, b-g, y0+g, y1-g, z);
    R = [q(w, zt+18), q(w-6, zt+4), q(ch+3, zt), q(3, zt+ch), q(-f, zb-ch-10), q(-f+2, zb-ch), q(ch, zb), q(w+3, zb-34)]
    c.loft(R + [R[0]], ['lining', 'edge', 'edge', 'cuff', 'edge', 'edge' if not hard else 'seam', 'seam', 'lining']); c.done(0 if hard else 30)
    # fingers
    zr = H[-1][0]; yb, yp = H[-1][3], H[-1][4]
    for name, (x0, x1, t0, t1, zj, tip), curl in zip(('Index', 'Middle', 'Ring', 'Little'), D['fingers'], (4, 0, 3, 10)):
        p = Part(S, name + ' finger'); x0 -= 3; x1 += 2; t0 -= 3; t1 += 2; w, d = x1-x0, min(128, (x1-x0)*1.2); x, xt = (x0+x1)/2, (t0+t1)/2; wt = t1-t0; y = yb+18+d/2+curl; L = tip-zj
        at = lambda s: x + (xt-x)*s
        if plate: P = [(x,y+4,zr+7,w-3,d-4), (at(.3),y,zj-8,w,d), (at(.35),y+1,zj,w-3,d-3), (at(.36),y+3,zj+3,w-7,d-7), (at(.8),y+24,zj+L*.62,wt-6,d*.9), (xt,y+44,tip-22,wt*.72,d*.68), (xt,y+51,tip,wt*.38,d*.38)]; M = ['finger','joint','seam','finger low','finger low','finger low']
        else: P = [(x,y+4,zr+7,w-4,d-4), (at(.3),y,zj-8,w,d), (at(.4),y+3,zj+8,w,d-1), (at(.8),y+22,zj+L*.62,wt-2,d*.92), (xt,y+40,tip-30,wt*.84,d*.78), (xt,y+49,tip-9,wt*.56,d*.54), (xt,y+52,tip,wt*.26,d*.26)]; M = ['finger','finger','finger low','finger low','finger low','finger low']
        p.loft(tube(P), M, ('finger', 'finger low')); p.done(24 if hard else 40)
    T = D['thumb']; p = Part(S, 'Thumb'); r = tube(T)
    p.loft(r, ['finger']*(len(T)-3) + ['finger low']*2, ('finger', 'finger low')); p.done(24 if hard else 40)
    S.finish(.088)
