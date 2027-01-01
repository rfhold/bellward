"""Wolf, hunts in packs. blender -b -t 1 --factory-startup --python-exit-code 1 -P build.py
A wedge: a mane like a hill over heavy shoulders, a low broad head with fangs, narrow hips. Dark back with hackles, pale throat, cheeks and legs."""
import pathlib
import sys
from math import cos, pi, radians, sin, tau

HERE = pathlib.Path(__file__).resolve().parent
sys.dont_write_bytecode = True; sys.path.insert(0, str(HERE.parent / '_kit'))
import numpy as np

import finish
import four
import paw
import prowl
from motion import K, bump, smooth
from rig import Rig
from shape import Model, color, mix, oval, ring

BLACK, DARK, UMBER, RUST = color(52, 43, 42), color(82, 65, 57), color(116, 87, 68), color(148, 108, 76)
SAND, CREAM, MILK = color(192, 160, 120), color(228, 206, 166), color(244, 230, 200)
NOSE, RIM, IRIS, MOUTH, TEETH, CLAW, INNER, SCAR = color(36, 29, 30), color(28, 20, 20), color(255, 186, 52), color(146, 52, 48), color(250, 240, 212), color(70, 58, 50), color(150, 104, 86), color(176, 112, 96)

Q = 1.36; O, TILT = np.array([.650, .900]), radians(18)    # size of the head; poll (z, y) and how much the head points down


def on(s, h, x=None):
    """Point of the head, s along it from the poll, h above it: (z, y) or (x, y, z)."""
    z, y = O + Q * (s * np.array([cos(TILT), -sin(TILT)]) + h * np.array([sin(TILT), cos(TILT)]))
    return (z, y) if x is None else (x * Q, y, z)


J = {'Hips': (None, (0, .735, -.335)), 'Spine': ('Hips', (0, .760, -.150)), 'Chest': ('Spine', (0, .765, .060)), 'Neck': ('Chest', (0, .755, .365)), 'Neck2': ('Neck', (0, .800, .500)),
     'Head': ('Neck2', on(.020, -.060, 0.)), 'Jaw': ('Head', on(.082, -.100, 0.)), 'Tail': ('Hips', (0, .765, -.455)), 'Tail2': ('Tail', (0, .560, -.620)), 'Mane': ('Chest', (0, .860, .400))}
for s, k in (('.L', 1), ('.R', -1)):
    J |= {'Ear' + s: ('Head', on(.030, .000, k * .062)),
          'Shoulder' + s: ('Chest', (k * .072, .830, .262)), 'Upper' + s: ('Shoulder' + s, (k * .118, .616, .420)), 'Fore' + s: ('Upper' + s, (k * .118, .480, .300)),
          'Cannon' + s: ('Fore' + s, (k * .112, .180, .365)), 'ForeFoot' + s: ('Cannon' + s, (k * .111, .0545, .379)),
          'Thigh' + s: ('Hips', (k * .062, .725, -.372)), 'Shin' + s: ('Thigh' + s, (k * .102, .496, -.262)), 'Hock' + s: ('Shin' + s, (k * .086, .256, -.458)), 'Foot' + s: ('Hock' + s, (k * .084, .050, -.401))}
FRONT, HIND = (.111, .446), (.084, -.330)

Model.tones = (.95, .98, 1., 1.04)                          # broad calm planes
m = Model(23)
flat = lambda rgb, tint=0: lambda c, n, i: (rgb, tint)

# --- trunk: deep in front, drawn up behind
RUMP = ((0, 0), (.05, .50), (.24, .92), (.50, 1), (.76, .80), (.95, .38), (1, 0))
DEEP = ((0, 0), (.04, .42), (.20, .84), (.44, 1), (.72, .82), (.93, .40), (1, 0))
trunk = [((-.500, .712), (-.488, .640), .034, RUMP), ((-.476, .792), (-.470, .588), .080, RUMP), ((-.385, .836), (-.385, .575), .106, RUMP), ((-.245, .832), (-.245, .612), .086, RUMP), ((-.095, .840), (-.090, .575), .092, RUMP), ((.055, .858), (.060, .478), .128, DEEP),
         ((.185, .880), (.195, .430), .150, DEEP), ((.290, .892), (.325, .430), .146, DEEP), ((.425, .892), (.505, .575), .112, DEEP), ((.545, .900), (.606, .725), .088, DEEP), ((.630, .905), (.668, .775), .070, DEEP)]
base = [{'Hips': 1}, {'Hips': 1}, {'Hips': 1}, mix('Hips', 'Spine', .45), mix('Hips', 'Spine', .95), mix('Spine', 'Chest', .5), {'Chest': 1}, {'Chest': 1}, mix('Chest', 'Neck', .7), mix('Neck', 'Neck2', .7), mix('Neck2', 'Head', .6)]


def coat(c, n, i):
    if n[1] < -.40: return CREAM * .82, 1
    if n[1] > .50: return DARK * (1.0 if i > 2 else .86), 1
    return (UMBER if c[1] > .72 else RUST if c[1] > .60 else SAND), 1


m.shell('Body', [ring(*q) for q in trunk], base, coat, rough=.004, caps=(.010, 0))


# --- the mane: a cape over the shoulders and a ruff round the head; dark above, its hem in pale locks
def cape(c, n, i):
    if abs(c[0]) < .105: return BLACK * (1.15 if n[2] < 0 else 1.), 1
    if c[1] > .78: return (DARK if i % 2 else UMBER), 1
    return (RUST if c[1] > .62 else SAND), 1


def ruff(c, n, i):
    if abs(c[0]) < .075 and n[1] > .2: return BLACK, 1
    if abs(c[0]) < .150 and n[1] > .2: return UMBER * (1. if i % 2 else .85), 1
    return (SAND * (1.06 if i % 2 else .94) if c[1] > .84 else CREAM if n[1] > -.45 else CREAM * .84), 1


paw.fur(m, 'Cape', [((.470, .930), (.610, .600), .118, 0, 0), ((.385, .985), (.545, .475), .172, .01, .05), ((.265, .985), (.410, .425), .186, .03, .09), ((.135, .940), (.265, .425), .172, .05, .12), ((.025, .892), (.150, .450), .148, (.17, .17, .14, .02), .07)],
        [mix('Chest', 'Neck', .8), mix('Chest', 'Neck', .4), {'Chest': 1}, {'Chest': 1}, mix('Spine', 'Chest', .75)], cape, rough=.006)
paw.fur(m, 'Ruff', [((.622, .925), (.708, .752), .082, 0, 0), ((.580, .955), (.706, .640), .150, .03, .10), ((.500, .975), (.662, .535), .216, .06, .20), ((.420, .985), (.600, .470), .240, .09, .24), ((.365, .960), (.550, .455), .216, (.19, .21, .19, .12), .14)],
        [mix('Neck2', 'Head', .6), mix('Neck2', 'Head', .15), mix('Neck', 'Neck2', .5), mix('Chest', 'Neck', .8), mix('Chest', 'Neck', .55)], ruff, rough=.007)


def spike(part, at, way, width, long, weights, paint, thick=.4, up=(0, 1, 0)):
    """One lock: a flat pyramid from at along way."""
    d = np.array(way, float); d /= np.linalg.norm(d); a = np.array(at, float); side = np.cross(d, up); side /= np.linalg.norm(side); n = np.cross(side, d)
    m.shell(part, [np.array([a + side * width, a + n * width * thick, a - side * width, a - n * width * thick]), np.array([a + d * long * .45 + side * width * .72, a + d * long * .45 + n * width * thick, a + d * long * .45 - side * width * .72, a + d * long * .45 - n * width * thick * .6]), np.array([a + d * long])], weights, paint)


def lock(part, at, way, width, long, weights, paint, sag=.55, thick=.30):
    """One broad tuft: it swells behind its root, lies back and hangs down to a ragged tip."""
    a = np.array(at, float); d = np.array(way, float); d /= np.linalg.norm(d); side = np.cross(d, (0, 1, 0)); side /= np.linalg.norm(side); rings = []
    for u, w in ((0, .80), (.34, 1.12), (.70, .74)):
        c = a + d * long * u - np.array([0, long * sag * u * u * .5, 0]); n = np.cross(side, d); t = width * thick * (1.2 if u == 0 else 1.)
        rings.append(np.array([c + side * width * w - n * t * .5, c + n * t, c - side * width * w - n * t * .5, c - n * t * .7]))
    m.shell(part, [*rings, np.array([a + d * long - np.array([0, long * sag * .5, 0]) + side * width * .25 * (1 if at[0] >= 0 else -1)])], weights, paint)


