"""Goblin: a wiry thief with a sack and a rough knife. blender -b -t 1 --factory-startup --python-exit-code 1 -P build.py"""
import math
import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent
sys.dont_write_bytecode = True; sys.path.insert(0, str(HERE.parent / '_kit'))
import numpy as np

import two
import upright
from shape import Model, color, mix, ring
from two import AXIS, Gait, Hang, Rig, Style, act
from upright import rod, sheet

SKIN, PALE, DEEP, INNER = color(112, 109, 84), color(128, 123, 97), color(83, 80, 63), color(96, 78, 64)
HIDE, WORN, DARK = color(72, 52, 37), color(97, 72, 50), color(50, 37, 28)
CLOTH, FADED, RAG = color(88, 78, 62), color(108, 95, 73), color(104, 69, 48)
SACK, SEAM, ROPE = color(136, 116, 82), color(104, 85, 58), color(122, 100, 66)
IRON, EDGE, NAIL, EYE, PIT = color(92, 92, 90), color(136, 135, 128), color(64, 54, 42), color(150, 118, 46), color(26, 22, 18)

J = two.fingers(two.toes(upright.joints(tall=1.26, legs=.84, arms=1.16, wide=1.12, head=1.32), .088, .018), (.022, -.046))
for s, k in (('.L', 1), ('.R', -1)): J['Ear' + s] = 'Head', np.array([k * .060, 1.176, -.004])
J['Sack'] = 'Chest', np.array([.018, .930, -.098])
at = {k: np.array(x, float) for k, (_, x) in J.items()}
R = Rig(J, tip=.150, heel=.045)
m = Model(23); r = m.rng


def skin(dark=(), pale=()):
    """Grey-olive, paler where the light falls, dark below; dark, pale: rings."""
    def paint(c, n, i):
        t = math.sin(c[0] * 31 + c[1] * 23 + 1.1) + math.sin(c[1] * 37 - c[2] * 29); rgb = DEEP if i in dark or n[1] < -.55 else PALE if i in pale or n[1] > .45 or t > 1.3 else SKIN
        return rgb, 1
    return paint


def cloth(a, b, rim=(), edge=None):
    return lambda c, n, i: ((b if edge is None else edge) if i in rim else b if math.sin(c[0] * 47 + c[1] * 31 + c[2] * 17) > .55 else a, 0)


# --- trunk in a jerkin of hides
TRUNK = [((-.052, .520), (.046, .512), .078), ((-.074, .600), (.066, .584), .098), ((-.070, .728), (.080, .710), .098), ((-.088, .808), (.092, .786), .118), ((-.098, .885), (.084, .862), .130), ((-.086, .952), (.058, .930), .122), ((-.058, 1.000), (.030, .972), .070)]
W = [{'Hips': 1}, {'Hips': .8, 'Spine': .2}, {'Spine': .75, 'Chest': .25}, {'Spine': .2, 'Chest': .8}, {'Chest': 1}, {'Chest': 1}, {'Chest': .9, 'Neck': .1}]


def hide(c, n, i):
    if i >= 4 and c[2] > .02 and abs(c[0]) < .040: return SKIN, 1
    if i == 0: return CLOTH, 0
    if abs(c[0]) < .035 and c[2] > .02 and i == 3: return DARK, 0
    return (WORN if math.sin(c[0] * 33 + 2) + math.sin(c[1] * 27 + c[2] * 21) > .85 else DARK if n[1] < -.35 else HIDE), 0


m.shell('Jerkin', [ring(*q) for q in TRUNK], W, hide, rough=.004, caps=(.004, 0))
for pts, w, c, seed in (([(.040, .800, .094), (.096, .806, .062), (.090, .738, .066), (.036, .726, .086)], {'Spine': .4, 'Chest': .6}, WORN, 0), ([(-.114, .872, -.040), (-.070, .890, -.092), (-.064, .816, -.094), (-.112, .800, -.034)], {'Chest': 1}, FADED * .8, 1), ([(-.040, .706, .083), (-.086, .716, .056), (-.080, .650, .056), (-.044, .646, .074)], {'Spine': 1}, FADED * .85, 2)):
    p = np.array(pts); n = np.cross(p[1] - p[0], p[2] - p[0]); n /= np.linalg.norm(n); n *= np.sign(n @ (p.mean(0) - [0, p.mean(0)[1], 0])) * .008
    m.shell('Patches', [p - n * 1.4, p + n * .55], w, lambda c0, n0, i, c=c: (c, 0), rough=.002)

