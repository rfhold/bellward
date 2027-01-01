"""Clips of the Spider Queen. She is restless: she darts within three to five pictures, then nothing of her moves, then she darts again. Only the full abdomen is slow: its front half comes late, its rear half later still. The crown of thorns snaps up before every blow."""
from cmath import phase
from math import cos, degrees, pi, radians, sin, tanh, tau

import numpy as np

import many
import motion
from many import each, stand
from motion import K, bump, smooth
from rig import Pose

RIG, ANCHORS = None, None    # build.py hands them over


def warp(fn, *keys):
    """The clip fn with its parts stretched: keys are (seconds now, share of the old clip)."""
    return lambda s, t, T: fn(s, float(np.interp(t, *zip(*keys))), 1.)


def heavy(fn):
    """The abdomen hangs low, so it swings down less, and so does she."""
    def go(s, t, T):
        p = fn(s, t, T); a, *b = p.turns['Abdomen']; p.turns['Abdomen'] = (a * (.3 if a < 0 else 1), *b); p.move[1] *= .7 if p.move[1] < 0 else 1; return p
    return go


def poise(p, h, left, right):
    """The forelegs hang in the air, up by so much of their way: high and apart, so that the face between them stays free."""
    for leg, k, w in (('L1', 1, left), ('R1', -1, right)):
        if w: f = p.feet.setdefault(leg, {}); f['y'] = f.get('y', 0) + 1.30 * h * w; f['z'] = f.get('z', 0) - .34 * h * w; f['x'] = f.get('x', 0) + k * .42 * h * w; f['fold'] = f.get('fold', 0) - 10 * w
    w = (left + right) / 2; p.add(Hips=(-5 * w, 0), Abdomen=(4 * w, 0), Head=(4 * w, 0)); p.move += [0, .02 * h * w, -.04 * h * w]


ORDER = [q[0] for q in each()]
REST = dict(at=(0, 0, 0), hips=(0, 0, 0), abd=(0, 0, 0), head=(0, 0, 0), palps=(0, 0, 0), fangs=(0, 0), up=(1, 1), tip=(0, 0, 0), crown=(0, 0, 0))


def shape(s, r, legs, feet):
    """One pose from its rows, as in the spider. at: way of the body in heights of the back; up: how far the forelegs hang in the air; legs: {leg: (share, forward, lift, knee, foot)} in the air; feet: {leg: {x, z, y..}} on the ground."""
    p = Pose(); h = s.size; p.move += [h * v for v in r['at']]
    p.add(Hips=tuple(r['hips']), Abdomen=tuple(r['abd']), Head=tuple(r['head']), Palps=tuple(r['palps']), Fang_L=(r['fangs'][0], 0), Fang_R=(r['fangs'][1], 0), Abdomen2=tuple(r['tip']), Crown=tuple(r['crown']))
    for leg, m, i, g in each(): p.feet[leg] = dict(feet.get(leg, {}))
    poise(p, h, *r['up'])
    for leg, (share, *way) in legs.items():
        if share > 1e-4: p.limp[leg] = (min(1., share), tuple(way)); p.feet[leg]['y'] = max(p.feet[leg].get('y', 0), .001 * h)
    return p


def play(keys, T, steps=(), shake=(), loop=False):
    """A clip from key poses [(seconds, {row: value})]; a key names only the rows it sets. Leg names are rows too. steps: (leg, from, to, out, ahead, lift), counted from the stance. shake: (row, size, times a second, from, to)."""
    rows = {}
    for c in {c for _, k in keys for c in k}:
        row = [(t, tuple(k[c])) for t, k in keys if c in k]; row = [q for q, n in zip(row, row[1:] + [(1e9, ())]) if n[0] - q[0] > 1e-4]; rest = REST.get(c); rest = rest or (0., *row[0][1][1:])
        if row[0][0] > 0: row.insert(0, (0., rest))
        if row[-1][0] < T - 1e-6: row.append((T, row[0][1] if loop else rest if c in REST else (0., *row[-1][1][1:])))
        rows[c] = row
    def fn(s, t, _):
        r = dict(REST) | {c: np.array(motion.KK(t, *row), float) for c, row in rows.items()}; h = s.size; feet = {}
        for c, size, hz, a, b in shake: r[c] = np.array(r[c], float) + np.array(size, float) * sin(tau * hz * (t - a)) * bump(t, a, b)
        for leg, m, i, g in each():
            x = z = y = fold = 0.
            for w, a, b, out, ahead, lift in steps:
                if w != leg or t <= a: continue
                u = min(1., (t - a) / (b - a)); q = smooth(u); x += (out - x) * q; z += (ahead - z) * q
                if u < 1: y = lift * sin(pi * u); fold = -14 * sin(pi * u)
            feet[leg] = dict(x=m * h * x, z=h * z, y=h * y, fold=fold)
        return shape(s, {c: v for c, v in r.items() if c in REST}, {c: tuple(v) for c, v in r.items() if c not in REST}, feet)
    return stand(fn)


def darts(T, *beats):
    """Keys for play: (when, how long, {row: value}). Each row stays where it is until its next beat, so she is still between them."""
    now = dict(REST); keys = [(0., dict(now))]
    for t, d, k in beats:
        keys.append((t, {c: now[c] for c in k})); now |= k; keys.append((t + d, dict(k)))
    used = {c for _, _, k in beats for c in k}; return [(t, {c: v for c, v in k.items() if c in used}) for t, k in keys]


def after(fn, name, loop=False):
    """The rear of the abdomen and the crown come after the body, and do by themselves what EXTRA says."""
    def turned(s, t, T): p = fn(s, t % T if loop else min(T, max(0., t)), T).turns; g = lambda n: np.array(p.get(n, (0, 0, 0)), float); return g('Hips') + g('Abdomen'), g('Hips') + g('Head')
    def go(s, t, T):
        p = fn(s, t, T); w = 1. if loop else max(0., min(1., t / .10, (T - t) / .10, *(abs(t - q) / .12 for q in STILL.get(name, ())))); (a, h), (b, g) = turned(s, t, T), turned(s, t - .10, T); _, e = turned(s, t - .05, T)
        soft = lambda v, most: tuple(w * most * tanh(x / most) for x in v)
        p.add(Abdomen2=soft(.75 * (b - a), 17), Crown=soft(.8 * (e - h), 14))
        for joint, row in EXTRA.get(name, {}).items(): p.add(**{joint: tuple(motion.KK(t, *row)) if t <= row[-1][0] else row[-1][1]})
        return p
    return go


