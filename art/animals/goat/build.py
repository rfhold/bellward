"""Farm goat. blender -b -t 1 --factory-startup --python-exit-code 1 -P build.py
Lean and bony: sharp hips, hollow flanks over a hanging belly, thin upright neck, long beard, short horns swept back, cocked tail, coat in patches of brown, white and black."""
import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent
sys.dont_write_bytecode = True; sys.path.insert(0, str(HERE.parent / '_kit'))
import numpy as np

import four
import horned
from rig import Rig
from shape import Model, color, mix, oval, ring

WHITE, DUSTY, BROWN, RUST, BLACK, SOCK = color(192, 178, 154), color(160, 145, 122), color(112, 78, 54), color(130, 92, 63), color(54, 45, 41), color(66, 54, 47)
NOSE, HOOF, EYE, HORN, GROOVE, TIP, INNER = color(62, 50, 46), color(46, 40, 37), color(22, 16, 14), color(116, 101, 82), color(92, 79, 64), color(68, 58, 50), color(158, 124, 104)

on = horned.Skull(.412, .915, 44, .92)
J = {'Hips': (None, (0, .560, -.245)), 'Spine': ('Hips', (0, .572, -.095)), 'Chest': ('Spine', (0, .572, .065)), 'Neck': ('Chest', (0, .588, .245)), 'Neck2': ('Neck', (0, .712, .335)),
     'Head': ('Neck2', on(.020, -.055, 0.)), 'Jaw': ('Head', on(.075, -.075, 0.)), 'Tail': ('Hips', (0, .655, -.380))}
for s, m in (('.L', 1), ('.R', -1)):
    J |= {'Ear' + s: ('Head', on(.030, -.020, m * .052)),
          'Shoulder' + s: ('Chest', (m * .068, .615, .183)), 'Upper' + s: ('Shoulder' + s, (m * .093, .475, .293)), 'Fore' + s: ('Upper' + s, (m * .090, .382, .198)),
          'Cannon' + s: ('Fore' + s, (m * .083, .222, .220)), 'ForeFoot' + s: ('Cannon' + s, (m * .082, .072, .213)),
          'Thigh' + s: ('Hips', (m * .066, .545, -.268)), 'Shin' + s: ('Thigh' + s, (m * .099, .405, -.183)), 'Hock' + s: ('Shin' + s, (m * .082, .257, -.347)), 'Foot' + s: ('Hock' + s, (m * .082, .075, -.318))}
FRONT, HIND = (.082, .263), (.082, -.266)

m = Model(42)
flat = lambda rgb, tint=0: lambda c, n, i: (rgb, tint)

CROUP = ((0, 0), (.004, .16), (.12, .66), (.30, .96), (.52, .90), (.78, .66), (.96, .32), (1, 0))
BARREL = ((0, 0), (.006, .13), (.11, .52), (.36, .84), (.64, 1), (.85, .84), (.97, .42), (1, 0))
GIRTH = ((0, 0), (.006, .16), (.09, .54), (.32, .90), (.54, 1), (.76, .72), (.94, .34), (1, 0))
NECK = ((0, 0), (.03, .40), (.14, .72), (.34, .95), (.56, 1), (.78, .84), (.94, .48), (1, 0))
trunk = [((-.395, .605), (-.380, .490), .038, CROUP), ((-.352, .664), (-.355, .430), .092, CROUP), ((-.262, .706), (-.265, .395), .120, CROUP), ((-.165, .686), (-.165, .345), .112, BARREL), ((-.035, .674), (-.035, .292), .142, BARREL), ((.072, .684), (.080, .300), .138, BARREL),
         ((.155, .712), (.188, .322), .116, GIRTH), ((.215, .720), (.292, .385), .100, GIRTH), ((.255, .762), (.374, .490), .083, NECK), ((.300, .826), (.418, .622), .068, NECK), ((.345, .886), (.446, .728), .058, NECK), ((.386, .914), (.462, .802), .048, NECK)]