# ragged tail of the jerkin, over the thighs
n = 12; a = np.arange(n) / n * 2 * math.pi; low = np.array([.455, .415, .47, .425, .48, .42, .455, .405, .46, .425, .475, .42])
rows = [[(x * math.sin(t), y + dy * math.cos(t), z * math.cos(t) - .004) for t in a] for x, y, z, dy in ((.103, .618, .074, -.012), (.122, .545, .094, -.01))]
rows.append([(.136 * math.sin(t), y, .108 * math.cos(t) * (1 if math.cos(t) > 0 else .78) - .006) for t, y in zip(a, low)])
part = lambda t, q: {'Hips': 1 - q * abs(math.sin(t)) ** .5, 'Thigh.' + 'RL'[math.sin(t) > 0]: q * abs(math.sin(t)) ** .5} if abs(math.sin(t)) > .01 else {'Hips': 1.}
sheet(m, 'Tail of the jerkin', rows, [[{'Hips': 1.}] * n, [part(t, .35) for t in a], [part(t, .72) for t in a]], lambda c, n, i: (DARK if n[1] < -.6 else WORN if math.sin(c[0] * 51 + c[2] * 40) > .5 else HIDE, 0), (.005, .004, .0025), loop=True, rough=.003)
belt = [[(x * math.sin(t), y - .010 * math.cos(t), z * math.cos(t) - .002) for t in np.arange(8) / 8 * 2 * math.pi] for x, y, z in ((.107, .632, .079), (.110, .608, .083))]
sheet(m, 'Belt', belt, {'Hips': 1}, lambda c, n, i: (ROPE if c[2] < .05 else ROPE * .8, 0), .006, loop=True)
m.shell('Pouch', [np.array([(x, y, z), (x + w, y + .004, z - .020), (x + w * .8, y, z - .042), (x - .008, y, z - .030)]) for x, y, z, w in ((.078, .612, .088, .034), (.076, .580, .104, .044), (.080, .545, .098, .036))], {'Hips': .8, 'Thigh.L': .2}, lambda c, n, i: (DARK if i == 0 else WORN, 0), rough=.002, caps=(0, .004))

# cowl of rag
n = 10; a = np.arange(n) / n * 2 * math.pi; low = np.array([.862, .905, .915, .885, .880, .848, .878, .905, .888, .908])
rows = [[(.056 * math.sin(t), 1.020 - .022 * math.cos(t), .056 * math.cos(t) + .008) for t in a], [(.092 * math.sin(t), 1.006 - .020 * math.cos(t), .088 * math.cos(t) - .002) for t in a], [((.160 + .010 * math.sin(3 * t)) * math.sin(t), y + .030 * abs(math.sin(t)), (.098 if math.cos(t) > 0 else .116) * math.cos(t) - .008) for t, y in zip(a, low)]]
sheet(m, 'Cowl', rows, [[{'Neck': .7, 'Chest': .3}] * n, [{'Neck': .3, 'Chest': .7}] * n, [{'Chest': 1.} if abs(math.sin(t)) < .8 else {'Chest': .7, 'UpperArm.' + 'RL'[math.sin(t) > 0]: .3} for t in a]], lambda c, n, i: (RAG * (.62 if n[1] < -.4 else 1.12 if math.sin(c[0] * 60 + c[2] * 50) > .4 else .92), 0), (.007, .006, .003), loop=True, rough=.004)
m.shell('Neck', rod([(0, .965, -.010), (0, 1.030, .004), (0, 1.085, .010), (0, 1.130, .012)], [(.046, .046), (.039, .038), (.045, .040), (.048, .042)], 6), [{'Chest': .6, 'Neck': .4}, {'Neck': 1}, {'Head': 1}, {'Head': 1}], skin(), rough=.002)

