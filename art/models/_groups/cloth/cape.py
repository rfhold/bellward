"""Capes draped over the measured shoulders. Lengths are millimetres around the Chest bone head: (x, y, -height).
Angle 0 is the rear centre, 90 the side, 180 the front centre. The front edge starts at the clasp and sweeps back past the elbows."""
from cloth import *
CY = -28
def P(x, y, h): return (x, y, (1170 - h))
# height: half width, front depth, rear depth, front-edge angle, tilt (rear up, front down)
FORM = table([(-1462, (190, 161, 161, 172, 36)), (-1425, (216, 182, 168, 171, 32)), (-1385, (243, 198, 176, 168, 25)), (-1300, (276, 214, 192, 159, 15)), (-1200, (302, 220, 213, 149, 8)),
              (-1090, (327, 220, 237, 135, 2)), (-970, (354, 214, 266, 117, 0)), (-850, (381, 208, 294, 104, 0)), (-740, (406, 204, 320, 97, 0))])
def at(h, phi, out=0, form=FORM):
    """Point on the drape at nominal height h and angle phi, pushed out by out mm."""
    q = max(0, 900 - h) / 160; h -= 16 * q * math.cos(math.radians(phi)) - out * .25 * q * (out < 0)
    a, bf, br, _, tilt = form(-h); r = math.radians(phi); c = math.cos(r)
    return P((a + out) * math.sin(r), CY + (br if c > 0 else bf) * c + out * c, h + tilt * c)
def edge(h, form=FORM): return form(-h)[3]
def collar(S, mats, dh=0, fat=1.0, n=11, end=179.5):
    """Rolled collar resting on the shoulders, open behind the clasp. mats: inside, top, face, lower face, underside, back."""
    k = S.part('Rolled collar'); st = []
    for i in range(-n, n + 1):
        phi = end * i / n; r = math.radians(phi); c = math.cos(r); h = 1512 + dh + (30 if c > 0 else 40) * c; q = []
        for a, z in ((122, 0), (150, 12), (186, -4), (212, -34), (218, -62 * fat), (207, -80 * fat), (196, -66), (125, -22)):
            b = 98 + (a - 122) * .93; q.append(P(a * math.sin(r), CY + b * c, h + z))
        st.append(q)
    k.loft(st, lambda j, i: mats[i], mats[1]); return k.done()
def ring(S, h, y, rx, rz, w, mats, lean=.22, n=18):
    """Bevelled oval ring clasp."""
    k = S.part('Brass ring clasp'); R = []
    for i in range(n):
        t = 2 * math.pi * i / n; c, s = math.cos(t), math.sin(t)
        R.append([P((rx + d) * c, y + dy + lean * (rz + d) * s, h + (rz + d) * s) for d, dy in ((0, -4), (-w * .3, -17), (-w * .68, -17), (-w, -5), (-w * .85, 15), (-w * .12, 15))])
    k.loft(R, lambda j, i: mats[i]); return k.done()
def drape(S, name, rows, n, fold, amp, mats, trim=None, hem=1, t=.007, form=FORM):
    """Cape body. mats: main, trim, inner, inner hem. trim(h) is the front band width in mm; the last hem rows use the trim material."""
    k = S.part(name, True); G = []
    for h in rows:
        e = edge(h, form); r = [at(h, 0, fold[0] * amp(h), form)]; a = form(-h)[0]
        for i in range(1, n + 1): r.append(at(h, (e - math.degrees(trim(h) / a if trim else 0)) * i / n, fold[i] * amp(h), form))
        if trim: r.append(at(h, e, 0, form))
        G.append(r)
    m = len(G) - 1
    k.grid(G, lambda j, i: mats[1] if j >= m - hem or trim and i == n else mats[0], run=lambda j, i: None if j >= m - hem or trim and i == n else ('fold', i)); k.out = P(0, CY, 1150)
    z = -(rows[-1 - hem] - 1170); k.shell(t, lambda p: mats[3] if p[2] > z + 8 else mats[2], mats[1]); return k.done()
def facing(S, name, rows, width, mats, lift=9, form=FORM):
    """Lining turned back over the outside of both front edges."""
    for s, side in ((1, 'L'), (-1, 'R')):
        k = S.part(f'{name}.{side}'); st = []
        for h in rows:
            e = edge(h, form); d = math.degrees(width(h) / form(-h)[0]); q = [at(h, e - d * f, o, form) for f, o in ((1, lift), (.5, lift + 2), (0, lift), (-.02, 1), (-.02, -9), (.10, -9), (.12, -1), (.5, 0), (1, -1))]
            st.append([(p[0] * s, p[1], p[2]) for p in q])
        k.loft(st, lambda j, i: mats[0] if i < 7 else mats[1], mats[1]); k.done()
def leaf(S, name, phi, w, h0, h1, out, form, mats, crease=11, lean=0, prof=None, tuck=1):
    """Pointed leaf with a centre crease, lying on the drape from root height h0 to tip height h1."""
    k = S.part(name); st = []
    for t, f in prof or ((0, .62), (.40, 1), (.64, .93), (.84, .54), (1, .035)):
        h = h0 + (h1 - h0) * t; a = form(-h)[0]; c = phi + lean * t; d = math.degrees(w * f / a); lift = out * (tuck + (1 - tuck) * min(1, t / .5)) + 14 * t
        r = [at(h + 10 * abs(u) * (t < .9), c + d * u, lift + crease * (1 - abs(u)) * (1 if t < 1 else .3), form) for u in (-1, -.5, 0, .5, 1)]
        b = [at(h + 10 * abs(u) * (t < .9), c + d * u, lift + crease * (1 - abs(u)) * (1 if t < 1 else .3) - 8, form) for u in (1, .5, 0, -.5, -1)]
        st.append(r + b)
    k.loft(st, lambda j, i: mats[0] if i in (0, 1) else mats[1] if i in (2, 3) else mats[2], mats[2]); return k.done()