# hackles: broad tufts in three uneven rows, one over the other like shingles. They lie back, and rise only when it threatens
for i, (z, y, x, w, long, up) in enumerate((
        (.030, .888, .000, .062, .165, .16), (.105, .905, -.062, .058, .170, .20), (.120, .922, .040, .066, .215, .24), (.195, .930, -.030, .070, .200, .26), (.210, .925, .088, .056, .165, .20), (.275, .965, .026, .074, .260, .30), (.285, .940, -.090, .060, .190, .22),
        (.350, .985, -.026, .076, .240, .34), (.360, .955, .094, .058, .205, .24), (.425, .995, .030, .074, .275, .38), (.435, .965, -.086, .056, .180, .26), (.500, .990, -.022, .066, .215, .36), (.560, .970, .012, .052, .165, .34))):
    who = {'Chest': 1} if i < 3 else {'Mane': .5, 'Chest': .5} if i < 5 else {'Mane': .5, 'Neck2': .5} if i == 12 else {'Mane': 1}
    lock('Hackles', (x, y - .035, z), (x * 2.2, up, -1), w, long, who, lambda c, n, j, i=i, x=x: ((BLACK if abs(x) < .05 else DARK) * (1.18 if i % 3 == 1 else 1.) if j < 2 else UMBER, 1))
for k in (1, -1):                                           # tufts that stand off the elbows and the cheeks of the hips
    spike('Hackles', (k * .118, .560, .275), (k * .25, -.55, -1), .036, .130, {'Chest': 1}, flat(CREAM, 1), .6)

# --- head: a broad wedge with a heavy brow
SKULL = ((0, 0), (.02, .55), (.22, .98), (.55, 1), (.86, .78), (1, .40), (1, 0))
SNOUT = ((0, 0), (.0, .62), (.18, .94), (.56, 1), (.88, .96), (1, .80), (1, 0))
skull = [((-.018, -.036), (.004, -.112), .056, SKULL), ((.024, .010), (.038, -.140), .084, SKULL), ((.072, .020), (.084, -.140), .097, SKULL), ((.118, .012), (.122, -.128), .088, SKULL), ((.150, -.022), (.155, -.114), .062, SNOUT), ((.183, -.034), (.187, -.106), .052, SNOUT),
         ((.232, -.037), (.236, -.103), .049, SNOUT), ((.274, -.040), (.272, -.100), .045, SNOUT), ((.296, -.050), (.288, -.096), .032, SNOUT)]


def face(c, n, i):
    """Black forehead and bridge, pale brows, cheeks and lips."""
    under, up, x = n @ [0, -cos(TILT), -sin(TILT)], n @ [0, cos(TILT), sin(TILT)], abs(c[0]) / Q
    if under > .85: return MOUTH, 0
    if i >= 4: return (DARK * (1. if i < 6 else .75) if up > .5 and x < .026 else RUST if up > .5 else MILK * (.94 if i < 6 else .82)), 1
    if i == 3: return (DARK if up > .5 and x < .030 else MILK), 1
    if up > .35: return (DARK if x < .030 else RUST), 1
    return SAND, 1


m.shell('Head', [ring(on(*a), on(*b), w * Q, out) for a, b, w, out in skull], {'Head': 1}, face, rough=.001, caps=(0, .003))
m.shell('Nose', [[on(q, h, x) for h, x in ((-.036, 0), (-.043, .026), (-.068, .017), (-.068, -.017), (-.043, -.026))] for q in (.280, .310)], {'Head': 1}, flat(NOSE), caps=(0, .003))
paw.fur(m, 'Cheeks', [(on(.144, -.054), on(.146, -.130), .068 * Q, 0, 0), (on(.092, -.030), on(.106, -.170), .124 * Q, .02, .10), (on(.030, -.020), on(.062, -.200), .160 * Q, .095, .11)], {'Head': 1}, lambda c, n, i: (MILK * (.92 if n[1] > .25 else 1. if n[1] > -.4 else .82), 1), hang=(.0, -.42, -.80), rough=.003)
JAW = ((0, 0), (0, .92), (.55, 1), (1, .55), (1, 0))
m.shell('Jaw', [ring(on(*a), on(*b), w * Q, JAW) for a, b, w in (((.084, -.112), (.090, -.160), .058), ((.146, -.106), (.151, -.153), .054), ((.198, -.101), (.200, -.140), .046), ((.246, -.099), (.246, -.132), .040), ((.272, -.098), (.266, -.120), .027))], {'Jaw': 1},
        lambda c, n, i: ((MOUTH, 0) if n @ [0, cos(TILT), sin(TILT)] > .8 else (MILK * (.92 if i > 1 else .80), 1)), rough=.001)
m.shell('Tongue', [np.array([on(s, h, x) for x, h in ((-w, -.104), (0, -.100), (w, -.104), (0, -.110))]) for s, w in ((.100, .026), (.190, .030), (.250, .020))], {'Jaw': 1}, flat(color(206, 92, 84)))
for bone, sign, row in (('Head', -1, ((.256, .0330, .050, .0110), (.222, .0400, .022, .0090), (.196, .0440, .026, .0100))), ('Jaw', 1, ((.262, .0240, .042, .0092), (.225, .0340, .018, .0080)))):
    for s, x, long, r in row:
        h = -.092 if sign < 0 else -.108; m.shell('Teeth', [np.array([on(s + r * cos(a), h, x + r * .8 * sin(a)) for a in (0, 2.1, 4.2)]), np.array([on(s - .006, h + sign * long, x * 1.02)])], {bone: 1}, flat(TEETH), mirror=True)
four.patch(m, 'Head', on, [(.178, -.052), (.148, -.064), (.120, -.052), (.108, -.022), (.140, -.022), (.166, -.034)], (.0020, .003), RIM, 0, 'Lids')
four.patch(m, 'Lids', on, [(.166, -.0475), (.142, -.055), (.123, -.0415), (.140, -.0310)], (.0012, .0026), IRIS, 0, 'Eyes')
for k in (1, -1):                                            # brows that press on the eyes
    m.shell('Brows', [np.array([on(.170, -.028, k * .042), on(.172, -.018, k * .036), on(.166, -.022, k * .050)]), np.array([on(.128, -.012, k * .080), on(.130, .010, k * .070), on(.120, -.006, k * .092)]), np.array([on(.066, .006, k * .098)])], {'Head': 1}, flat(BLACK, 1))

# ears: big blades with a nick, open to the front
ear = [(0, .042, .022, .30, 0), (.040, .052, .034, .60, .003), (.090, .038, .024, .60, .002), (.128, .016, .011, .50, -.004), (.142, 0, 0, 0, -.006)]  # along, half width, depth, fold, bent back
root, up = np.array(on(.028, -.004, .062)), np.array([.42, .90, -.02]); up /= np.linalg.norm(up); f = np.array([.34, 0, .94]); f -= up * (f @ up); f /= np.linalg.norm(f); r = np.cross(up, f)
rows = [[root + up * a + f * (b - d), root + up * a + f * b + r * w, root + up * a + f * (b - d * q), root + up * a + f * b - r * w] if w else [root + up * a + f * b] for a, w, d, q, b in ear]
m.shell('Ears', rows, [{'Head': .5, 'Ear.L': .5}] + [{'Ear.L': 1}] * 4, lambda c, n, i: ((UMBER * (.95 if i < 2 else 1) if i < 2 and n @ f < .1 else BLACK * 1.2 if n @ f < .1 else INNER * (.72, .92, .84, .6)[i]), 1), mirror=True)

# --- tail: a long brush
hang = [(.790, -.430, .034, .034), (.750, -.520, .052, .046), (.665, -.590, .076, .062), (.555, -.635, .092, .074), (.445, -.655, .084, .070), (.345, -.655, .056, .048)]
rows = [oval(0, y, z, a, b, 6, turn=180) for y, z, a, b in hang]
for i in (2, 3, 4): rows[i] += (rows[i] - rows[i].mean(0)) * np.array([.16 if j % 2 else -.10 for j in range(6)])[:, None]
m.shell('Tail', rows + [np.array([[0, .245, -.640]])], [mix('Hips', 'Tail', .3), {'Tail': 1}, {'Tail': 1}, mix('Tail', 'Tail2', .5), {'Tail2': 1}, {'Tail2': 1}, {'Tail2': 1}],
        lambda c, n, i: (BLACK if i > 4 else DARK * (1.1 if i % 2 else .95) if i == 0 or n[2] < -.3 else UMBER if abs(n[0]) > .4 and i < 4 else CREAM * .92, 1), rough=.005)