# --- head: half rings from the face to the back of it, from the mouth to the crown
HEAD = [[(0, 1.114, .122), (.017, 1.113, .119), (.034, 1.108, .104), (.046, 1.101, .078), (.053, 1.098, .046), (.054, 1.098, .006), (.040, 1.100, -.045), (0, 1.100, -.060)],
        [(0, 1.130, .126), (.016, 1.129, .122), (.036, 1.132, .106), (.055, 1.135, .080), (.065, 1.136, .046), (.066, 1.136, .004), (.054, 1.132, -.056), (0, 1.130, -.078)],
        [(0, 1.152, .121), (.014, 1.150, .119), (.036, 1.151, .107), (.062, 1.156, .080), (.071, 1.158, .046), (.069, 1.160, .002), (.059, 1.158, -.062), (0, 1.158, -.086)],
        [(0, 1.172, .117), (.012, 1.170, .108), (.029, 1.167, .092), (.055, 1.172, .078), (.068, 1.176, .046), (.068, 1.180, .000), (.059, 1.182, -.064), (0, 1.184, -.088)],
        [(0, 1.186, .117), (.012, 1.185, .106), (.029, 1.184, .090), (.056, 1.191, .078), (.066, 1.196, .046), (.066, 1.200, -.002), (.057, 1.204, -.062), (0, 1.206, -.086)],
        [(0, 1.194, .123), (.013, 1.193, .125), (.034, 1.198, .121), (.060, 1.209, .096), (.066, 1.214, .050), (.063, 1.220, -.004), (.054, 1.224, -.058), (0, 1.226, -.080)],
        [(0, 1.226, .101), (.013, 1.226, .100), (.030, 1.229, .094), (.046, 1.234, .074), (.053, 1.238, .040), (.052, 1.242, -.006), (.042, 1.244, -.048), (0, 1.246, -.064)],
        [(0, 1.256, .058), (.009, 1.257, .056), (.019, 1.259, .050), (.027, 1.262, .036), (.031, 1.264, .016), (.030, 1.266, -.006), (.022, 1.266, -.028), (0, 1.266, -.036)]]


def face(c, n, i):
    x, y, z = abs(c[0]), c[1], c[2]
    if z > .07 and i == 3 and .012 < x < .058: return DEEP * .45, 0
    if z > .07 and (i == 2 and .012 < x < .050 or i == 4 and x < .060): return DEEP * .85, 1
    return (SKIN * .92 if y > 1.225 else PALE if n[1] > .5 or i == 1 and z > .05 and x > .03 else DEEP if z < -.03 and y < 1.17 else SKIN), 1


m.shell('Face', [np.array(q + [(-x, y, z) for x, y, z in q[-2:0:-1]]) for q in HEAD], {'Head': 1}, face, rough=.0016, hold=(0, 3, 4), caps=(-.004, .004))
m.shell('Nose', [np.array([(0, y1, z1), (w, y0, z0), (w * .8, y2, z2), (-w * .8, y2, z2), (-w, y0, z0)]) for y1, z1, w, y0, z0, y2, z2 in ((1.196, .121, .009, 1.190, .108, 1.186, .100), (1.176, .141, .011, 1.170, .118, 1.164, .100), (1.158, .162, .018, 1.150, .128, 1.142, .106), (1.140, .168, .012, 1.136, .142, 1.134, .116))], {'Head': 1},
        lambda c, n, i: (DEEP * .7 if n[1] < -.4 else PALE if n[1] > .5 else SKIN * [1.08, .96, .92], 1), rough=.001, caps=(0, .003))
for k in (1, -1):
    e = lambda x, y, z: np.array([k * x, y, z]); mid = e(.041, 1.179, .0885); u = np.array([k * .8, .08, -.52]); u /= np.linalg.norm(u); v = np.array([0, 1, 0.]); w = np.cross(u, v) * k
    m.shell('Eyes', [np.array([mid + u * a * q + v * b * q + w * d for a, b in ((-.013, -.001), (-.004, .0062), (.008, .0066), (.014, .002), (.006, -.0060), (-.006, -.0058))]) for q, d in ((1, -.004), (.92, .0035), (.46, .0062))], {'Head': 1}, lambda c, n, i: (EYE if i == 0 else PIT if i > 1 or n[2] > .7 else EYE, 0), caps=(0, .0004))