STILL = dict(Spray=(26 / 30, 68 / 30))    # where a hold begins and ends nothing lags, so that it closes
UP, NO = (24, 0, 0), (0, 0, 0)
LAY = (28 / 30, 46 / 30, 64 / 30)
BEAT = (25, 37, 49, 55, 61)
EXTRA = {'StabLeft': dict(Crown=[(0, NO), (.05, NO), (.16, UP), (.52, UP), (.64, (-12, 0, 0)), (1.0, NO)]), 'Striking': dict(Crown=[(0, NO), (.06, NO), (.20, UP), (.76, UP), (.90, (-12, 0, 0)), (1.25, NO)]), 'Bite': dict(Abdomen2=[(0, NO), (.2, (10, 0, 0)), (.7, (12, 0, 0)), (1.2, (8, 0, 0)), (1.6, NO)], Crown=[(0, NO), (.10, NO), (.24, UP), (.74, UP), (.90, (-10, 0, 0)), (1.3, NO)]),
         'Spray': dict(Crown=[(0, NO), (.05, NO), (.17, (30, 0, 0)), (.5, (26, 0, 0)), (2.2667, (26, 0, 0)), (2.5, NO)], Abdomen2=[(0, NO), (.5, (12, 0, 0)), (.76, (14, 0, 0)), (.8667, (-6, 0, 0)), (1.3, (4, 0, 0)), (1.8, (-3, 0, 0)), (2.2667, (-6, 0, 0)), (2.6, NO)]),
         'Web': dict(Crown=[(0, NO), (.30, (-16, 0, 0)), (1.0, (-16, 0, 0)), (1.4, NO)], Abdomen2=[(0, NO), (.45, (-14, 0, 0)), (.66, (-20, 0, 0)), (.80, (14, 0, 0)), (.95, (20, 0, 0)), (1.3, (-8, 0, 0)), (1.55, NO)]),
         'Lay': dict(Abdomen2=[(0, NO), (.50, (4, 0, 0))] + [q for a in LAY for q in ((a - .22, (13, 0, 0)), (a, (-16, 0, 0)), (a + .14, (-10, 0, 0)))] + [(LAY[2] + .5, NO)]),
         'Call': dict(Crown=[(0, NO), (.08, NO), (.24, UP)] + [q for b in BEAT for q in ((b / 30 - .03, UP), (b / 30 + .03, (-8, 0, 0)), (b / 30 + .14, UP))] + [(2.5, NO)], Abdomen2=[(0, NO), (.5, (12, 0, 0))] + [q for b in BEAT for q in ((b / 30, (12, 0, 0)), (b / 30 + .07, (-14, 0, 0)), (b / 30 + .17, (12, 0, 0)))] + [(2.55, NO)]),
         'Falling': dict(Crown=[(0, NO), (.20, (30, 0, 0)), (.60, (26, 0, 0)), (1.1, (-26, 0, 0))], Abdomen2=[(0, NO), (1.0, NO), (1.3, (-12, 0, 0)), (1.6, (4, 0, 0)), (2.0, NO)]), 'Rising': dict(Crown=[(0, (-26, 0, 0)), (1.2, (-20, 0, 0)), (1.8, UP), (2.3, NO)]),
         'Drop': dict(Crown=[(0, UP), (.6, UP), (.72, (-14, 0, 0)), (.95, UP), (1.5, NO)]), 'Hurt': dict(Crown=[(0, NO), (.05, (-24, 0, 0)), (.24, (-20, 0, 0)), (.36, UP), (.62, NO)])}


def plain(leg, way):
    """Turns from the pose of rest for (forward, how steep femur, tibia and foot stand)."""
    f, l, a, b = way; q = [degrees(phase(x)) for x in RIG.plane(RIG.legs[leg])[2]]; return f, l - q[0], a - l - q[1] + q[0], b - a - q[2] + q[1]


def also(p, leg, share, way):
    """This leg hangs in the air as well, mixed by share with what the clip already does with it."""
    if share < 1e-4: return
    old, was = p.limp.get(leg, (0., None)); way = plain(leg, way); p.limp[leg] = (min(1., share + old), way if was is None else tuple((a * share + b * old) / (share + old) for a, b in zip(way, was))); f = p.feet.setdefault(leg, {}); f['y'] = f.get('y', 0) + 1e-6


def anchored(fn, name, places):
    """The clip with the body moved, smoothly over its whole length, so that an anchor is exactly where the rules have it: places [(seconds, (x, y, z))]."""
    ways = {}
    def go(s, t, T):
        if T not in ways:
            joint, point = ANCHORS[name]; row = [(0., (0, 0, 0))]
            for at, place in places: R, move = RIG.solve(fn(s, at, T)); W, P = RIG.world(R, move); row.append((at, tuple(np.array(place) - P[joint] - W[joint] @ (np.array(point) - RIG.at[joint]))))
            RIG.short.clear(); ways[T] = row + [(T, (0, 0, 0))]
        p = fn(s, t, T); p.move += motion.KK(t, *ways[T]); return p
    return go


def gait(S, frames, spans, lift, rows, ahead):
    """A round of S heights. spans: {leg: [(lands, leaves)]}; a leg without spans is held up."""
    def fn(s, t, T):
        u = round(t / T, 9) % 1; h = s.size; r = dict(REST, up=(0, 0)) | {c: np.array(motion.ring_of(u, *row)) for c, row in rows.items()}; feet = {}
        for leg, m, i, g in each():
            if leg not in spans: continue
            sp = [(a, b, S * (b - a) / 2 + ahead[i]) for a, b in spans[leg]]; z, y, w, n = motion.tread(u, S, sp, lift[i]); q = 0. if w is None else sin(pi * w)
            feet[leg] = dict(x=m * h * (.10, -.03, -.03, -.06)[i] * q, y=h * y if w is None else max(h * y, 1e-5), z=h * z, fold=-14 * q, lean=(8, 4, -3, -8)[i] * q)
        return shape(s, r, {}, feet)
    return fn


def lagging(fn):
    """The full abdomen comes after the body."""
    def height(s, t, T): p = fn(s, min(T, max(0., t)), T); return p.move[1] + .6 * sin(radians(p.turns.get('Hips', (0, 0, 0))[0]))
    def go(s, t, T):
        p = fn(s, t, T); d = .05; up = (height(s, t - .07 - d, T) - 2 * height(s, t - .07, T) + height(s, t - .07 + d, T)) / d ** 2; p.add(Abdomen=(8 * tanh(up / 14) * min(1., t / .12, (T - t) / .12), 0)); return p
    return go


def poised(fn, start=1, end=1, off=.34, on=.46):
    """The clip leaves the raised forelegs and comes back to them."""
    def go(s, t, T): p = fn(s, t, T); w = max((1 - smooth(t / off)) * start, (1 - smooth((T - t) / on)) * end); poise(p, s.size, w, w); return p
    return go