# --- legs: heavy forearms, dark stripe in front, pale below
def leg(c, n, i):
    y = c[1]
    if c[2] > 0 and .16 < y < .46 and n[2] > .72: return UMBER, 1
    return (UMBER if y > .68 else RUST if y > .54 else SAND if y > .40 else CREAM * (1. if y > .16 else .86)), 1


fore = [oval(*q) for q in ((.046, .800, .278, .020, .040), (.084, .720, .316, .040, .080, 6, 10), (.114, .612, .360, .056, .092, 6, 6), (.114, .512, .327, .050, .074), (.115, .420, .316, .040, .052), (.114, .305, .340, .031, .040), (.111, .194, .361, .033, .038), (.110, .118, .369, .029, .034), (.110, .061, .378, .035, .042), (.110, .026, .392, .040, .046))]
m.shell('Legs', fore, [{'Shoulder.L': 1}, {'Shoulder.L': 1}, mix('Shoulder.L', 'Upper.L', .5), {'Upper.L': .55, 'Fore.L': .45}, {'Fore.L': 1}, {'Fore.L': 1}, mix('Fore.L', 'Cannon.L', .5), {'Cannon.L': 1}, mix('Cannon.L', 'ForeFoot.L', .5), {'ForeFoot.L': 1}], leg, rough=.002, mirror=True)
hind = [oval(*q) for q in ((.028, .776, -.354, .018, .036), (.060, .714, -.366, .042, .080, 6, 12), (.098, .606, -.346, .056, .120, 6, 5), (.106, .497, -.333, .048, .100, 6, 8), (.099, .405, -.370, .037, .068, 6, 16), (.090, .322, -.426, .027, .042, 6, 26), (.086, .256, -.458, .026, .038, 6, 10),
                          (.084, .153, -.433, .022, .028), (.084, .057, -.401, .030, .038), (.084, .026, -.386, .034, .044))]
m.shell('Legs', hind, [mix('Hips', 'Thigh.L', .5), {'Thigh.L': 1}, {'Thigh.L': 1}, mix('Thigh.L', 'Shin.L', .5), {'Shin.L': 1}, {'Shin.L': 1}, mix('Shin.L', 'Hock.L', .5), {'Hock.L': 1}, mix('Hock.L', 'Foot.L', .5), {'Foot.L': 1}], leg, rough=.002, mirror=True)
paw.paws(m, FRONT, HIND, ((.064, .124, .076), (.052, .106, .064)), flat(CREAM * .80, 1), .014, CLAW)


# --- clips. The head hangs low and stays on its mark while the body works under it.
def low(p, neck, neck2, head, firm=1.): paw.steady(p, neck, neck2, head, firm)


def rate(x, a, b): return min(1., max(0., (x - a) / (b - a)))


def standing(s, t, T):
    """Stares with a low head, breathes hard, moves its weight from one shoulder to the other; one short look aside, one flick of the ears."""
    p = paw.Pose(); u = t / T; h = s.size; b = sin(tau * 4 * u); w = sin(tau * u); aside = K(u, (0, 0), (.44, 0), (.50, 1), (.62, 1), (.68, 0), (1, 0))
    p.move += [.028 * h * w, h * (-.050 + .006 * b), .010 * h * sin(tau * 2 * u)]
    p.add(Hips=(2, 0, -2.5 * w), Spine=(-1.0 * b, 2 * aside, 0), Chest=(1.6 * b, 3 * aside, 4.5 * w), Jaw=(5 + 2 * b, 0), Mane=(-3 - 2.5 * b, 0), Tail=(16 + 1.5 * b, 7 * sin(tau * 2 * u)), Tail2=(8, 11 * (sin(tau * 2 * u - .8) + sin(.8) * cos(pi * u) ** 2)))
    low(p, 30 + 1.2 * b, 6, -30 - 1.2 * b); p.add(Neck=(0, 10 * aside, -2 * w), Neck2=(0, 12 * aside), Head=(0, 12 * aside, 5 * aside)); paw.ears(p, s, 6 + 30 * bump(u, .20, .27) - 8 * aside, 6 + 30 * bump(u, .80, .87))
    for leg, x, z, bl in (('LF', .02, .05, -5 - 5 * w), ('RF', .02, -.06, 5 + 5 * w), ('LH', .03, -.09, 0), ('RH', .03, .04, 0)): p.feet[leg] = dict(x=(x if leg[0] == 'L' else -x) * h, z=z * h) | (dict(blade=bl) if leg[1] == 'F' else {})
    return p


def stalking(s, t, T):
    """The walk: long low steps, the shoulder blades rise one after the other, the spine swings, the head does not."""
    p = paw.walking(s, t, T); u = t / T; w = tau * u; h = s.size; stride, _, duty, _ = s.walk; mid = duty / 2; f = tau * (mid + s.beat)
    p.move += [.012 * h * cos(w - tau * mid), -.045 * h, 0]
    p.add(Hips=(3, -3.5 * cos(w), 3 * cos(w - tau * mid)), Spine=(0, 4.5 * cos(w)), Chest=(2, 3 * cos(w - tau * s.beat), 5 * cos(w - f)), Mane=(-4 + 3 * cos(2 * w), 0, -6 * cos(w - f)), Jaw=(4, 0), Tail=(14, 5 * sin(w)), Tail2=(4, 6 * sin(w - .9)))
    p.turns['Neck'] = p.turns['Neck2'] = p.turns['Head'] = (0, 0, 0)
    yaw = sum(p.turns.get(b, (0, 0, 0))[1] for b in ('Hips', 'Spine', 'Chest')); roll = sum(p.turns.get(b, (0, 0, 0))[2] for b in ('Hips', 'Spine', 'Chest'))
    low(p, 39, 5, -37 + 1.5 * cos(2 * w)); p.add(Neck=(0, -.6 * yaw, -.5 * roll), Head=(0, -.4 * yaw, -.4 * roll))
    return p


def running(s, t, T):
    """Gallop that folds and throws the whole body: far apart in the reach, the hind feet past the forefeet in the gather."""
    p = paw.running(s, t, T); u = t / T; c = lambda at: cos(tau * (u - at)); h = s.size
    p.move += [0, -.030 * h, .02 * h * c(.45)]
    p.add(Mane=(8 + 9 * c(.30), 0), Jaw=(9 + 5 * c(.1), 0), Tail=(-16 + 7 * c(.30), 0), Tail2=(8 * c(.52), 0)); low(p, 14, 3, -13, 0.)
    return p


SNAP = .5


def biting(s, t, T):
    """Quick snap: the weight sinks back over bent hocks and the lips open, it holds; then the neck shoots out like a bolt from one side, the jaws shut, the head rips to the other."""
    p = paw.Pose(); h = s.size; k = lambda *a: K(t, *a); e = SNAP; rip = sin(tau * 4 * (t - e)) * bump(t, e + .02, e + .44); q = sin(tau * 9 * t) * bump(t, .18, .46)
    p.move += [h * k((0, 0), (.24, .06), (.41, .07), (e, -.03), (.72, -.03), (T, 0)) + .012 * h * rip, h * k((0, -.05), (.24, -.17), (.41, -.19), (e, -.13), (.62, -.15), (.86, -.05), (T, -.05)), h * k((0, 0), (.24, -.20), (.41, -.26), (e, .30), (.56, .27), (.72, .14), (.92, .01), (T, 0))]
    p.add(Hips=(k((0, 2), (.26, -4), (.41, -5), (e, 7), (.66, 4), (T, 2)), k((0, 0), (.41, -10), (e, 5), (T, 0)), 0), Spine=(k((0, 0), (.28, 12), (.41, 14), (e, -9), (.66, 0), (T, 0)), k((0, 0), (.41, -8), (e, 6), (T, 0)), 0), Chest=(k((0, 0), (.28, 4), (.41, 5), (e, 5), (T, 0)), k((0, 0), (.41, -6), (e, 6), (T, 0)) + 7 * rip, k((0, 0), (.41, -9), (e, 8), (.7, 0), (T, 0)) + 5 * rip),
          Mane=(k((0, -3), (.20, -26), (.44, -30), (e, 4), (.8, -4), (T, -3)), 0), Jaw=(k((0, 5), (.24, 16), (.40, 24), (e - .045, 52), (e + .02, 2), (.70, 3), (T, 5)), 0), Tail=(k((0, 16), (.28, 40), (.41, 46), (e + .05, 66), (.70, 34), (T, 16)), 4 * q), Tail2=(k((0, 8), (.41, 14), (e + .08, 30), (.75, 4), (T, 8)), 7 * q))
    low(p, k((0, 30), (.26, -18), (.41, -22), (e, 26), (.62, 26), (.86, 30), (T, 30)), k((0, 6), (.26, 34), (.41, 38), (e, 0), (.62, 8), (T, 6)), k((0, -30), (.26, -24), (.41, -26), (e, -24), (.60, -8), (.86, -28), (T, -30)), 1 - .15 * bump(t, 0, T))
    p.add(Neck=(0, k((0, 0), (.41, 14), (e, -8), (.7, 0), (T, 0)) + 14 * rip), Neck2=(0, 8 * rip), Head=(0, k((0, 0), (.41, 8), (e, 0), (T, 0)) + 10 * rip, k((0, 0), (.41, 16), (e, -16), (.70, 0), (T, 0)) + 24 * rip)); paw.ears(p, s, k((0, 6), (.16, 52), (.70, 50), (T, 6)))
    st = lambda a, b, y: paw.step(t, a, b, y * h, 50, 34); g = lambda v: h * k((0, v), (T, v))
    p.feet['LF'] = (st(.34, e, .10) if t < .66 else st(.72, .94, .06)) | dict(x=.02 * h, z=h * k((0, .05), (.34, .05), (e, .40), (.72, .40), (.94, .05), (T, .05)), blade=k((0, -5), (.36, 8), (e, -18), (.7, -10), (T, -5)))
    p.feet['RF'] = (st(.06, .22, .05) if t < .5 else st(.86, 1.02, .04)) | dict(x=-.02 * h, z=h * k((0, -.06), (.06, -.06), (.22, .02), (.86, .02), (1.02, -.06), (T, -.06)), blade=k((0, 5), (.36, -10), (e, 12), (.7, 8), (T, 5)))
    for leg, x, z, tip in (('LH', .03, -.09, 30), ('RH', -.03, .04, 24)): p.feet[leg] = dict(x=x * h, z=z * h, pitch=k((0, 0), (.41, 0), (e, tip), (.62, tip * .8), (.84, 0), (T, 0)))
    return p