JAW = [[(0, 1.056, .108), (.013, 1.058, .104), (.022, 1.064, .084), (.026, 1.068, .058), (.028, 1.072, .030), (0, 1.070, .016)], [(0, 1.078, .124), (.020, 1.079, .115), (.034, 1.081, .092), (.041, 1.081, .062), (.045, 1.082, .028), (0, 1.082, .008)], [(0, 1.116, .118), (.018, 1.116, .113), (.034, 1.112, .096), (.043, 1.107, .066), (.048, 1.105, .030), (0, 1.106, .000)]]
m.shell('Jaw', [np.array(q + [(-x, y, z) for x, y, z in q[-2:0:-1]]) for q in JAW], {'Jaw': 1}, lambda c, n, i: (PIT * 1.5 if n[1] > .8 else DEEP if n[1] < -.4 or c[2] < .05 else SKIN, 1), rough=.001)
m.shell('Teeth', [np.array([(.021, 1.100, .108), (.028, 1.100, .103), (.022, 1.100, .101)]), np.array([(.0235, 1.120, .1125)])], {'Jaw': 1}, lambda c, n, i: (color(150, 134, 96), 0))
m.shell('Teeth', [np.array([(-.013, 1.100, .112), (-.021, 1.100, .109), (-.016, 1.100, .104)]), np.array([(-.0175, 1.117, .1155)])], {'Jaw': 1}, lambda c, n, i: (color(150, 134, 96), 0))
for s, k in (('.L', 1), ('.R', -1)):
    e = at['Ear' + s]; rows = []
    #   out, up, back, half height, cup
    for o, y, z, h, cup in ((-.006, -.012, .010, .016, .006), (.030, .002, -.014, .036, .013), (.068, .020, -.040, .036 if k > 0 else .029, .011), (.104, .042, -.070, .021, .007), (.138 if k > 0 else .118, .058, -.104 if k > 0 else -.088, .003, .002)):
        c = e + [k * o, y, z]; q = min(.004, h * .3); rows.append([c + [0, h, -q], c + [k * .003, -h * .1, -cup * .2 - q * .8], c + [0, -h, q], c + [k * -.004, -h * .1, -cup - min(.010, h * .7)]])
    m.shell('Ears', rows, [{'Head': 1}, {'Ear' + s: 1}, {'Ear' + s: 1}, {'Ear' + s: 1}, {'Ear' + s: 1}], lambda c, n, i: ((INNER if n[2] > .1 and i < 3 else DEEP if n[1] < -.4 else SKIN), 1), rough=.0014)

# thin hair from the crown to the nape
for x0, z0, x1, y1, z1, w in ((.000, -.022, .004, 1.120, -.112, .0135), (-.027, -.030, -.040, 1.130, -.098, .0115), (.027, -.034, .044, 1.105, -.094, .0115), (-.046, -.040, -.066, 1.150, -.070, .009), (.046, -.036, .062, 1.135, -.074, .009)):
    y0 = 1.268 - abs(x0) * .5; path = np.array([(x0, y0 - .001, z0), (x0 * 1.2, y0 - .017, -.062), (x0 * 1.3, 1.195, -.090), (x1, y1, z1)]); q = np.array([1, .1 * x0, .9 * np.sign(x0) * (abs(x0) > .03)]); q /= np.linalg.norm(q)
    m.shell('Hair', [np.array([c + q * w * k, c + [0, .4 * d, -d], c - q * w * k]) for c, k, d in zip(path, (.6, 1, 1.05, .25), (.006, .008, .009, .003))], [{'Head': 1}] * 3 + [{'Head': .8, 'Neck': .2}], lambda c, n, i: (color(46, 40, 34) * (1.25 if n[1] > .5 else 1), 0), rough=.0015)