# corners slid along the flank, so that the edges of the patches run round: (ring, corner), left ones first
SLIDE = {(5, 2): -.035, (5, 3): .010, (5, 4): .018, (5, 5): -.025, (3, 2): .028, (3, 3): .006, (4, 12): .026, (4, 11): .014, (4, 10): -.030}
rows = []
for i, (a, b, w, out) in enumerate(trunk):
    r = ring(a, b, w, out); n = len(r)
    for k in range(n):
        j = min(k, n - k)
        if i == 2 and j == 2: r[k] += [0, .012, 0]; r[k, 0] *= 1.10  # hip bones
        if i == 3 and j in (2, 3): r[k, 0] *= .80  # hollow flank
        r[k, 2] += SLIDE.get((i, k), 0)
        if 0 < j < n // 2: r[k] += m.rng.uniform(-.005, .005, 3)
    rows.append(r)

# One letter a facet of four corners, from the back down to the belly; columns run from the rump to the head.
LEFT = ('BBKKBBBKKKK', 'BBKKBBBKKKK', 'BBBWWBBBBBB', 'BBBWWBBBBBB', 'BBBWWBBBBBB', 'DDDDDSSSSSS', 'DDDDDSSSSSS')
RIGHT = ('BBKKBBBKKKK', 'BBKKBBBKKKK', 'WWKKBBBBBBB', 'WWKKBBBBBBB', 'WWWWBBBBBBB', 'DDDDDSSSSSS', 'DDDDDSSSSSS')
TONE = dict(B=BROWN, S=BROWN * .92, K=BLACK, W=WHITE, D=DUSTY)
turn = iter(range(10 ** 6))