FALL, OFF = 26 / 30, .60


def pouncing(s, t, T):
    """Creeps down until the breast brushes the ground, rear up and shaking; bursts out long and flat with the paws ahead; comes down on them, jaws first, and skids."""
    p = paw.Pose(); h = s.size; k = lambda *a: K(t, *a); e = FALL; up = 1.5 * s.lift; wag = sin(tau * 5 * t) * bump(t, .14, .58)
    p.move += [.018 * h * wag, h * k((0, -.05), (.26, -.18), (.50, -.195), (OFF, -.02), (.72, up), (e, .14), (e + .14, -.09), (1.16, -.06), (1.40, -.05), (T, -.05)), h * k((0, 0), (.26, -.10), (.50, -.20), (OFF, .09), (.74, .12), (e, -.04), (e + .14, -.10), (1.24, .012), (T, 0))]
    p.add(Hips=(k((0, 2), (.26, 13), (.50, 15), (OFF, -26), (.72, -8), (e, 20), (e + .14, 9), (1.22, -3), (T, 2)), 0, 3 * wag), Spine=(k((0, 0), (.30, 3), (.50, 6), (OFF + .04, -20), (.76, -10), (e, 8), (e + .16, 15), (1.3, 0), (T, 0)), 0), Chest=(k((0, 0), (.30, -6), (.50, -8), (OFF, -8), (.74, -4), (e, 6), (e + .16, 8), (T, 0)), 0),
          Mane=(k((0, -3), (.24, -24), (.52, -28), (.70, 16), (e + .05, -16), (1.2, 4), (T, -3)), 0), Jaw=(k((0, 5), (.40, 10), (.60, 22), (e - .07, 54), (e + .015, 3), (1.2, 4), (T, 5)), 0), Tail=(k((0, 16), (.30, 34), (.50, 38), (OFF + .05, 60), (.82, 82), (1.08, 26), (T, 16)), 8 * wag), Tail2=(k((0, 8), (.50, 10), (.68, 2), (.92, 32), (1.16, -8), (T, 8)), 14 * sin(tau * 5 * t - .8) * bump(t, .14, .58)))
    low(p, k((0, 30), (.28, 16), (.50, 14), (OFF, 4), (.74, 6), (e, 20), (e + .16, 6), (1.2, 22), (T, 30)), k((0, 6), (.5, 2), (OFF, -4), (e, 4), (T, 6)), k((0, -30), (.28, -36), (.50, -40), (OFF, -10), (e - .06, -30), (e, -10), (e + .16, -14), (T, -30)), 1 - .15 * bump(t, 0, T))
    shake = sin(tau * 4 * (t - e)) * bump(t, e + .03, e + .42); p.add(Neck=(0, 9 * shake), Head=(0, 9 * shake, 18 * shake))
    paw.ears(p, s, k((0, 6), (.20, -6), (.50, 8), (.64, 50), (1.1, 44), (T, 6))); paw.flight(p, s, k, t, T, (.50, .92), (.60, 1.05), up, .62, .56)
    for leg in paw.FEET:
        m_ = 1 if leg[0] == 'L' else -1; x, z = ((.02, .05 if m_ > 0 else -.06) if leg[1] == 'F' else (.03, -.09 if m_ > 0 else .04)); p.feet[leg]['x'] = p.feet[leg].get('x', 0) + m_ * x * h; p.feet[leg]['z'] = p.feet[leg].get('z', 0) + z * h
        if leg[1] == 'F': p.feet[leg]['blade'] = p.feet[leg].get('blade', 0) - 5 * m_
    return p


GRAB = .70


def pulling(s, p, h):
    """Rump low and back, forelegs braced: how it hangs on to somebody."""
    p.move += [0, -.15 * h, -.02 * h]; p.add(Hips=(10, 0), Spine=(-7, 0), Chest=(-6, 0), Mane=(-26, 0), Jaw=(13, 0), Tail=(52, 0), Tail2=(18, 0)); low(p, -2, 16, -12, 1.)
    paw.ears(p, s, 54)
    for leg, x, z in (('LF', .05, .20), ('RF', -.05, .12), ('LH', .05, -.04), ('RH', -.05, .06)): p.feet[leg] = dict(x=x * h, z=z * h)


def grabbing(s, t, T):
    """Sinks far down and back, head low and aside, mouth wide; throws itself up at the foe with both paws; the jaws shut and stay shut while it drops back on its feet and pulls."""
    p = paw.Pose(); h = s.size; k = lambda *a: K(t, *a); e = GRAB; q = sin(tau * 10 * t) * bump(t, .16, .46)
    p.move += [h * (k((0, 0), (.28, -.05), (.46, -.06), (e, .02), (T, 0)) + .008 * q), h * k((0, -.05), (.26, -.19), (.46, -.21), (e - .10, -.02), (e, .015), (e + .12, -.15), (1.02, -.14), (1.30, -.06), (T, -.05)), h * k((0, 0), (.26, -.20), (.46, -.29), (e, .30), (e + .12, .10), (1.02, .02), (T, 0))]
    p.add(Hips=(k((0, 2), (.26, 4), (.46, 6), (e - .06, -16), (e, -14), (e + .12, 10), (1.0, 8), (T, 2)), k((0, 0), (.44, 9), (e, -3), (T, 0)), 0), Spine=(k((0, 0), (.30, 8), (.46, 10), (e, -10), (e + .12, -7), (1.0, -4), (T, 0)), k((0, 0), (.44, 8), (e, -4), (T, 0)), 0), Chest=(k((0, 0), (.30, 4), (.46, 6), (e, -6), (e + .14, -6), (T, 0)), k((0, 0), (.44, 8), (e, -4), (T, 0)), k((0, 0), (.44, 8), (e, -4), (T, 0))),
          Mane=(k((0, -3), (.20, -22), (.46, -30), (e, 6), (e + .14, -26), (T, -3)), 0), Jaw=(k((0, 5), (.22, 14), (.44, 30), (e - .05, 56), (e + .02, 13), (.98, 13), (1.16, 5), (T, 5)), 0), Tail=(k((0, 16), (.30, 28), (.46, 30), (e, 74), (e + .14, 52), (1.1, 30), (T, 16)), 5 * q), Tail2=(k((0, 8), (.44, 10), (e + .06, 28), (e + .2, 18), (T, 8)), 8 * q))
    low(p, k((0, 30), (.26, 2), (.46, -4), (e, 4), (e + .12, -2), (1.0, 6), (T, 30)), k((0, 6), (.26, 26), (.46, 32), (e, -4), (e + .12, 16), (T, 6)), k((0, -30), (.26, -26), (.46, -30), (e, -6), (e + .12, -12), (1.0, -16), (T, -30)), 1 - .15 * bump(t, 0, T))
    p.add(Neck=(0, k((0, 0), (.44, -14), (e, 4), (T, 0))), Head=(0, k((0, 0), (.44, -10), (e, 0), (T, 0)), k((0, 0), (.44, -18), (e - .04, 26), (e + .2, 10), (T, 0)))); paw.ears(p, s, k((0, 6), (.16, 40), (.46, 54), (1.0, 50), (T, 6)))
    st = lambda a, b, y: paw.step(t, a, b, y * h, 50, 34); g = lambda *v: h * k(*v)
    for leg, x, z, on_, lead, off in (('LF', .02, .05, .20, .50, 1.02), ('RF', -.02, -.06, .12, .46, 1.16)):
        wide = .05 if x > 0 else -.05
        p.feet[leg] = (st(lead, e + .11, .30) if t < .95 else st(off, off + .16, .05)) | dict(x=g((0, x), (lead, x), (e + .11, wide), (off, wide), (off + .16, x), (T, x)), z=g((0, z), (lead, z), (e, .46), (e + .11, on_), (off, on_), (off + .16, z), (T, z)), blade=k((0, -250 * x), (.46, 6), (e, -20), (e + .11, -8), (T, -250 * x)))
    for leg, x, z in (('LH', .03, -.09), ('RH', -.03, .04)): p.feet[leg] = dict(x=x * h, z=z * h, pitch=k((0, 0), (.46, 0), (e, 30), (e + .12, 0), (T, 0)))
    return p