def brooding():
    """She looks left, she looks right, each time at once, and is dead still in between. A blade shoots down, knocks twice, listens, is up again; a jerk of the whole body to the side, the feelers tremble. Only the abdomen heaves on, slow and heavy."""
    T = 6.0
    return play(darts(T, (.42, .09, dict(head=(2, 17, 6), palps=(-14, 0, 0), hips=(1, 4, 0))), (.44, .50, dict(abd=(3, -5, -2))), (.90, .08, dict(head=(-4, -13, -5), hips=(0, -3, 0), palps=(-4, 0, 0))), (1.36, .12, dict(up=(.03, 1.08), at=(.07, -.06, .07), hips=(4, 7, 2), head=(4, 11, 0), palps=(-12, 0, 0))), (1.40, .60, dict(abd=(8, -10, -4))),
                      (1.58, .05, dict(up=(.20, 1.08))), (1.63, .05, dict(up=(.03, 1.08))), (1.76, .05, dict(up=(.24, 1.08))), (1.81, .05, dict(up=(.03, 1.08))), (2.52, .12, dict(up=(1.18, 1.02), at=(.02, .07, -.07), hips=(-5, 2, 0), head=(-4, 2, 0), palps=(-2, 0, 0), crown=(20, 0, 0))), (2.56, .6, dict(abd=(-3, 4, 1))), (2.90, .20, dict(up=(1, 1), at=(.01, .01, -.01), hips=(0, 0, 0), crown=(0, 0, 0))),
                      (3.36, .11, dict(at=(-.11, -.05, .02), hips=(2, -10, -3), head=(2, -6, -3))), (3.40, .6, dict(abd=(6, 10, 4))), (3.74, .07, dict(head=(-5, 13, 7), palps=(-20, 0, 0))), (4.30, .12, dict(up=(1.08, .03), at=(-.08, -.08, .07), hips=(5, -8, -2), head=(5, -12, 0), palps=(-10, 0, 0))), (4.50, .05, dict(up=(1.08, .24))), (4.55, .05, dict(up=(1.08, .03))), (5.16, .12, dict(up=(1, 1.16), at=(0, .05, -.05), hips=(-4, -1, 0), head=(-3, 0, 0), palps=(0, 0, 0))), (5.20, .55, dict(abd=(0, 0, 0))), (5.50, .18, dict(up=(1, 1), at=(0, 0, 0), hips=(0, 0, 0), head=(0, 0, 0))), (T - .01, .01, dict(palps=(0, 0, 0)))),
                T, [('R4', 1.38, 1.52, .02, .12, .14), ('L3', 1.48, 1.62, .03, -.08, .13), ('R4', 2.54, 2.68, 0, 0, .12), ('L3', 2.62, 2.76, 0, 0, .12), ('R2', 3.37, 3.49, .10, .03, .13), ('R4', 3.42, 3.54, .09, .05, .13), ('L3', 3.47, 3.59, -.08, 0, .13), ('L4', 4.33, 4.47, .02, .12, .14), ('R3', 4.40, 4.54, .03, -.08, .13), ('R2', 5.18, 5.30, 0, 0, .12), ('L4', 5.22, 5.36, 0, 0, .12), ('R4', 5.28, 5.42, 0, 0, .12), ('R3', 5.34, 5.48, 0, 0, .12), ('L3', 5.40, 5.54, 0, 0, .12)],
                [('abd', (1.6, 0, 0), .5, 0, T), ('tip', (-3.5, 0, 0), .5, .25, T), ('palps', (0, 0, 9), 11, 3.80, 4.26), ('head', (0, 0, 2), 9, 3.82, 4.2)], loop=True)


def walking(s):
    """Six legs carry her one after the other and she glides over them; the forelegs reach out high and only touch the ground to feel it."""
    sp = {}
    for side, o in (('L', 0.), ('R', .5)):
        for i, a in ((4, 0.), (3, .17), (2, .34)): x = (a + o) % 1; sp[f'{side}{i}'] = [(x, x + .71)]
        x = (.62 + o) % 1; sp[f'{side}1'] = [(x, x + .26)]
    return gait(s.walk[0], s.walk[1], sp, (.58, .22, .20, .20), dict(
        at=[(0, (.06, -.06, .01)), (.12, (.07, -.05, .03)), (.28, (.01, .035, .0)), (.5, (-.06, -.06, .01)), (.62, (-.07, -.05, .03)), (.78, (-.01, .035, 0))], hips=[(.02, (3, 6, 4)), (.16, (2, 5, 3)), (.30, (-4, 1, 0)), (.52, (3, -6, -4)), (.66, (2, -5, -3)), (.80, (-4, -1, 0))],
        abd=[(.02, (3, 6, -2)), (.22, (8, -4, -5)), (.40, (4, -10, -3)), (.52, (3, -6, 2)), (.72, (8, 4, 5)), (.90, (4, 10, 3))], head=[(.05, (1, -12, -3)), (.36, (3, -11, -3)), (.46, (-2, 10, 3)), (.55, (1, 12, 3)), (.86, (3, 11, 3)), (.96, (-2, -10, -3))], palps=[(.05, (-16, 0, 6)), (.15, (-2, 0, -4)), (.30, (-14, 0, 5)), (.55, (-16, 0, 6)), (.65, (-2, 0, -4)), (.80, (-14, 0, 5))]), s.walk[4])


def charging(s):
    """Low and fast on six legs, three at a time, with both blades held out ahead like lances; the abdomen pumps behind."""
    sp = {leg: [(a, a + .44)] for leg, a in dict(L2=.02, R3=0., L4=-.02, R2=.52, L3=.50, R4=.48).items()}
    return gait(s.run[0], s.run[1], sp, (0, .32, .28, .26), dict(up=[(.10, (.82, .58)), (.35, (.72, .70)), (.60, (.58, .82)), (.85, (.70, .72))],
        crown=[(0, (20, 0, 0)), (.5, (24, 0, 0))], at=[(.08, (.04, -.23, .05)), (.30, (.01, -.07, .12)), (.58, (-.04, -.23, .05)), (.80, (-.01, -.07, .12))], hips=[(.08, (11, 5, 5)), (.30, (1, 1, 0)), (.58, (11, -5, -5)), (.80, (1, -1, 0))],
        abd=[(.18, (13, -6, -5)), (.42, (-3, -3, 0)), (.68, (13, 6, 5)), (.92, (-3, 3, 0))], head=[(.1, (-7, -3, 0)), (.6, (-7, 3, 0))], palps=[(0, (-22, 0, 0)), (.5, (-28, 0, 0))], fangs=[(0, (-26, -34)), (.5, (-34, -26))]), s.run[4])