# --- limbs
for s, k in (('.L', 1), ('.R', -1)):
    a, b, c = (at[q + s] for q in ('UpperArm', 'Forearm', 'Hand')); e = lambda p, x, y, z: p + np.array([k * x, y, z]); t = lambda p, q, f, x=0, z=0: p + (q - p) * f + np.array([k * x, 0, z])
    U, F, H = 'UpperArm' + s, 'Forearm' + s, 'Hand' + s
    m.shell('Arms', rod([e(a, -.052, .004, 0), e(a, -.004, .010, 0), t(a, b, .20, .004), t(a, b, .52, .002, .003), t(a, b, .86), t(a, b, 1.0, 0, -.004), t(b, c, .20, .003, 0), t(b, c, .55, .001), t(b, c, .60, .001), t(b, c, .94), e(c, 0, -.012, 0)],
        [(.040, .036), (.043, .038), (.036, .031), (.031, .025), (.023, .021), (.026, .023), (.031, .026), (.024, .021), (.029, .026), (.021, .020), (.016, .021)], 6),
        [{'Chest': 1}, {'Chest': .35, U: .65}, {U: 1}, {U: 1}, mix(U, F, .2), mix(U, F, .5), {F: 1}, {F: 1}, {F: 1}, mix(F, H, .3), {H: 1}], lambda c, n, i: ((CLOTH if i == 8 else FADED * .8 if i == 7 else HIDE if i == 0 else PALE if i == 2 and c[2] > 0 else DEEP if i == 4 else SKIN), 0 if i in (0, 7, 8) else 1), rough=.0018, caps=(0, 0))
    p = c + R.palm['LR'[k < 0]]; o = lambda out, up, z: p + np.array([k * out, up, z]); inn = -abs(R.palm['LR'[k < 0]][0]); slope = AXIS[1] / AXIS[2]
    m.shell('Hands', rod([o(inn, .062, 0), o(inn + .006, .040, .001), o(.017, .012, .001), o(.019, .002, .001)], [(.019, .013), (.028, .014), (.031, .011), (.028, .008)], 6), {H: 1}, skin(), rough=.0012)
    for z, links in ((.021, (.034, .025, .020)), (-.002, (.036, .027, .021)), (-.024, (.031, .023, .018))):
        q = np.array([.020, .012 + .3 * abs(z)]); mid = np.array([0, slope * z * .55]); rad = np.array([.0235, .0185]); path = [o(*q, z)]
        for l in links:
            u = (q - mid) / rad; d = np.linalg.norm(u); f = math.asin(min(1, 1 / d)); v = -u / d; v = np.array([v[0] * math.cos(f) - v[1] * math.sin(f), v[0] * math.sin(f) + v[1] * math.cos(f)]) * rad; q = q + v / np.linalg.norm(v) * l; path.append(o(*q, z * (1 - .05 * len(path))))
        m.shell('Fingers', rod(path, [(.0095, .0095), .0092, .0080, .0045], 4), {'Fingers' + s: 1}, lambda c, n, i: (NAIL if i == 2 else SKIN if i else PALE, i != 2), rough=.0006, caps=(0, .002))
    m.shell('Thumbs', rod([o(inn - .003, .044, .014), o(-.024, .022, .032), o(-.023, -.004, .040), o(-.016, -.018, .042)], [.0100, .0100, .0080, .0042], 4), {H: 1}, lambda c, n, i: (NAIL if i == 2 else SKIN, i != 2), rough=.0006, caps=(0, .001))

    a, b, c = (at[q + s] for q in ('Thigh', 'Shin', 'Foot')); T, S, Fo = 'Thigh' + s, 'Shin' + s, 'Foot' + s
    m.shell('Legs', rod([e(a, -.016, .020, -.004), e(a, -.006, -.040, 0), t(a, b, .50, .004, .004), t(a, b, .88, 0, .002), t(a, b, 1.04, 0, .004), t(b, c, .30, .002, -.006), t(b, c, .36, .002, -.006), t(b, c, .60, 0, -.004), t(b, c, .92), e(c, 0, -.022, .004)],
        [(.056, .050), (.060, .053), (.048, .043), (.040, .036), (.041, .037), (.044, .038), (.030, .025), (.025, .020), (.019, .018), (.026, .020)], 6),
        [{'Hips': 1}, {'Hips': .4, T: .6}, {T: 1}, mix(T, S, .25), mix(T, S, .6), {S: 1}, {S: 1}, {S: 1}, mix(S, Fo, .3), {Fo: 1}], lambda c, n, i: ((DARK if i == 5 else WORN if i == 3 and n[2] > .3 else FADED if i < 5 and math.sin(c[1] * 60 + c[0] * 50) > .5 else CLOTH if i < 5 else DEEP if i == 8 else SKIN), i > 5), rough=.0024)
    turn = math.radians(21) * k; ahead, out = np.array([math.sin(turn), 0, math.cos(turn)]), np.array([math.cos(turn), 0, -math.sin(turn)]) * k; g = lambda x, y, z: c * [1, 0, 1] + out * x + ahead * z + [0, y, 0]; To = 'Toes' + s
    sect = lambda z, w, h, x=0.: np.array([g(x - w, 0, z), g(x - w * 1.05, h * .45, z), g(x - w * .5, h, z), g(x + w * .45, h * .92, z), g(x + w * 1.05, h * .38, z), g(x + w, 0, z)])
    m.shell('Feet', [sect(-.045, .016, .036), sect(-.028, .023, .062), sect(.014, .027, .071), sect(.086, .041, .031), sect(.100, .040, .026)], [{Fo: 1}, {Fo: 1}, {Fo: 1}, mix(Fo, To, .5), {To: 1}], skin(), rough=.0008, caps=(.005, 0))
    for x, z0, z1, w in ((-.027, .096, .150, .0135), (.002, .098, .146, .0115), (.028, .092, .130, .0105)):
        m.shell('Toes', [np.array([g(x + (x1 - w) * q, y0, z), g(x + (x1 - w * .8) * q, h, z), g(x + (x1 + w * .8) * q, h, z), g(x + (x1 + w) * q, y0, z)]) for z, h, q, y0, x1 in ((z0 - .012, .020, .9, .002, 0), (z0 + (z1 - z0) * .62, .024, 1, 0, x * .05), (z1 + .008, .005, .35, .001, x * .06))], {To: 1}, lambda c, n, i: (NAIL if i == 1 and n[1] > .2 else SKIN, i != 1), rough=.0005)