def tearing(s, t, T):
    """The jaws are shut; it digs in, and the head rips from side to side with the whole neck behind it. The body follows late."""
    p = paw.Pose(); h = s.size; pulling(s, p, h); a = tau * 2 * t / T; rip, late, tug = sin(a), sin(a - .9), sin(2 * a - .5)
    p.move += [.030 * h * late, .010 * h * tug, -.022 * h * tug]
    p.add(Neck=(3 * tug, 17 * rip, 0), Neck2=(0, 13 * rip, 6 * rip), Head=(-4 * tug, 15 * rip, 26 * rip), Chest=(0, 7 * late, 6 * late), Spine=(0, -5 * late, 0), Hips=(0, -5 * late, 3 * late), Mane=(4 * tug, 5 * late), Tail=(3 * tug, -9 * late), Tail2=(0, -12 * sin(a - 1.6)))
    return p


def growling(s, t, T):
    """Forelegs wide, breast low, lips up, every hair on end."""
    p = paw.casting(s, t, T); q = sin(tau * 18 * t / T); p.move += [0, -.05 * s.size, 0]; p.add(Mane=(-32 + 1.5 * q, 0), Jaw=(6, 0), Hips=(3, 0), Head=(-3, 0, 1.2 * q)); return p


def hurt(s, t, T):
    """A blow from the front: the head is thrown up and aside, the forehand leaves the ground, it catches itself low."""
    p = paw.hurt(s, t, T); u = t / T; h = s.size; k = lambda *a: K(u, *a)
    p.move += [h * k((0, 0), (.22, -.05), (.6, .01), (1, 0)), h * k((0, -.05), (.20, .02), (.50, -.06), (1, -.05)), h * k((0, 0), (.24, -.12), (.6, -.03), (1, 0))]
    p.add(Hips=(k((0, 2), (.20, -9), (.5, 4), (1, 2)), 0, k((0, 0), (.24, 7), (1, 0))), Spine=(k((0, 0), (.24, 6), (1, 0)), 0), Mane=(k((0, -3), (.22, 22), (.55, -20), (1, -3)), 0), Tail=(k((0, 16), (.3, 4), (1, 16)), 0), Tail2=(8, 0)); low(p, k((0, 28), (.20, -14), (.55, 16), (1, 28)), 6, k((0, -30), (.20, -26), (.55, -20), (1, -30)), 0.)
    for leg, x, z in (('LF', .02, .05), ('RF', -.02, -.06), ('LH', .03, -.09), ('RH', -.03, .04)): p.feet.setdefault(leg, {}); p.feet[leg]['x'] = p.feet[leg].get('x', 0) + x * h; p.feet[leg]['z'] = p.feet[leg].get('z', 0) + z * h
    p.feet['LF']['blade'], p.feet['RF']['blade'] = -5, 5; p.add(Jaw=(5, 0)); paw.ears(p, s, 6)
    return p


def eased(fn, a=.16, b=.16, stay=False, raised=None):
    """A plain clip of the kit that begins and ends in the stance of this wolf. stay: the feet keep the places of the stance; raised(u): more height and turns for the bigger head."""
    def f(s, t, T):
        p = fn(s, t, T); w = max(1 - K(t / a, (0, 0), (1, 1)), 1 - K((T - t) / b, (0, 0), (1, 1))) if t < a or t > T - b else 0.
        if raised:
            up, turns = raised(t / T); p.move += [0, up * s.size, 0]; p.add(**turns)
        if w > 0 or stay:
            q = standing(s, 0., 5.)
            for n in set(p.turns) | set(q.turns): p.turns[n] = tuple(x + y * w for x, y in zip(p.turns.get(n, (0, 0, 0)), q.turns.get(n, (0, 0, 0))))
            p.move += q.move * w
            for n, ft in q.feet.items():
                g = p.feet.setdefault(n, {})
                for c, v in ft.items(): g[c] = g.get(c, 0) + v * (1 if stay and c in 'xz' else w)
        return p
    return f


HOME = dict(at=(0, -.05, 0), hips=(2, 0, 0), mane=(-3, 0, 0), jaw=(5,), tail=(16, 0, 0), tail2=(8, 0, 0), neck=(30, 0, 0), neck2=(6, 0, 0), head=(-30, 0, 0), ears=(6, 6), LF=(.02, 0, .05, 0, 0, -5), RF=(.02, 0, -.06, 0, 0, 5), LH=(.03, 0, -.09, 0, 0, 0), RH=(.03, 0, .04, 0, 0, 0))
CRY = (0., 1.1457, .5809)                                     # where the mouth is at the howl, from the rules


def hunting():
    """The gallop over two bounds that are not the same: one leads with the left and is long and flat, the next with the right and is higher. The back shuts like a knife while no foot is on the ground, and opens in the next beat."""
    # the feet stand for whole pictures, or they slide between them; the forepaws are highest late, when the back opens and lifts the shoulders, or the elbows snap
    land = lambda *a: [(q / 24 - 1e-5, (q + 2) / 24 + 1e-5) for q in a]; sp = dict(LH=land(0, 13), RH=land(1, 12), LF=land(5, 18), RF=land(6, 17))
    rows = {c: [] for c in ('at', 'hips', 'spine', 'chest', 'neck', 'neck2', 'head', 'tail', 'tail2', 'mane', 'jaw', 'ears')}
    for n, m, q in ((0, 1, .92), (1, -1, 1.12)):
        for c, at in dict(at=[(.05, (.012, -.0035, .03)), (.16, (.006, .025 + .006 * n, .06)), (.21, (0, -.0035, .04)), (.29, (-.012, -.0125, -.02)), (.425, (0, .025 + .015 * n, -.05))],
                          hips=[(.02, (3, 5, 3)), (.115, (-6.5, 3, 4)), (.165, (-2, 0, 0)), (.21, (6, -2, -1)), (.275, (10, -4, -3)), (.355, (13, -4, -4)), (.45, (0, 2, 0))], spine=[(.015, (6.8, 5)), (.11, (-3.5, 0)), (.16, (-7, -3)), (.21, (-3.5, -4)), (.29, (0, -3)), (.37, (4.8, 0)), (.46, (8.8, 5))],
                          chest=[(.06, (0, 0, 2)), (.16, (-3, 3, 3)), (.21, (4, 3, 0)), (.29, (6, 3, -4)), (.42, (-3, 0, -2))], neck=[(.05, (19, -3)), (.17, (9, -2)), (.30, (24, 2)), (.43, (12, 0))], neck2=[(.1, (4, 0)), (.35, (0, 0))], head=[(.06, (-17, 0, -2)), (.18, (-10, 0, 0)), (.31, (-22, 0, 2)), (.44, (-10, 0, 0))],
                          tail=[(.03, (10, 5)), (.14, (-14, 0)), (.25, (-26, -5)), (.40, (0, -3))], tail2=[(.09, (16, 6)), (.21, (0, 0)), (.32, (-16, -6)), (.46, (8, 0))], mane=[(.05, (-4, 0)), (.20, (18, 0)), (.33, (-6, 0)), (.44, (12, 0))], jaw=[(.05, (6,)), (.18, (20,)), (.32, (8,))], ears=[(.1, (34, 34)), (.35, (44, 44))]).items():
            for u, v in at: rows[c].append((round(u + n / 2, 4), tuple(x * (m if i and c not in ('at', 'ears') or c == 'at' and i == 0 else 1) * (q if c not in ('at', 'neck', 'head', 'jaw', 'ears') else 1) for i, x in enumerate(v))))
    return prowl.gait(style, 7.2 / style.size, 24, sp, (.33, .26), rows, reach=dict(LF=-.16, RF=-.16, LH=.10, RH=.10), wide=dict(LF=-.02, RF=-.02, LH=.01, RH=.01), out=dict(LH=.03, RH=.03), back=((8, 30), (20, 62)), blade=18., brief=(6, (5, 3)), fold=16, peak=(.8, .4))


