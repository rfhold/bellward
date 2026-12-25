"""Curves for clips."""
from math import pi, sin

import numpy as np


def smooth(x): x = min(1, max(0, x)); return x * x * (3 - 2 * x)


def bump(x, a, b):
    """0 at a and b, 1 between, soft at both ends."""
    return 0. if x <= a or x >= b else sin(pi * (x - a) / (b - a)) ** 2


def K(x, *keys):
    """Smooth curve through (place, value) keys that never overshoots a key; flat at both ends."""
    X = [k[0] for k in keys]; Y = [float(k[1]) for k in keys]
    if x <= X[0]: return Y[0]
    if x >= X[-1]: return Y[-1]
    h = np.diff(X); d = np.diff(Y) / h; m = [0.]
    for i in range(1, len(X) - 1):
        a, b = d[i - 1], d[i]; u, v = 2 * h[i] + h[i - 1], h[i] + 2 * h[i - 1]
        m.append(0. if a * b <= 0 else (u + v) / (u / a + v / b))
    m.append(0.); i = int(np.searchsorted(X, x, 'right')) - 1; t = (x - X[i]) / h[i]
    return Y[i] * (1 + 2 * t) * (1 - t) ** 2 + m[i] * h[i] * t * (1 - t) ** 2 + Y[i + 1] * t * t * (3 - 2 * t) + m[i + 1] * h[i] * t * t * (t - 1)


def feet_cycle(ph, stride, duty, lift, heel, back, reach=0., land=-6):
    """Toe of one foot, ph counted from landing. On the ground it goes back by stride per cycle.
    heel: pitch when it leaves, back: largest pitch in the air, land: pitch just before landing."""
    half = stride * duty / 2
    if ph <= duty: return dict(z=reach + half - stride * ph, y=0., pitch=heel * smooth((ph / duty - .74) / .26), swing=0.)
    s = (ph - duty) / (1 - duty); m = -stride * (1 - duty)
    z = -half * (1 + 2 * s) * (1 - s) ** 2 + m * s * (1 - s) ** 2 + half * s * s * (3 - 2 * s) + m * s * s * (s - 1)
    return dict(z=reach + z, y=lift * sin(pi * s ** .85) ** 1.25, pitch=K(s, (0, heel), (.28, back), (.86, land), (1, 0)), swing=sin(pi * min(1, s / .86)) ** 1.5)