def threatening():
    """Reared up, blades and second legs spread wide, fangs open. She sways, and strikes the air with one blade, then with the other."""
    wide = lambda a, b: dict(L1=(1, 2, 58 + a, 52 + 1.5 * a, -14 + a, 1), R1=(1, 2, 58 + b, 52 + 1.5 * b, -14 + b, 1), L2=(1, -6, 42 + a * .4, 8, -46, 1), R2=(1, -6, 42 + b * .4, 8, -46, 1)); q = dict(at=(0, .16, -.26), hips=(-25, 0, 0), abd=(17, 0, 0), head=(0, 0, 0), palps=(-34, 0, 0), fangs=(-58, -58), up=(0, 0)); T = 80 / 30
    return play([(0, q | wide(0, 0)), (.60, q | wide(8, -4) | dict(at=(.05, .18, -.28), hips=(-27, 6, 2), abd=(20, -7, 0))), (.74, q | wide(-26, -2) | dict(at=(.03, .08, -.14), hips=(-19, 2, 0), abd=(8, -4, 0), fangs=(-30, -30))), (1.15, q | wide(4, 2) | dict(abd=(19, 3, 0))), (1.75, q | wide(-4, 8) | dict(at=(-.05, .18, -.28), hips=(-27, -6, -2), abd=(20, 7, 0))), (1.89, q | wide(-2, -26) | dict(at=(-.03, .08, -.14), hips=(-19, -2, 0), abd=(8, 4, 0), fangs=(-30, -30))), (2.25, q | wide(1, 3) | dict(abd=(19, -2, 0))), (T, q | wide(0, 0))], T, (), (), loop=True)


def flinching():
    """A mountain that is struck: she gives way to one side, both blades shut before her face, and the abdomen swings on after she stands again."""
    return play([(.055, dict(at=(-.25, -.07, -.24), hips=(-6, -15, 11), abd=(4, 4, -4), head=(-10, -10, 0), palps=(-32, 0, 0), fangs=(-44, -44), up=(1.20, 1.34))), (.22, dict(at=(-.27, -.10, -.25), hips=(-3, -17, 8), abd=(22, 18, 5), head=(-5, -8, 0), up=(1.26, 1.30))), (.40, dict(at=(.02, .0, .02), hips=(3, 3, -3), abd=(-2, -9, -4), head=(3, -2, 0), palps=(-10, 0, 0), fangs=(-14, -14), up=(1.06, 1.08))), (.64, dict(at=(0, .01, 0), abd=(4, 3, 0))), (.8, {})], .8,
                [('L2', .01, .10, -.12, -.10, .16), ('R3', .04, .13, .08, -.06, .12), ('R4', .08, .17, .08, -.10, .12), ('L2', .30, .42, 0, 0, .12), ('R3', .36, .48, 0, 0, .12), ('R4', .42, .54, 0, 0, .12)])


def dying(s, t, T):
    """She rears once more with both blades to the roof, hangs there, and goes over by her own weight; the legs close last."""
    x = K(t, (0, 0), (.50, .03), (.78, .14), (1.42, .62), (1.70, .78), (T, 1)); p = many.falling(s, x, 1.); h = s.size; up = K(t, (0, 0), (.42, 1), (.60, .9), (1.0, 0), (T, 0))
    p.move += [0, h * .10 * up, -h * .18 * up]; p.add(Hips=(-27 * up, 7 * sin(tau * 2.2 * t) * up), Abdomen=(16 * up, 0), Head=(-10 * up, 6 * sin(tau * 2.2 * t) * up), Fang_L=(-40 * up, 0), Fang_R=(-40 * up, 0)); w = K(t, (0, 1), (.42, 1.55), (.62, 1.5), (1.05, 0), (T, 0)); poise(p, h, w, w); tall = K(t, (0, 0), (.06, 0), (.36, 1), (.60, 1), (.90, 0), (T, 0))
    for leg, a in (('L1', 0), ('R1', 9)): also(p, leg, tall, (-4, 58 - a, 76 + 9 * sin(tau * 2.5 * t), 50 - a))
    return p


def righting(s, t, T):
    """The abdomen is too heavy: she swings it twice before it takes her over."""
    x = t / T; w = K(x, (0, 0), (.14, .03), (.27, .29), (.37, .20), (.48, .31), (.63, .60), (.76, .76), (1, 1)); p = many.rising(s, w, 1.); h = s.size
    p.move += [h * .08 * sin(tau * 2 * x) * bump(x, .16, .50), 0, 0]; p.add(Hips=(0, 0, 11 * sin(tau * 3 * (x - .16)) * bump(x, .16, .48)), Abdomen=(13 * bump(x, .60, .80) - 9 * bump(x, .78, .96), 0)); return p


def feeding():
    """Both blades hold the prey down before her. She tears upward, stops, chews while the abdomen heaves, and takes the next piece from the other side."""
    low = dict(at=(0, -.06, .16), hips=(7, 0, 0), abd=(0, 0, 0), head=(8, 0, 0), palps=(-22, 0, 0), fangs=(-44, -22), up=(0, 0)); T = 5.5
    tear = lambda k: dict(at=(.04 * k, .04, .02), hips=(-1, 5 * k, 2 * k), abd=(8, -6 * k, 0), head=(-6, 9 * k, 7 * k), palps=(-32, 0, 6 * k), fangs=(-10, -10))
    keys = [(0, low), (.50, low | dict(fangs=(-20, -46))), (.95, low | dict(head=(11, 4, 0), fangs=(-50, -50))), (1.15, tear(1)), (1.60, tear(1) | dict(fangs=(-30, -12), abd=(-1, -2, 0))), (2.05, tear(1) | dict(fangs=(-12, -30), abd=(6, 3, 0))), (2.60, low | dict(fangs=(-46, -20))), (3.20, low | dict(head=(11, -4, 0), at=(0, -.09, .18), fangs=(-50, -50))), (3.42, tear(-1)), (3.90, tear(-1) | dict(fangs=(-12, -32), abd=(-1, 2, 0))), (4.35, tear(-1) | dict(fangs=(-30, -12), abd=(6, -3, 0))), (4.95, low), (T, low)]
    return play(keys, T, [('L1', -1, -.5, -.16, -.62, 0), ('R1', -1, -.5, -.16, -.56, 0)], [('abd', (1.5, 0, 0), 6 / 5.5, 0, T)], loop=True)