def bounding():
    """All four legs go up under the arched back, like a cat over a wall; it comes down on one forepaw, then the other, and the hind paws land past them."""
    return prowl.play([(.22, dict(at=(0, -.24, -.12), hips=(-3, 0, 0), spine=(12, 0), chest=(3, 0, 0), neck=(6, 0), neck2=(16, 0), head=(-24, 0), ears=(-6, -6), jaw=(2,), tail=(34, 0), tail2=(16, 0), LF=(.02, 0, .0, 8, 0, 8), RF=(.02, 0, -.06, 8, 0, 8))), (.31, dict(at=(0, -.02, .02), hips=(-26, 0, 0), spine=(-6, 0), chest=(-4, 0, 0), neck=(-6, 0), neck2=(0, 0), head=(-8, 0), LF=(.02, .26, .02, 54, 74, 4), RF=(.02, .22, .0, 54, 74, 4), LH=(.03, 0, -.09, 18, 0, 0), RH=(.03, 0, .04, 18, 0, 0))),
            (.3667, dict(at=(0, .10, .12), hips=(-25, 0, 0), spine=(-12, 0), mane=(10, 0), tail=(46, 0), LF=(.02, .40, .10, 60, 90, 0), RF=(.02, .38, .08, 60, 90, 0), LH=(.03, .004, -.09, 44, 0, 0), RH=(.03, .004, .04, 44, 0, 0))), (.4667, dict(at=(0, .27, .08), hips=(2, 0, 0), spine=(13, 0), chest=(4, 0, 0), neck=(14, 0), neck2=(4, 0), head=(-20, 0), jaw=(10,), tail=(8, 0), tail2=(-12, 0), LF=(.02, .42, .16, 50, 84, -8), RF=(.02, .46, .10, 50, 84, -8), LH=(.03, .42, .24, 20, 0, 0), RH=(.03, .38, .16, 20, 0, 0))),
            (.5667, dict(at=(0, .08, .0), hips=(17, 0, 2), spine=(5, 0), chest=(5, 0, 3), neck=(30, 0), neck2=(2, 0), head=(-26, 0), mane=(-12, 0), LF=(.0, .0, .16, -4, 0, -16), RF=(.02, .12, .20, 10, 24, -18), LH=(.05, .32, .18, 16, 0, 0), RH=(.05, .28, .10, 16, 0, 0))), (.63, dict(RF=(.02, 0, .24, 0, 0, -18), LF=(.0, 0, .16, 4, 0, -4))), (.68, dict(at=(0, -.12, -.02), hips=(12, 0, -3), spine=(17, 0), chest=(7, 0, -3), neck=(22, 0), neck2=(0, 0), tail=(-14, 0), LH=(.06, .04, .22, 6, 0, 0), RH=(.06, .06, .20, 8, 0, 0))),
            (.73, dict(LH=(.06, 0, .20, 0, 0, 0), RH=(.06, 0, .17, 0, 0, 0), RF=(.02, 0, .24, 12, 0, 6), LF=(.0, .05, .14, 24, 26, 0))), (.80, dict(at=(0, -.17, .04), hips=(-8, 0, 0), spine=(9, 0), chest=(0, 0, 0), neck=(16, 0), neck2=(10, 0), head=(-28, 0), tail=(30, 0), ears=(20, 20), LF=(.02, 0, .06, 0, 0, -5), RF=(.02, .05, .08, 24, 26, 0))), (.88, dict(at=(0, -.05, .0), hips=(1, 0, 0), spine=(-2, 0), RF=(.02, 0, -.06, 0, 0, 5), LH=(.03, .05, .04, 10, 0, 0), RH=(.06, 0, .17, 4, 0, 0))), (.94, dict(LH=(.03, 0, -.09, 0, 0, 0), RH=(.04, .04, .10, 10, 0, 0))), (1.0, {})], 1.0, home=HOME)


def howling():
    """The nose goes to the ground as if to fetch the voice from there; then the head flies up with it. While it holds the note the haunches sink, until it nearly sits, and the head sways; the voice breaks, and it stands up again."""
    e = paw.CALL; sky = dict(chest=(-7, 0, 0), neck=(-56, 0, 0), neck2=(-14, 0, 0), head=(6, 0, 0), ears=(56, 56), mane=(14, 0))
    keys = [(.22, dict(at=(0, -.12, .04), hips=(5, 0, 0), spine=(4, 0), chest=(8, 0, 0), neck=(54, 0), neck2=(12, 0), head=(-16, 0, 0), jaw=(2,), ears=(30, 30), mane=(-18, 0))), (.38, dict(at=(0, -.08, -.02), hips=(1, 0, 0), spine=(2, 0), chest=(2, 0, 0), neck=(30, 14), neck2=(24, 6), head=(-20, 0, 10), jaw=(3,))), (e, sky | dict(at=(0, -.04, -.02), hips=(-6, 0, 0), jaw=(16,), tail=(20, 0))), (.92, sky | dict(at=(.01, -.20, -.05), hips=(-14, 0, 2), spine=(-2, 0), neck=(-60, 4), jaw=(28,))),
            (1.30, sky | dict(at=(.02, -.35, -.10), hips=(-25, 0, 3), spine=(-2, 0), neck=(-54, 9), neck2=(-16, 5), head=(4, 4, 6), jaw=(24,), tail=(52, 6))), (1.62, sky | dict(at=(.0, -.39, -.11), hips=(-28, 0, 0), neck=(-60, -6), neck2=(-16, -5), head=(2, -4, -6), jaw=(29,), tail=(58, -8))), (1.86, sky | dict(at=(-.01, -.38, -.11), hips=(-27, 0, -1), neck=(-50, -4), neck2=(-10, 0), head=(4, 0, -2), jaw=(16,))), (1.94, dict(neck=(-56, -3), jaw=(24,))), (2.08, dict(at=(0, -.30, -.08), hips=(-20, 0, 0), chest=(0, 0, 0), neck=(-20, 0), neck2=(4, 0), head=(-8, 0, 0), jaw=(8,), ears=(30, 30))), (2.32, dict(at=(0, -.12, -.01), hips=(-3, 0, 0), chest=(3, 0, 0), neck=(26, 0), neck2=(8, 0), jaw=(4,))), (2.6, {})]
    steps = [('RF', .40, .52, .02, .02, .05), ('RF', 2.26, 2.42, .02, -.06, .05)]
    return prowl.play(prowl.pinned(style, keys, e, 'Head', on(.276, -.100, 0.), CRY, HOME, steps=steps), 2.6, steps, [('head', (1.6, 0, 0), 6, .74, 1.9), ('jaw', (2.,), 6, .74, 1.9)], HOME)