def coat(c, n, i):
    k = next(turn); body = 28 * (len(rows) - 1)  # shell paints two triangles a facet, ring by ring, then the fans of the two caps
    j = (k // 2 if k < body else k - body) % 14
    return TONE[LEFT[j][i] if j < 7 else RIGHT[13 - j][i]], 1


m.shell('Body', rows, [{'Hips': 1}, {'Hips': 1}, {'Hips': 1}, mix('Hips', 'Spine', .25), mix('Spine', 'Chest', .25), mix('Spine', 'Chest', .8), {'Chest': 1}, mix('Chest', 'Neck', .35), {'Neck': .85, 'Neck2': .15}, mix('Neck', 'Neck2', .6), mix('Neck2', 'Head', .25), mix('Neck2', 'Head', .75)], coat, caps=(.008, .004))

SKULL = ((0, 0), (0, .55), (.22, 1), (.55, .92), (.86, .62), (1, .28), (1, 0))
skull = [((-.022, -.030), (.028, -.112), .040), ((.022, .010), (.062, -.134), .059), ((.070, .020), (.098, -.132), .066), ((.125, .008), (.145, -.108), .054), ((.190, -.012), (.195, -.080), .038), ((.248, -.020), (.248, -.066), .033), ((.288, -.026), (.285, -.064), .031), ((.310, -.042), (.303, -.062), .019)]


def face(c, n, i):
    if i == 6 or i == 5 and n[2] > .55: return NOSE, 0
    if on.up(n) > .62 and 1 < i < 6 or i == 5: return WHITE * .95, 1  # blaze and pale muzzle
    if on.up(n) < -.6: return BROWN * .85, 1
    return (BROWN if i < 3 else RUST), 1


m.shell('Head', on.rings(skull, SKULL), {'Head': 1}, face, rough=.0015, caps=(0, .004))
JAW = ((0, 0), (0, .9), (.55, 1), (1, .5), (1, 0))
m.shell('Jaw', on.rings([((.100, -.075), (.108, -.134), .038), ((.168, -.064), (.174, -.110), .033), ((.232, -.054), (.234, -.092), .027), ((.275, -.054), (.273, -.086), .024), ((.297, -.056), (.292, -.076), .015)], JAW), {'Jaw': 1}, lambda c, n, i: (BROWN * .9 if i < 1 else DUSTY, 1), rough=.001)
beard = [((.160, -.090), (.262, -.076), .019), ((.182, -.150), (.270, -.130), .025), ((.214, -.225), (.284, -.205), .018)]
m.shell('Beard', [[on(*a, w * .5), on((a[0] + b[0]) / 2, (a[1] + b[1]) / 2, w), on(*b, w * .5), on(*b, -w * .5), on((a[0] + b[0]) / 2, (a[1] + b[1]) / 2, -w), on(*a, -w * .5)] for a, b, w in beard] + [[on(.290, -.300, 0)]], {'Jaw': 1}, flat(DUSTY * 1.06, 1), rough=.002)
four.patch(m, 'Head', on, [(.126, -.036), (.112, -.047), (.092, -.044), (.080, -.028), (.094, -.015), (.114, -.020)], (.002, .005), EYE, 0, 'Eyes')
four.patch(m, 'Head', on, [(.291, -.041), (.279, -.047), (.269, -.039), (.279, -.031)], (.002, .002), NOSE * .5, 0, 'Nostrils')
horned.ear(m, on(.026, -.024, .046), (.90, -.10, -.20), .030, .150, .014, BROWN * .95, INNER)

line = [(.026, .880, .424), (.034, .960, .428), (.048, 1.030, .392), (.068, 1.075, .322), (.090, 1.082, .245)]
horned.horn(m, line, (.029, .028, .025, .020, .011), 10, lambda c, n, i: ((TIP if i >= 7 else HORN if i % 2 == 0 else GROOVE), 0), flat=.76, knobs=.16, smooth_tip=.3)

m.shell('Tail', [oval(0, .652, -.366, .024, .022, 5), oval(0, .694, -.408, .030, .018, 5), oval(0, .738, -.420, .024, .014, 5), np.array([[0, .790, -.402]])], [mix('Hips', 'Tail', .5)] + [{'Tail': 1}] * 3, lambda c, n, i: (WHITE if n[2] < 0 else BLACK, 1), rough=.002)


def leg(c, n, i):
    if i > 4: return SOCK, 1
    if c[2] < 0 and c[0] < 0: return (WHITE if i < 2 else DUSTY), 1  # the right hind leg is white
    return BROWN * (1 if i < 3 else .85), 1


fore = [(.054, .625, .178, .019, .035), (.086, .555, .204, .034, .070, 6, 8), (.101, .474, .238, .040, .072, 6, 4), (.095, .402, .218, .034, .055), (.087, .324, .209, .026, .034), (.083, .253, .218, .020, .024), (.082, .222, .223, .024, .028),
        (.082, .187, .218, .017, .020), (.082, .113, .214, .016, .019), (.082, .072, .214, .022, .025), (.082, .027, .235, .015, .017)]
hind = [(.039, .625, -.268, .019, .037), (.078, .553, -.276, .038, .088, 6, 10), (.097, .471, -.261, .046, .100, 6, 8), (.094, .402, -.253, .038, .078, 6, 6), (.088, .339, -.290, .028, .049, 6, 14), (.083, .290, -.329, .021, .031, 6, 22), (.082, .254, -.347, .024, .030, 6, 10),
        (.082, .214, -.340, .018, .021), (.082, .117, -.323, .017, .019), (.082, .075, -.318, .022, .025), (.082, .027, -.296, .015, .017)]
horned.limbs(m, fore, hind, leg)
four.hooves(m, FRONT, HIND, .025, .068, .052, flat(HOOF))

rig = Rig(J, four.legs(FRONT, HIND))
style = horned.Style(size=.70, rig=rig, walk=(1.04, 28, 17 / 28, .11), run=(2.45, 14, 4 / 14, .20), calm=.85, drop=(.045, .055), graze=(20, 70, 42, -72), dead=((0, 2, 0), (0, 2, 0), (0, 0, 26)), lift=.28, ear=1.1, rear=14, hit=.50, rise=.8, still=horned.nosing)
anchors = {'Cast.L': ('Head', (.090, 1.075, .250)), 'Cast.R': ('Head', (-.090, 1.075, .250)), 'Mouth': ('Head', on(.297, -.066, 0.)), 'Back': ('Spine', (0, .680, -.07)), 'HeadTop': ('Head', (0, 1.095, .330)), 'Brow': ('Head', (0, .985, .458))}
horned.build(HERE, 'goat', m, rig, lambda s: horned.clips(s) | {'Hop': horned.bound(s)}, style, anchors, dict(height=1.09, shoulder=.70, radius=.25, mass=50), held=('Beard', 'Nostrils', 'Tail'))