def springing():
    """Far down on all legs, then the whole weight goes up, hangs, and comes down flat; the abdomen slaps after."""
    trail = lambda q: dict(L3=(q, -20, 10, 18, 12), R3=(q, -20, 8, 18, 12), L4=(q, -30, 4, 32, 24), R4=(q, -30, 5, 32, 24), L2=(q, 6, 10, 12, 8), R2=(q, 8, 9, 12, 8)); a, b = 13 / 30, 27 / 30
    return play([(.28, dict(at=(0, -.25, -.14), hips=(-5, 0, 0), abd=(17, 0, 0), up=(.7, .7)) | trail(0)), (a, dict(at=(0, -.02, .02), hips=(-15, 0, 0), abd=(8, 0, 0), up=(1.0, 1.0)) | trail(0)), (.56, dict(at=(0, .40, .12), hips=(-12, 0, 0), abd=(-18, 0, 0), palps=(-26, 0, 0), up=(1.2, 1.2)) | trail(1)), (.68, dict(at=(0, .46, .15), hips=(0, 0, 0), abd=(0, 0, 0)) | trail(.9)), (b, dict(at=(0, .02, .08), hips=(5, 0, 0), abd=(20, 0, 0), up=(.6, .6)) | trail(0)), (1.02, dict(at=(0, -.20, .05), hips=(2, 0, 0), abd=(0, 0, 0), up=(.5, .5))), (1.24, dict(at=(0, .04, -.03), hips=(-3, 0, 0), abd=(9, 0, 0), up=(1.05, 1.05))), (1.5, {})], 1.5,
                [(leg, a, b - .03, .10, .05, .02) for leg in ORDER[2:]] + [(leg, 1.06 + .03 * n, 1.26 + .03 * n, 0, 0, .10) for n, leg in enumerate(ORDER[2:])])


def spinning():
    """Head down, all legs braced, and the great abdomen rises over her back and hurls the net; it falls back slowly and rocks."""
    h = 24 / 30
    keys = [(.12, dict(at=(0, .10, .08), hips=(-8, 0, 0), abd=(-10, 0, 0), up=(.8, .8))), (.28, dict(at=(0, .05, -.12), hips=(20, 0, 0), abd=(56, 0, 0), head=(-19, 0, 0), up=(0, 0))), (.44, dict(at=(0, .06, -.15), hips=(20, 0, 0), abd=(50, 0, 0), head=(-19, 0, 0), up=(0, 0))), (.58, dict(at=(0, .09, -.15), hips=(22, 0, 0), abd=(62, 0, 0), head=(-20, 0, 0), palps=(-34, 0, 0), up=(0, 0))), (.68, dict(at=(0, .16, -.10), hips=(27, 0, 0), abd=(76, 0, 0), head=(-24, 0, 0), up=(0, 0))), (h, dict(at=(0, .14, .10), hips=(36, 0, 0), abd=(102, 0, 0), head=(-27, 0, 0), up=(0, 0))), (.94, dict(at=(0, .10, .10), hips=(34, 0, 0), abd=(104, 0, 0), head=(-27, 0, 0), up=(0, 0))), (1.24, dict(at=(0, -.02, .0), hips=(10, 0, 0), abd=(28, 0, 0), up=(.3, .3))), (1.42, dict(at=(0, -.03, -.05), hips=(-3, 0, 0), abd=(-3, 0, 0), up=(.9, .9))), (1.58, dict(abd=(4, 0, 0))), (52 / 30, {})]
    return anchored(after(play(keys, 52 / 30, [('L3', .12, .24, .10, .10, .12), ('R3', .16, .28, .10, .10, .12), ('L4', .20, .32, .10, .12, .12), ('R4', .24, .36, .10, .12, .12), ('L3', 1.24, 1.44, 0, 0, .10), ('R3', 1.28, 1.48, 0, 0, .10), ('L4', 1.32, 1.52, 0, 0, .10), ('R4', 1.36, 1.56, 0, 0, .10)]), 'Web'), 'Spinner', [(h, (0, 2.5515, 1.4734))])


def climbing(s, t, T):
    """Hand over hand; the abdomen hangs from her like a sack and swings after every pull."""
    p = many.climb(s, t, T); w = tau * t / T; p.add(Abdomen=(5 * sin(2 * w - 1.3), 0, 12 * sin(w - 1.0)), Hips=(0, 0, 3 * sin(w)), Head=(0, 0, -5 * sin(w - .3))); return p


def dropping(s, t, T):
    """She comes down spread out, the ground takes her to the belly, the abdomen strikes it and bounces; then the blades go up."""
    p = many.drop(s, t, T); a = s.fall; k = lambda *q: K(t, *q); shut = k((0, 0), (.04, 0), (.15, 1), (.26, 1), (.44, 0), (T, 0))   # the legs fold as she lets go: that is the sign to get away
    for leg, m, i, g in each():
        if shut > 1e-4: share, way = p.limp[leg]; p.limp[leg] = (share, tuple(x * (1 - shut) + y * shut for x, y in zip(way, ((18, 6, -8, -14)[i], 48, -62, -46))))
    p.add(Abdomen=(k((0, 0), (a, 0), (a + .10, -13), (a + .26, 12), (a + .44, -6), (a + .62, 3), (T, 0)), 5 * sin(tau * 2.5 * t) * bump(t, 0, a)), Hips=(k((0, 0), (a, 0), (a + .14, 4), (a + .5, -5), (T, 0)), 0)); return p


def striking(s, t, T):
    """The left blade goes down and bears her, the right one alone goes up; she draws it further and further back, and it trembles. It comes down far ahead and is stuck: she tugs twice, tears it out and is thrown back on her heels."""
    p = Pose(); h = s.size; hit = 26 / 30; k = lambda *a: K(t, *a); d = k((0, 0), (.06, -.12), (.23, .92), (.34, .90), (.70, 1.14), (.76, 1.16), (hit, 0), (T, 0)); o = k((0, 0), (.76, 0), (hit, 1), (hit + .07, 1.07), (1.08, .98), (1.15, .72), (1.24, .97), (1.33, .66), (1.40, .80), (1.52, -.26), (1.70, .05), (T, 0))
    p.move += [h * (.12 * d + .02 * o), h * (.12 * d - .07 * o), h * (-.34 * d + .46 * o)]
    p.add(Hips=(-22 * d + 5 * o, -13 * d + 9 * o, -9 * d + 5 * o), Abdomen=(12 * d - 5 * o + 7 * bump(t, hit, 1.2), 9 * d - 7 * o), Head=(9 * d + 3 * o, 9 * d - 6 * o), Palps=(-22 * d - 10 * o, 0), Fang_L=(-34 * d - 14 * o, 0), Fang_R=(-34 * d - 14 * o, 0))
    a = k((0, 0), (.05, 0), (.21, 1), (.76, 1), (hit, 0), (T, 0)); back = bump(t, 1.38, 1.72); f = k((0, 0), (.76, 0), (hit, 1), (1.40, 1), (1.64, 0), (T, 0))
    p.limp['R1'] = (a, (-20, 56 + 2.5 * sin(tau * 11 * t) * bump(t, .26, .74), 72, 74 + 12 * bump(t, .5, .8) + 5 * sin(tau * 11 * t) * bump(t, .26, .74), 1)); p.feet['R1'] = dict(z=h * .56 * f, x=h * .24 * f, y=h * (.34 * back - .045 * f * (1 - back)) + 1e-6 * (0 < t < T))
    poise(p, h, k((0, 1), (.04, 1), (.20, 0), (.74, 0), (hit + .18, 1), (T, 1)), max(1 - smooth(t / .34), 1 - smooth((T - t) / .46)))       # the left one goes to the ground, so that one blade alone stands up; after the blow it is the guard
    for leg, i in (('L2', 0), ('R2', 1)): q = k((0, 0), (.70, 0), (hit, 1), (1.44 + .12 * i, 1), (1.62 + .12 * i, 0), (T, 0)); p.feet[leg] = dict(z=h * .30 * q, y=h * .20 * (bump(t, .70, hit + .001) + bump(t, 1.44 + .12 * i, 1.62 + .12 * i)))
    return p