def devouring():
    """In haste, for the others come too: three jerks backwards with stiff forelegs, the piece comes off, it goes down whole with the head thrown back; then the side of the jaw on the bone; and one look over the shoulder."""
    stand = dict(LF=(.04, 0, .17, 0, 0, -10), RF=(.04, 0, .08, 0, 0, -4), LH=(.05, 0, -.12, 0, 0, 0), RH=(.05, 0, .04, 0, 0, 0), ears=(26, 26), mane=(-14, 0)); low_ = stand | dict(at=(0, -.17, .05), hips=(9, 0, 0), spine=(3, 0), chest=(10, 0, 0), neck=(46, 0), neck2=(8, 0), head=(-16, 0, 0), jaw=(14,), tail=(30, 0), tail2=(4, 0)); pull = lambda q: stand | dict(at=(0, -.17 - .02 * q, .06 - .11 * q), hips=(9 - 7 * q, 0, 0), spine=(3 + 11 * q, 0), chest=(10 - 4 * q, 0, 0), neck=(46 - 9 * q, 0), neck2=(8 + 10 * q, 0), head=(-16 + 3 * q, 0, 0), jaw=(2,), tail=(30 + 14 * q, 0), ears=(26 + 26 * q, 26 + 26 * q)); high = stand | dict(at=(0, -.07, -.04), hips=(-3, 0, 0), spine=(0, 0), chest=(-6, 0, 0), neck=(-26, 0), neck2=(-8, 0), head=(-14, 0, 0), jaw=(26,), tail=(18, 0), ears=(40, 40))
    gnaw = [(2.10 + .11 * n, dict(jaw=((20, 5)[n % 2],), head=(-10, 6 + (0, 5)[n % 2], 34 - (0, 7)[n % 2]))) for n in range(10)]
    keys = [(0, low_), (.10, low_ | dict(jaw=(2,), neck=(47, 0))), (.34, pull(.55)), (.42, pull(.30)), (.54, pull(.80)), (.62, pull(.50)), (.76, pull(1.)), (.84, stand | dict(at=(0, -.06, -.08), hips=(-5, 0, 0), spine=(4, 0), chest=(-2, 0, 0), neck=(4, 8), neck2=(0, 0), head=(-20, 0, 12), jaw=(3,))), (1.00, high), (1.10, high | dict(neck=(-12, 0), head=(-20, 0, 0), jaw=(5,))), (1.20, high | dict(neck=(-34, 0), jaw=(30,), at=(0, -.055, -.035))), (1.32, high | dict(neck=(-10, 0), head=(-22, 0, 0), jaw=(3,))), (1.60, stand | dict(at=(0, -.10, .0), hips=(3, 0, 0), neck=(20, 0), neck2=(8, 0), jaw=(4,))),
            (2.0, low_ | dict(at=(.03, -.17, .02), chest=(9, -5, 8), neck=(46, -10), head=(-10, 6, 34), jaw=(18,)))] + gnaw + [(3.24, low_ | dict(at=(.03, -.17, .02), chest=(9, -5, 8), neck=(44, -8), head=(-12, 6, 20), jaw=(3,))), (3.38, stand | dict(at=(-.02, -.10, -.03), hips=(2, 6, 0), spine=(2, 12), chest=(2, 14, 0), neck=(26, 28, 0), neck2=(4, 24), head=(-30, 20, 4), jaw=(8,), ears=(-10, 14), tail=(12, -8))), (3.96, stand | dict(at=(-.02, -.10, -.03), hips=(2, 6, 0), spine=(2, 12), chest=(2, 14, 0), neck=(27, 30, 0), neck2=(4, 25), head=(-31, 20, 3), jaw=(12,), ears=(-10, 20), tail=(12, 8))), (4.4, low_)]
    return prowl.play(keys, 4.4, loop=True)


def threatening():
    """Low in front and high behind, every hair up. One forepaw hangs in the air and does not come down; then it snaps at nothing, one clap, and is back in the same place."""
    base = dict(at=(0, -.12, -.07), hips=(9, 0, 0), spine=(-3, 0), chest=(-3, 0, 0), neck=(33, 0), neck2=(8, 0), head=(-36, 0, 0), jaw=(13,), mane=(-32, 0), tail=(-12, 0), tail2=(-8, 0), ears=(54, 54), LF=(.06, 0, .10, 0, 0, -10), RF=(.05, 0, .02, 0, 0, 0), LH=(.05, 0, -.08, 0, 0, 0), RH=(.05, 0, .05, 0, 0, 0)); paw_ = (.03, .15, .13, 40, 46, -10)
    keys = [(0, base), (.24, base | dict(at=(.035, -.13, -.06), chest=(-3, 0, 4), head=(-36, -4, 5), RF=(.05, .004, .02, 14, 0, 0))), (.44, base | dict(at=(.04, -.13, -.05), chest=(-4, 0, 5), neck=(35, 5), head=(-37, -5, 7), RF=paw_)), (1.24, base | dict(at=(.04, -.145, -.075), chest=(-2, 0, 5), neck=(37, 6), head=(-39, -6, 8), RF=(.03, .13, .12, 36, 44, -10), jaw=(16,))), (1.36, base | dict(at=(.03, -.17, -.15), hips=(6, 0, 0), spine=(8, 0), neck=(20, 5), neck2=(20, 0), jaw=(30,), RF=paw_)), (1.46, base | dict(at=(.0, -.08, .13), hips=(4, 0, 0), spine=(-8, 0), neck=(14, 0), neck2=(-4, 0), head=(-16, 0, -8), jaw=(48,), RF=(.04, 0, .22, 0, 0, -16))),
            (1.52, dict(jaw=(0,), at=(0, -.09, .12), RF=(.04, 0, .22, 0, 0, -14))), (1.66, base | dict(at=(0, -.14, -.02), jaw=(6,), neck=(28, 0), RF=(.04, .0, .22, 6, 0, 0))), (1.80, dict(RF=(.05, .07, .12, 24, 30, 0))), (1.92, base | dict(at=(-.02, -.12, -.09), head=(-36, 4, -5))), (2.40, base | dict(at=(-.03, -.135, -.07), chest=(-3, 0, -4), head=(-38, 5, -7), jaw=(17,))), (3.0, base)]
    return prowl.play(keys, 3.0, (), [('head', (0, 0, 1.6), 13, .4, 1.3), ('mane', (2.5, 0), 9, .3, 1.3), ('head', (0, 0, 1.6), 13, 1.8, 2.9)], loop=True)


LYING = None


def perishing():
    """The hind legs die first. It sits down on them, looks round at its flank, hauls itself up on the forelegs once more; they slide away in front, the chin comes down, and it tips on its side. A hind leg still runs."""
    keys = [(.07, dict(at=(.01, -.05, -.05), hips=(-7, 0, 3), spine=(6, 0), chest=(-6, 0, 0), neck=(-14, 6), neck2=(-4, 0), head=(-18, 0, 12), jaw=(42,), ears=(56, 56), mane=(16, 0))), (.24, dict(at=(.05, -.15, -.10), hips=(-13, 0, 9), spine=(9, 0), chest=(2, 0, 3), neck=(26, 0), neck2=(10, 0), head=(-22, 0, 0), jaw=(16,), LF=(.05, 0, .05, 0, 0, 0))), (.42, dict(at=(.07, -.41, -.13), hips=(-27, 0, 12), spine=(12, 0), chest=(4, 0, 2), neck=(34, 0), jaw=(8,), tail=(66, 6), LF=(.05, 0, .05, 0, 0, 0))), (.50, dict(at=(.07, -.38, -.13), hips=(-25, 0, 11))),
            (.76, dict(at=(.07, -.41, -.12), hips=(-26, 4, 11), spine=(8, 10), chest=(2, 14, 0), neck=(14, 30), neck2=(2, 26), head=(-24, 20, 6), jaw=(12,))), (.94, dict(at=(.05, -.38, -.10), hips=(-24, 2, 9), spine=(8, 4), chest=(2, 5, 0), neck=(30, 8), neck2=(8, 6), head=(-24, 4, 0), jaw=(6,), RF=(.05, 0, .10, 0, 0, -8))), (1.14, dict(at=(.02, -.22, .0), hips=(-13, 0, 4), spine=(0, 0), chest=(-4, 0, 0), neck=(6, 0), neck2=(4, 0), head=(-20, 0, 0), jaw=(20,), LF=(.05, 0, .05, 0, 0, 0), RF=(.05, 0, .10, 0, 0, 0))), (1.26, dict(at=(.03, -.24, .02), hips=(-13, 0, 6), jaw=(10,))),
            (1.48, dict(at=(.05, -.44, .05), hips=(-9, 0, 13), spine=(4, 0), chest=(6, 0, 4), neck=(26, 0), neck2=(2, 0), head=(-20, 0, -4), jaw=(12,), tail=(58, 0), LF=(.10, 0, .34, 0, 0, -24), RF=(.08, 0, .38, 0, 0, -24))), (1.62, dict(at=(.05, -.47, .05), hips=(-8, 0, 16), chest=(4, 0, 6), neck=(22, 0), neck2=(0, 0), head=(-14, 0, -6), jaw=(3,), LF=(.10, 0, .34, 0, 0, -24), RF=(.08, 0, .38, 0, 0, -24)))]
    fall = prowl.play(keys, 9., [('LH', .16, .30, .09, .14, .05), ('RH', .20, .36, .10, .20, .05)], home=HOME)

    def fn(s, t, T):
        if t < 1.56: return fall(s, t, T)
        w = K(t, (1.56, 0), (1.70, .16), (1.94, 1.03), (2.04, .98), (2.14, 1), (T, 1)); p = prowl.between(fall(s, 1.56, T), LYING, min(1., w)); p.floor = 1 - (1 - smooth((t - 1.80) / .16)) ** (1 / 12)
        g = min(1., 1.5 * bump(t, 1.56, 1.96))   # the legs fold while the trunk rolls over them, or they would swing through the ground
        for leg in p.limp:
            share, v = p.limp[leg]; v = list(v); i, m = (1, 1) if leg[1] == 'F' else (0, -1)
            for n, d in enumerate((50, -90, 50), i): v[n] = (v[n][0] + m * d * g, *v[n][1:]) if isinstance(v[n], tuple) else v[n] + m * d * g
            p.limp[leg] = (share, v)
        if w > 1: p.add(Hips=(0, 0, -90 * (w - 1)))
        nod = bump(t, 1.96, 2.40); run_ = bump(t, 2.02, 2.62) * sin(tau * 3.4 * (t - 2.02)); p.add(Neck=(-9 * nod, 0), Head=(-6 * nod, 0), Jaw=(12 * nod, 0), Tail=(0, 14 * bump(t, 1.98, 2.5)))
        for leg, m in (('RH', 1.), ('LH', .5)):
            if leg in p.limp: share, v = p.limp[leg]; v = list(v); v[0] = (v[0][0] - 20 * m * run_, *v[0][1:]); v[1] = (v[1][0] + 26 * m * run_, *v[1][1:]) if isinstance(v[1], tuple) else v[1] + 26 * m * run_; p.limp[leg] = (share, v)
        return p
    return fn