# --- sack and its rope
top = at['Sack']; lump = [((0, .022, -.014), .034, .022), ((0, .004, -.012), .016, .013), ((.002, -.036, -.032), .052, .038), ((.008, -.092, -.058), .084, .060), ((.012, -.152, -.066), .098, .068), ((.012, -.208, -.056), .082, .056), ((.008, -.240, -.040), .044, .030)]
r7 = np.arange(8) / 8 * 2 * math.pi; rings = []
for i, ((x, y, z), w, d) in enumerate(lump): rings.append([top + [x + w * math.sin(t) * (1 + .10 * math.sin(3 * t + i)), y + .10 * w * math.cos(2 * t + i), z + d * math.cos(t) * (1 + .08 * math.sin(2 * t + i * 2))] for t in r7])
m.shell('Sack', rings, [{'Sack': 1}] * 7, lambda c, n, i: (ROPE * .6 if i == 1 else FADED * .82 if i == 3 and c[0] > .05 else SEAM if n[1] < -.4 or i == 0 else SACK, 0), rough=.004, caps=(-.006, .004))
strap = np.array([(.030, .935, -.104), (-.040, .985, -.076), (-.082, 1.004, -.020), (-.078, .985, .040), (-.034, .910, .094), (.030, .820, .106), (.078, .748, .071), (.100, .722, .010), (.082, .732, -.054), (.044, .790, -.092)]); rows = [[], []]
for i, p in enumerate(strap):
    d = strap[min(i + 1, 9)] - strap[max(i - 1, 0)]; d /= np.linalg.norm(d); q = p - [0, min(p[1], .93), 0]; q -= d * (q @ d); q /= np.linalg.norm(q); w = np.cross(d, q) * .0125
    for row, x in zip(rows, (1, -1)): row.append(p + w * x + q * .004)
wide = [{'Chest': 1.} if y > .80 else {'Chest': .4, 'Spine': .6} for y in strap[:, 1]]
sheet(m, 'Strap', rows, [wide, wide], lambda c, n, i: (ROPE if abs(n[2]) > .3 or n[1] > .3 else ROPE * .75, 0), .005)

# --- knife: a chipped blade on a bound grip
p = at['Hand.R'] + R.palm['R']; X = np.array([1., 0, 0]); up = np.cross(AXIS, X)
blade = lambda rows: [np.array([p + AXIS * a + up * h + X * w for h, w in q]) for a, q in rows]
grip = lambda h, w: ((h, 0), (0, w), (-h, 0), (0, -w)); iron = lambda top, low, w: ((top, 0), (top * .1, w), (-low, 0), (top * .1, -w))
m.shell('Knife', blade([(-.054, grip(.012, .010)), (-.036, grip(.013, .009)), (.028, grip(.011, .009)), (.038, grip(.015, .011)), (.041, iron(.010, .013, .004)), (.070, iron(.014, .020, .0045)), (.106, iron(.014, .013, .0045)), (.182, iron(.011, .011, .003)), (.224, ((.006, 0),))]), {'Hand.R': 1},
        lambda c, n, i: ((HIDE if i == 1 else DARK) if i < 4 else color(84, 62, 46) if i == 4 else IRON if n @ up > 0 or i == 6 else EDGE, 0), rough=.0006)