def spray(s, t, T):
    """She rears with spread blades and the abdomen pumps, then the head comes forward and the open fangs swing over the ground ahead."""
    p = Pose(); h = s.size; a, b = 26 / 30, 68 / 30; k = lambda *q: K(t, *q); d = k((0, 0), (.05, -.10), (.26, 1.04), (.40, 1), (b, 1), (b + .12, 1.06), (T - .16, -.06), (T, 0)); o = k((0, 0), (.30, 0), (.74, -.45), (a, 1), (b, 1), (b + .10, .2), (T, 0)); w = sin(tau * (t - a) / (b - a)) if a < t < b else 0.; q = sin(tau * 12 * (t - a) / (b - a)) if a < t < b else 0.
    p.move += [h * .05 * w, h * (.12 * d + .02 * o), h * (-.32 * d + .14 * o)]
    p.add(Hips=(-34 * d + 5 * o + .5 * q, 11 * w), Abdomen=(26 * d - 7 * o + (5 * sin(tau * 6 * (t - a) / (b - a)) if a < t < b else 0.), -9 * w), Head=(-4 * d + 15 * o, 9 * w), Fang_L=(-52 * d - 14 * o + 2 * q, 0), Fang_R=(-52 * d - 14 * o - 2 * q, 0), Palps=(-40 * d - 8 * o, 0))
    for leg, m, i, g in each():
        if i == 0: p.limp[leg] = (k((0, 0), (.04, 0), (.24, 1), (b, 1), (T - .14, 0), (T, 0)), (-16 + 3 * m * w, 52 + 3 * m * w, 40, -30, 1)); p.feet[leg] = dict(y=h * .20 * bump(t, b, T - .05) + 1e-6 * (0 < t < T))
        else: at = .05 + .09 * g + .04 * i; r = k((0, 0), (at, 0), (at + .16, 1), (b, 1), (b + .14 * g + .14, 1), (b + .14 * g + .32, 0), (T, 0)); p.feet[leg] = dict(x=m * h * (0, .12, .10, .10)[i] * r, z=h * (0, .10, -.02, -.14)[i] * r, y=h * .12 * (bump(t, at, at + .16) + bump(t, b + .14 * g + .14, b + .14 * g + .32)))
    return p


def lay(s, t, T):
    """No blade is in the air: both forelegs stand wide and lift her breast, the rear sinks between spread hind legs, sways as it looks for the place, and presses three times."""
    p = Pose(); h = s.size; k = lambda *q: K(t, *q); d = k((0, 0), (.30, .96), (.72, 1), (LAY[2] + .14, 1), (LAY[2] + .50, .1), (T, 0)); push = sum(bump(t, a - .20, a + .30) for a in LAY); full = sum(bump(t, a - .46, a) for a in LAY); side = k((0, 0), (.24, 1.1), (.54, -1.2), (LAY[0], -1), (LAY[0] + .25, -1), (LAY[1], 1), (LAY[1] + .25, 1), (LAY[2], 0), (T, 0))
    p.move += [h * .15 * side, h * (.22 * d - .07 * push + .05 * full), h * (.06 * d - .09 * push)]
    p.add(Hips=(-8 * d - 3 * push + 3 * full, 10 * side, 5 * side), Abdomen=(-17 * d - 9 * push + 12 * full, 20 * side), Head=(9 * d + 5 * push, -12 * side, -4 * side), Palps=(-8 * d + 5 * push, 0), Fang_L=(-6 * d, 0), Fang_R=(-6 * d, 0))
    down = k((0, 1), (.05, 1), (.24, 0), (LAY[2] + .24, 0), (LAY[2] + .56, 1), (T, 1)); poise(p, h, down, down)
    for leg, m, i, g in each():
        if i == 0: q = p.feet.setdefault(leg, {}); q['x'] = q.get('x', 0) + m * h * .30 * (1 - down)
    for leg, m, i, g in each():
        if i < 2: continue
        at = .06 + .16 * g + .06 * (3 - i); end = LAY[2] + .22 + .16 * g; r = k((0, 0), (at, 0), (at + .36, 1), (end, 1), (end + .36, 0), (T, 0)); p.feet[leg] = dict(x=m * h * (0, 0, .10, .22)[i] * r, z=h * (0, 0, .08, .10)[i] * r, y=h * .16 * (bump(t, at, at + .36) + bump(t, end, end + .36)))
    return p


def call(s, t, T):
    """She drums. Her breast goes down to the ground, both forelegs lie long ahead, and they beat it in turn, never as high as she holds them at rest: three quick ones to try it, then the five that count, right, left, right, left, right. The abdomen trembles over her all the while."""
    p = Pose(); h = s.size; k = lambda *q: K(t, *q); hits = [b / 30 for b in BEAT]; end = hits[-1]; d = k((0, 0), (.04, 0), (.20, 1.05), (.30, 1), (end + .10, 1), (end + .50, 0), (T, 0)); hum = bump(t, .16, end + .30) ** .3 if .16 < t < end + .30 else 0.
    beats = {'L1': (.34, .60, hits[1], hits[3]), 'R1': (.47, hits[0], hits[2], hits[4])}; rise = lambda row: max(K(t, (0, 0), (b - w, 0), (b - w * .50, 1), (b - .05, .92), (b, 0), (T, 0)) for b in row for w in (.20 if b < .7 else .19 if b == end else .26,)); up = {leg: rise(row) for leg, row in beats.items()}
    knock = sum((.5 if b < .7 else 1) * bump(t, b - .04, b + .13) for row in beats.values() for b in row); way = up['L1'] - up['R1']
    p.move += [-h * .09 * way, h * (-.20 * d + .03 * max(up.values()) - .03 * knock), h * (.05 * d + .03 * knock)]
    p.add(Hips=(3 * d - 3 * knock, 7 * way, -9 * way), Abdomen=(8 * d - 5 * knock + 3.5 * hum * sin(tau * 13 * t), 4 * hum * sin(tau * 9 * t), 0), Head=(-8 * d + 3 * knock, -4 * way, 3 * way), Palps=(-24 * d + 5 * hum * sin(tau * 11 * t), 0), Fang_L=(-40 * d, 0), Fang_R=(-40 * d, 0))
    for leg, m, i, g in each():
        f = p.feet.setdefault(leg, {}); r = k((0, 0), (.04, 0), (.24, 1), (end + .14, 1), (end + .46, 0), (T, 0)) if i == 0 else k((0, 0), (.05 + .05 * g, 0), (.20 + .05 * g, 1), (end + .14 + .1 * g, 1), (end + .40 + .1 * g, 0), (T, 0))
        if i == 0: u = up[leg]; f['z'] = f.get('z', 0) + h * .139 * r; f['y'] = f.get('y', 0) + h * .84 * u + 1e-6 * (0 < t < T); f['fold'] = f.get('fold', 0) - 8 * u
        else: f['x'] = m * h * (0, .14, .16, .12)[i] * r; f['y'] = h * .12 * (bump(t, .05 + .05 * g, .20 + .05 * g) + bump(t, end + .14 + .1 * g, end + .40 + .1 * g)) + 1e-6 * (0 < r < 1)
    return p


