"""Outline and symbol of the breath page, in picture pixels as in pages.py."""
import math, random
from symbols import spline

def outline(seed=17):
    """Torn sheet of the family's size: long uneven edges, a deep tear at the right and a lost corner."""
    g = random.Random(seed); K = [(66, 28), (120, 20), (176, 33), (232, 22), (292, 27), (326, 48), (334, 100), (326, 148), (300, 164), (330, 176), (339, 226), (331, 280), (340, 330), (318, 352), (262, 362), (236, 344), (214, 361), (150, 354), (96, 364), (58, 344), (46, 292), (54, 236), (43, 180), (52, 120), (44, 70)]
    P = []
    for i, a in enumerate(K):
        b = K[(i + 1) % len(K)]; d = math.dist(a, b); P.append(a); n = 2 if d > 45 else 1
        for k in range(1, n + 1):
            t = k / (n + 1); s = g.uniform(-4.5, 4.5); P.append((a[0] + (b[0] - a[0]) * t - (b[1] - a[1]) / d * s, a[1] + (b[1] - a[1]) * t + (b[0] - a[0]) / d * s))
    return P

def edge(K): return [p[:2] for p in spline([(x, z, 0) for x, z in K], 3)]
# one flame: it leaves a mouth at the left, swells and tears into four tongues at the right
FLAME = [edge(k)[:-1] for k in (
    [(66, 200), (104, 180), (140, 142), (178, 116), (222, 104)], [(222, 104), (206, 126), (206, 148)], [(206, 148), (238, 138), (272, 118), (300, 114)],
    [(300, 114), (276, 146), (256, 174)], [(256, 174), (284, 184), (316, 180)], [(316, 180), (290, 210), (246, 220)],
    [(246, 220), (262, 242), (288, 254)], [(288, 254), (240, 268), (190, 258)], [(190, 258), (136, 238), (98, 212), (66, 200)])]
BREATH = {
    'Symbol breath': [p for k in FLAME for p in k],
    'Symbol ember': [(300, 222), (311, 212), (320, 224), (310, 237)],
    'Symbol spark': [(262, 88), (271, 80), (279, 90), (270, 101)]}
HEART = [p for k in ([(112, 199), (152, 180), (196, 182)], [(196, 182), (224, 190), (238, 196)], [(238, 196), (200, 208), (158, 212), (112, 199)]) for p in edge(k)[:-1]]
