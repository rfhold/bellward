"""Wings and tails out of few wide feathers with blunt ends. From high above a row of narrow pointed quills is only a saw."""
import numpy as np


def vane(m, part, place, root, tip, wide, layer, weights, paint, thick=.0010, at=.62, narrow=.55, mirror=True, end=.62, slant=.16):
    """As bird.quill, with a broad end cut aslant. end: its width; slant: how much further the inner corner reaches, in widths."""
    a, b = np.array(root, float), np.array(tip, float); L = np.linalg.norm(b - a); d = (b - a) / L; n = np.array([-d[1], d[0]]) * wide / 2
    def row(t, k, s=0.): c = a + (b - a) * t; o = d * wide * s; return place([(*(c - n * k - o), layer), (*c, layer + thick), (*(c + n * k + o), layer)], weights)
    m.shell(part, [row(0, narrow), row(at, 1.), row(1 - .30 * wide / L, .5 + .5 * end, slant * .5), row(1, end * .72, slant)], weights, paint, mirror=mirror)


def wing(m, rest, feathers, paint, q=1., layer=-.0011, thick=.0010, end=.62, slant=.16, at=.62):
    """feathers: (root, tip, width, weights), from the body outward; paint(number, band) gives the color, band 0 at the root to 2 at the end."""
    for k, (root, tip, wide, w) in enumerate(feathers): vane(m, 'Plumes', rest, np.array(root) * q, np.array(tip) * q, wide * q, layer * k, w, lambda c, n, i, k=k: (paint(k, i), 1), thick=thick, at=at, end=end, slant=slant)