# --- for the fight: how she waits, goes about her foe, slips away, lies to him, and the second stab
READY = dict(at=(0, -.10, .05), hips=(4, 0, 0), abd=(2, 0, 0), head=(-3, 0, 0), palps=(-12, 0, 0), fangs=(-12, -12), up=(.66, .66), tip=(0, 0, 0), crown=(10, 0, 0))


def ready():
    """Low on six legs, the blades held out to feel. At once she leans to one side, is still, and leans to the other: she looks for the weak side."""
    T = 2.; left = dict(at=(.15, -.13, .09), hips=(5, 7, 4), abd=(3, -9, -3), head=(-3, 6, 3), up=(.34, .86), palps=(-20, 0, 5)); right = dict(at=(-.15, -.13, .09), hips=(5, -7, -4), abd=(3, 9, 3), head=(-3, -6, -3), up=(.86, .34), palps=(-20, 0, -5))
    return play([(0, READY), (.10, READY), (.24, left), (.50, left | dict(up=(.22, .90))), (.58, left | dict(up=(.50, .86))), (.66, left | dict(up=(.28, .86))), (.88, left), (1.04, right), (1.34, right | dict(up=(.90, .22))), (1.42, right | dict(up=(.86, .50))), (1.50, right | dict(up=(.86, .28))), (1.72, right), (1.88, READY), (T, READY)], T,
                [('R3', .11, .23, .02, .05, .11), ('L4', .17, .29, .03, .04, .11), ('L3', .90, 1.02, .02, .05, .11), ('R4', .96, 1.08, .03, .04, .11), ('R3', 1.74, 1.86, 0, 0, .10), ('L4', 1.78, 1.90, 0, 0, .10), ('L3', 1.82, 1.94, 0, 0, .10), ('R4', 1.86, 1.98, 0, 0, .10)], [('abd', (1.4, 0, 0), 1., 0, T)], loop=True)


def pace(S, frames, way, when, duty, lift, rows):
    """A round of S heights to where way (to the left, ahead) points. when: {leg: it lands}; a leg without one is held up."""
    def fn(s, t, T):
        u = round(t / T, 9) % 1; h = s.size; r = dict(READY) | {c: np.array(motion.ring_of(u, *row)) for c, row in rows.items()}; feet = {}
        for leg, m, i, g in each():
            if leg not in when: continue
            v, y, w, _ = motion.tread(u - when[leg], S, [(0., duty, S * duty / 2)], lift); q = 0. if w is None else sin(pi * w)
            feet[leg] = dict(x=h * v * way[0], z=h * v * way[1], y=h * y if w is None else max(h * y, 1e-5), fold=-14 * q)
        return shape(s, r, {}, feet)
    return stand(fn)


def beside():
    """Like a crab: three legs push while three reach, the body stays level, the blade on the side she goes to feels the way, the abdomen trails."""
    return pace(.86, 21, (1, 0), dict(L2=0., R3=.05, L4=.10, R2=.50, L3=.55, R4=.60), .56, .20, dict(
        at=[(.05, (.03, -.12, .05)), (.30, (-.02, -.09, .05)), (.55, (.03, -.12, .05)), (.80, (-.02, -.09, .05))], hips=[(.05, (4, 5, 3)), (.55, (4, 5, -1))], abd=[(.12, (3, 9, -3)), (.62, (5, 13, 3))], head=[(.05, (-3, -5, -2)), (.55, (-3, -5, 2))],
        up=[(.0, (.50, .86)), (.25, (.80, .80)), (.50, (.50, .86)), (.75, (.80, .80))], palps=[(0, (-14, 0, 6)), (.25, (-20, 0, -4)), (.5, (-14, 0, 6)), (.75, (-20, 0, -4))]))


def backward():
    """Back on six legs, but both blades stay up before her like a fence, and the fangs stay open."""
    return pace(.86, 21, (0, -1), dict(L4=0., R3=.05, L2=.10, R4=.50, L3=.55, R2=.60), .56, .20, dict(
        at=[(.05, (.02, -.11, .0)), (.30, (0, -.07, -.03)), (.55, (-.02, -.11, .0)), (.80, (0, -.07, -.03))], hips=[(.05, (-5, 2, 2)), (.55, (-5, -2, -2))], abd=[(.15, (10, -4, -2)), (.40, (5, 0, 0)), (.65, (10, 4, 2)), (.90, (5, 0, 0))], head=[(.05, (2, -2, 0)), (.55, (2, 2, 0))],
        up=[(.0, (1.14, 1.02)), (.5, (1.02, 1.14))], fangs=[(0, (-34, -26)), (.5, (-26, -34))], crown=[(0, (18, 0, 0)), (.5, (22, 0, 0))]))


def dodging():
    """One jerk to her left with all legs at once; she lands flat on the ground."""
    T = .4; return play([(0, READY), (.07, READY | dict(at=(-.10, -.20, .03), hips=(3, -3, -7))), (.16, READY | dict(at=(.14, .05, .0), hips=(0, 5, 12), abd=(10, 14, -6), head=(0, -6, -5), up=(1.1, 1.0), crown=UP)), (.29, READY | dict(at=(.10, -.20, .03), hips=(1, 4, 3), abd=(-2, 6, 0), up=(.5, .6), fangs=(0, 0))), (T, READY)], T,
                        [(leg, .08 + .008 * n, .27 + .008 * n, 0, 0, .24) for n, leg in enumerate(ORDER[2:])])


