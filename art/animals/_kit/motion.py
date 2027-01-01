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


def KK(x, *keys):
    """K for a row of numbers: keys (place, (a, b, ..))."""
    return np.array([K(x, *((p, v[i]) for p, v in keys)) for i in range(len(keys[0][1]))])


def ring_of(x, *keys):
    """KK on a closed round of length 1: keys (place from 0 to 1, row), the last one runs into the first."""
    x %= 1; row = [(p, np.atleast_1d(np.array(v, float))) for p, v in keys]; return KK(x, *[(p - 1, v) for p, v in row], *row, *[(p + 1, v) for p, v in row])


def tread(u, S, spans, lift, high=.85, brief=2, peak=None):
    """One foot over a round of length 1 in which the ground goes back by S. spans: (lands, leaves, place where it lands), in order; between two of them it swings, with the speed of the ground at both ends; the higher brief, the sooner that speed is gone and the less far the foot flies. brief may be a pair, for leaving and landing. peak: the foot shoots up, is highest at that share of the swing and shoots down.
    Returns way ahead, height, share of the swing (None on the ground), number of the span."""
    u %= 1
    for i, (a, b, z) in enumerate(spans):
        for v in (u, u + 1):
            if a <= v <= b + 1e-9: return z - S * (v - a), 0., None, i
    for i, (a, b, z) in enumerate(spans):
        a2, _, z2 = spans[(i + 1) % len(spans)]; a2 += a2 <= b
        for v in (u, u + 1):
            if b < v < a2:
                w = (v - b) / (a2 - b); m = -S * (a2 - b); z0 = z - S * (b - a); h = lift[i] if np.ndim(lift) else lift; off, on = brief if np.ndim(brief) else (brief, brief)
                return z0 * (1 + 2 * w) * (1 - w) ** 2 + m * w * (1 - w) ** off + z2 * w * w * (3 - 2 * w) + m * w ** on * (w - 1), h * (sin(pi * w ** high) ** 1.25 if peak is None else 1 - ((w - peak) / (peak if w < peak else 1 - peak)) ** 2), w, i
    raise ValueError(u)