# --- how it moves
s = Style(R, low=.13, back=.05, lean=(13, 0, 0), stoop=(33, 0, 0), look=(8, 0, 0), hands=((.26, -.80, .30), (.24, -.78, .34)), elbows=((.75, .05, -1), (.75, .05, -1)), feet=((.05, .12), (.05, -.10)), toe=(4, 10), knees=((.45, 0, 1), (.45, 0, 1)),
          more=dict(aimR=(-.12, -.25, 1, .85), openL=(22,)), wind=.36, blow=.08, alert=1.15, breath=1.1, leap=.36,
          walk=Gait(stride=1.18, frames=20, duty=(.6, .6), lift=(.16, .16), heel=(40, 40), back=(56, 56), low=.045, bob=.022, sway=.045, twist=11, turn=9, tilt=4, lean=4, chest=4, nod=2.5, hands=(.24, -.78, .32), swing=(.24, .16), rise=.10, look=-4),
          run=Gait(stride=2.40, frames=12, duty=(5 / 12, 5 / 12), lift=(.26, .26), land=(-4, -4), drop=.08, heel=(48, 48), back=(70, 70), low=.06, bob=-.035, sway=.02, twist=16, turn=18, tilt=5, lean=14, chest=12, look=-6, hands=(.30, -.52, .30), swing=(.44, .36), rise=.22, elbows=(.8, .1, -1), hips=-.01),
          cast=dict(openL=(48,), openR=(0,), aimR=(0, .5, 1, 1)))


def loaded(g):
    """The run with something under the left arm: shorter steps, and it leans away from the load."""
    from dataclasses import replace
    return replace(g, stride=2.34, frames=14, duty=(3 / 7, 3 / 7), bob=-.02, low=.10, lurch=(3, 0, -3), swing=(0, .40), over=dict(handL=(-.34, -.36, .34), elbowL=(1, -.35, -.55), openL=(10,)))


table = two.clips(s, two.stab(s)) | {'Throw': two.throw(s), 'Grab': two.grab(s), 'RunLoaded': two.going(s, loaded(s.run))}


def ears(p, name, t, T):
    if name == 'Striking': p.q['handR'] = p.q['handR'] - [0, .01 * two.bump(t, .3667, .4333), .03 * two.bump(t, .3667, .4333)]   # spreads the swing of the arm over the frames of the stab
    """They turn on their own as it listens, and lie back in a blow, a run and pain."""
    lie = {'Running': 24, 'RunLoaded': 26, 'Walking': 6}.get(name, 0.)
    if name in ('Falling', 'Rising'): lie = 18 * two.smooth((t if name == 'Falling' else T - t) / .4)
    if name in ('Striking', 'Hurt', 'Throw', 'Grab', 'Leaping'): lie = 30 * two.bump(t, 0, min(T, .9))
    tw = lambda *a: sum(two.bump(t, x, x + .30) for x in a) if name in ('Standing', 'Eating') else 0.
    for side, k, a in (('.L', 1, (.55, 2.6)), ('.R', -1, (1.45, 1.85, 3.3))): q = tw(*a); p.turns['Ear' + side] = (0, k * (lie - 16 * q), k * (9 * q - lie * .3))


hangs = [Hang('Sack', tuple(top + [.01, -.20, -.07]), stiff=320, weight=.9, drag=12, wind=.3, most=20, push=two.ball(R, 'Chest', (0, .82, .02), .165))]
L, Rr = (at['Hand' + q] + R.palm[q[1]] for q in ('.L', '.R'))
two.build(HERE, 'goblin', m, s, table, {'Cast.L': ('Hand.L', L), 'Cast.R': ('Hand.R', Rr), 'Mouth': ('Head', (0, 1.108, .124)), 'Back': ('Chest', (0, .87, -.10)), 'HeadTop': ('Head', (0, 1.33, .02))},
          dict(height=1.2, shoulder=.90, radius=.24, mass=32), bare=('Knife',), hangs=hangs, also=ears)