def feinting():
    """Both blades twitch up to half their height and jab, but the body stays back on its heels: no stab."""
    T = .5; return play([(0, READY), (.10, READY | dict(at=(0, .05, -.26), hips=(-15, 0, 0), abd=(14, 0, 0), head=(9, 0, 0), up=(1.75, 1.65), fangs=(-44, -44), crown=UP)), (.18, READY | dict(at=(0, -.04, -.20), hips=(-6, 0, 0), up=(.50, 1.50), fangs=(-50, -50), crown=UP)), (.27, READY | dict(at=(0, .0, -.24), hips=(-11, 0, 0), abd=(4, 0, 0), up=(1.50, .50), fangs=(-34, -34))), (T, READY)], T)


def stab_left(s, t, T):
    """The right blade is still in the ground when the left one goes up; she hangs her weight on the first and brings the second down beside it. Then she is stuck again, and tears herself loose."""
    p = Pose(); h = s.size; hit = .6; k = lambda *a: K(t, *a); old = k((0, .98), (.16, .80), (.34, 0), (T, 0)); d = k((0, .10), (.20, .88), (.34, .92), (.50, 1.10), (hit, 0), (T, 0)); o = k((0, 0), (.50, 0), (hit, 1), (hit + .07, 1.07), (.80, .98), (.87, .72), (.96, .97), (1.04, .66), (1.10, .80), (1.21, -.24), (1.38, .05), (T, 0))
    p.move += [h * (-.12 * d - .02 * o + .02 * old), h * (.12 * d - .07 * (o + old)), h * (-.26 * d + .46 * (o + old))]
    p.add(Hips=(-20 * d + 5 * (o + old), 13 * d - 9 * o + 9 * old, 9 * d - 5 * o + 5 * old), Abdomen=(12 * d - 5 * (o + old) + 7 * bump(t, hit, .94), -9 * d + 7 * o - 7 * old), Head=(9 * d + 3 * (o + old), -9 * d + 6 * o - 6 * old), Palps=(-22 * d - 10 * (o + old), 0), Fang_L=(-34 * d - 14 * (o + old), 0), Fang_R=(-34 * d - 14 * (o + old), 0))
    a = k((0, .45), (.15, 1), (.50, 1), (hit, 0), (T, 0)); back = bump(t, 1.08, 1.40); f = k((0, 0), (.50, 0), (hit, 1), (1.10, 1), (1.33, 0), (T, 0))
    p.limp['L1'] = (a, (-20, 56 + 2.5 * sin(tau * 11 * t) * bump(t, .14, .48), 72, 74 + 12 * bump(t, .30, .54), 1)); (lx, lz), (rx_, rz_) = s.stance[:2]; p.feet['L1'] = dict(z=h * (.56 + rz_ - lz) * f, x=h * (-.24 + rx_ - lx) * f, y=h * (.34 * back - .045 * f * (1 - back)) + 1e-6)   # the mark of the right one, mirrored
    q = k((0, 1), (.18, 1), (.42, 0), (T, 0)); p.feet['R1'] = dict(z=h * .56 * q, x=h * .24 * q, y=h * (.30 * bump(t, .18, .42) - .045 * q))
    poise(p, h, 1 - smooth((T - t) / .40), smooth((t - .20) / .24))       # the first blade becomes the guard
    for leg, i in (('R2', 0), ('L2', 1)): r = k((0, 1), (1.10 + .10 * i, 1), (1.27 + .10 * i, 0), (T, 0)); p.feet[leg] = dict(z=h * .30 * r, y=h * .20 * bump(t, 1.10 + .10 * i, 1.27 + .10 * i))
    return p


def clips(s):
    """The table, with the rear of the abdomen and the crown after everything else; clips held at an anchor have them inside."""
    return {k: q if k in ('Bite', 'Web', 'Spray', 'Lay') else (after(q[0], k, q[2]), *q[1:]) for k, q in raw(s).items()}


def raw(s):
    go = lambda q: dict(stride=round(q[0] * s.size, 4), speed=round(q[0] * s.size * 30 / q[1], 3)); at = lambda f: round(f / 30, 3); f = stand
    return {'Standing': (brooding(), 181, True, {}), 'Eating': (feeding(), 166, True, {}), 'Walking': (walking(s), s.walk[1] + 1, True, go(s.walk)), 'Running': (charging(s), s.run[1] + 1, True, go(s.run)), 'Leaping': (lagging(springing()), 46, False, dict(air=[at(13), at(27)])),
            'Striking': (lagging(f(striking)), 64, False, dict(hits=[at(26)], by='Blade.R')), 'Casting': (threatening(), 81, True, {}), 'Hurt': (flinching(), 25, False, {}), 'Falling': (f(dying), 64, False, {}), 'Rising': (poised(f(righting), 0), 76, False, {}),
            'Bite': (anchored(after(poised(f(heavy(warp(many.striking, (0, 0), (.24, .30), (.66, .33), (.77, .36), (26 / 30, .45), (1.05, .50), (59 / 30, 1))))), 'Bite'), 'Mouth', [(26 / 30, (0, .0885, 1.8548))]), 60, False, dict(hits=[at(26)], by='Mouth')), 'Web': (spinning(), 53, False, dict(hits=[at(24)], by='Spinner')), 'Climb': (climbing, s.climb[1] + 1, True, go(s.climb) | dict(wall=round(s.wall * s.size, 4))),
            'Drop': (poised(f(heavy(dropping)), 0), 58, False, dict(hits=[round(s.fall, 3)], by='Belly', rise=s.rise, air=[0, round(s.fall, 3)])), 'Spray': (anchored(after(poised(f(spray)), 'Spray'), 'Mouth', [(26 / 30, (0, 1.0049, 1.1559)), (36.5 / 30, (.3584, 1.0017, 1.1138)), (47 / 30, (0, 1.0049, 1.1559)), (57.5 / 30, (-.3584, 1.0017, 1.1138)), (68 / 30, (0, 1.0049, 1.1559))]), 91, False, dict(hits=[at(26)], by='Mouth', hold=[at(26), at(68)])), 'Lay': (anchored(after(f(lay), 'Lay'), 'Spinner', [(LAY[0], (.3749, .1562, -1.2637)), (LAY[1], (-.3749, .1562, -1.2637)), (LAY[2], (0, .1499, -1.3172))]), 92, False, dict(hits=[round(a, 3) for a in LAY], by='Spinner')), 'Call': (lagging(poised(f(call))), 82, False, dict(hits=[at(b) for b in BEAT], by='Blade.R')),
            'StabLeft': (lagging(f(stab_left)), 49, False, dict(hits=[.6], by='Blade.L')), 'Ready': (ready(), 61, True, {}), 'SideStep': (beside(), 22, True, go((.86, 21))), 'BackStep': (backward(), 22, True, go((.86, 21))), 'Dodge': (dodging(), 13, False, {}), 'Feint': (feinting(), 16, False, {})}