def reviving():
    """The head comes up first and falls back. It rolls on its breast, puts the forelegs up and sits like a dog; then the rump, and it shakes itself from the shoulders to the tail."""
    lie = {'LF~': (1., 4, 10, 0, 5, -96, 4, 82), 'RF~': (1., 4, 10, 0, 5, -96, 4, 82), 'LH~': (1., 0, -44, 0, 10, 88, -112, 68), 'RH~': (1., 0, -44, 0, 10, 88, -112, 68)}; off = lambda k: (0., *lie[k][1:])
    keys = [(.40, dict(at=(0, -.47, .0), hips=(-6, 0, 6), spine=(4, 0), chest=(0, 0, 0), neck=(-4, 0), neck2=(8, 0), head=(-12, 0, 0), jaw=(12,), ears=(40, 40), tail=(50, 0), LH=(.09, 0, .16, 0, 0, 0), RH=(.10, 0, .20, 0, 0, 0), LF=(.05, .002, .16, 0, 0, 0), RF=(.05, .002, .12, 0, 0, 0)) | lie), (.74, dict(at=(0, -.47, .02), hips=(-6, 0, 4), neck=(8, 0), head=(-16, 0, 0), jaw=(8,)) | lie), (.86, dict(at=(0, -.42, -.04), hips=(-14, 0, 3), spine=(6, 0), chest=(-4, 0, 0), neck=(16, 0), LF=(.05, .06, .16, 20, 30, 0)) | {'LF~': off('LF~'), 'RF~': lie['RF~'], 'LH~': off('LH~'), 'RH~': off('RH~')}), (.98, dict(LF=(.05, 0, .16, 0, 0, 0), RF=(.05, .06, .12, 20, 30, 0)) | {'RF~': off('RF~')}),
            (1.08, dict(at=(0, -.38, -.10), hips=(-27, 0, 0), spine=(8, 0), chest=(0, 0, 0), neck=(20, 0), neck2=(8, 0), head=(-26, 0, 0), jaw=(6,), ears=(20, 20), tail=(66, 0), RF=(.05, 0, .12, 0, 0, 0))), (1.18, dict(at=(0, -.39, -.10), hips=(-27, 0, 0))), (1.38, dict(at=(0, -.05, .06), hips=(5, 0, 0), spine=(2, 0), chest=(5, 0, 0), neck=(36, 0), tail=(4, 0))), (1.50, dict(at=(0, -.09, .02), hips=(4, 0, 0), spine=(0, 0), chest=(5, 0, 0), neck=(42, 0), neck2=(8, 0), head=(-26, 0, 0), ears=(20, 20), LF=(.05, 0, .16, 0, 0, 0), RF=(.05, 0, .12, 0, 0, 0))), (1.86, dict(at=(0, -.08, .0), hips=(3, 0, 0), neck=(36, 0))), (2.2, {})]
    up = prowl.play(keys, 2.2, [('LH', 1.24, 1.38, .05, -.05, .05), ('RH', 1.32, 1.46, .05, .04, .05), ('LF', 1.88, 2.0, .02, .05, .04), ('RF', 1.96, 2.10, .02, -.06, .04), ('LH', 2.02, 2.14, .03, -.09, .03)], [('head', (0, 9, 30), 7, 1.40, 1.86), ('neck', (0, 8, 10), 7, 1.42, 1.88), ('chest', (0, 0, 9), 7, 1.46, 1.92), ('hips', (0, 0, 8), 7, 1.54, 2.0), ('tail', (0, 26), 7, 1.60, 2.10), ('tail2', (0, 30), 7, 1.62, 2.14), ('ears', (30, -30), 7, 1.40, 1.86), ('mane', (0, 0, 12), 7, 1.44, 1.9)], HOME)

    def fn(s, t, T):
        w = K(t, (0, 0), (.16, 0), (.30, .16), (.36, .10), (.44, .22), (.60, .90), (.70, 1), (T, 1)); p = prowl.between(LYING, up(s, max(t, .40), T), w); p.floor = 1 - smooth((t - .60) / .20) ** (1 / 1.) if t < .80 else 0.
        nod = bump(t, .02, .30); p.add(Neck=(-16 * nod, 0), Head=(-8 * nod, 0)); return p
    return fn


def table(s):
    global LYING
    out = paw.wolves(s); air = lambda fn, n: dict(air=paw.aloft(fn, s, n)); down = lambda q: (.035 * q, dict(Neck=(0, -16 * q), Neck2=(0, -16 * q))); end = eased(paw.falling, .3, 1e-9, raised=lambda u: down(K(u, (0, 0), (.3, .3), (.7, 1), (1, 1))))
    out |= {'Standing': (standing, 151, True, {}), 'Walking': (stalking, s.walk[1] + 1, True, paw.pace(s, s.walk)), 'Running': (running, s.run[1] + 1, True, paw.pace(s, s.run)), 'Striking': (biting, 34, False, dict(hits=[SNAP], by='Mouth')), 'Pounce': (pouncing, 49, False, air(pouncing, 49) | dict(hits=[round(FALL, 4)], by='Mouth')),
            'Lunge': (grabbing, 46, False, dict(hits=[GRAB], by='Mouth')), 'Roll': (tearing, 20, True, {}), 'Casting': (growling, 61, True, {}), 'Hurt': (hurt, 16, False, {}), 'Falling': (end, 37, False, {}), 'Rising': (eased(paw.rising, 1e-9, .3, raised=lambda u: down(K(u, (0, 1), (.4, .8), (.9, 0), (1, 0)))), 49, False, {}), 'Howl': (eased(paw.howling, stay=True), 79, False, dict(hits=[paw.CALL], by='Mouth'))}
    meal = lambda u: (.05, dict(Neck=(-9, 0), Neck2=(-5, 0))); out['Eating'] = (eased(paw.eating, -1, -1, raised=meal), 121, True, {}); leap = eased(paw.leaping, stay=True); out['Leaping'] = (leap, 31, False, air(leap, 31))
    LYING = end(s, 1.2, 1.2); LYING.floor = 1.
    return out | dict(Running=hunting(), Leaping=(bounding(), 31, False, dict(air=[.3667, .5667])), Howl=(howling(), 79, False, dict(hits=[paw.CALL], by='Mouth')), Eating=(devouring(), 133, True, {}), Casting=(threatening(), 91, True, {}), Falling=(perishing(), 82, False, {}), Rising=(reviving(), 67, False, {}))


rig = Rig(J, paw.legs(FRONT, HIND)); rig.steady = True
style = paw.Style(size=.872, rig=rig, step=(-.0262, -.0154), long=.80, flop=(18, 9), walk=(1.30, 24, .58, .125), run=(4.32, 12, .1554, .1877), rock=(8.0, .46), bob=(.050, .72), bend=18, blade=(17, 18), lift=.30)
anchors = {'Cast.L': ('Head', on(.238, -.060, .058)), 'Cast.R': ('Head', on(.238, -.060, -.058)), 'Mouth': ('Head', on(.276, -.100, 0.)), 'Back': ('Spine', (0, .850, -.02)), 'HeadTop': ('Head', (0, 1.22, .70))}
finish.build(HERE, 'wolf', m, rig, table, style, anchors, dict(height=1.02, shoulder=.86, radius=.30, mass=45), held=('Cheeks', 'Teeth', 'Lids', 'Nose', 'Tail', 'Tongue', 'Brows', 'Hackles', 'Ruff'))
