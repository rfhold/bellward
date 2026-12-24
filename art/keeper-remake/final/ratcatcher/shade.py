"""Authored soft tones on the head, placed in painting pixels: eyes, lash, lips, nostrils, flush, jaw shadow and freckles."""
import numpy as np

import kit


def step(a, b, x):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def blob(q, x, y, rx, ry):
    return np.exp(-(((q[..., 0] - x) / rx) ** 2) - ((q[..., 1] - y) / ry) ** 2)


def dist(q, line):
    """Pixel distance to a polyline."""
    out = np.full(q.shape[:-1], 1e9)
    for a, b in zip(line, line[1:]):
        d = b - a
        t = np.clip(((q - a) @ d) / (d @ d), 0, 1)
        out = np.minimum(out, np.linalg.norm(q - a - t[..., None] * d, axis=-1))
    return out


# Traced freckles: pixel column, row, radius in cm, strength. Fainter seeded ones fill in between.
FRECKLES = [(490.5, 138.4, .08, .08), (505, 138, .06, .09), (487, 150.6, .07, .10), (498, 143.8, .06, .06), (494.2, 148.8, .05, .05), (489, 185.6, .06, .07), (519, 130, .05, .06), (518.8, 142, .06, .06), (506, 133, .09, .04),
            (504, 194, .05, .06), (493, 168.4, .05, .05), (547, 135.2, .06, .08), (545, 141.4, .05, .10), (552.4, 138.8, .07, .08), (551, 148.6, .06, .07), (466, 130, .06, .06)]
# Forehead freckles measured in the painting: pixel column, row, contrast.
FOREHEAD = [(505.5, 79.5, .055), (537.5, 83.5, .04), (492.5, 71.5, .036), (519.5, 87.5, .035), (485.5, 53.5, .033), (524.5, 76.5, .03), (522.5, 67.5, .03), (530.5, 98.5, .029), (541.5, 76.5, .028), (510.5, 68.5, .028), (470.5, 95.5, .027),
            (522.5, 62.5, .026), (545.5, 94.5, .025), (501.5, 83.5, .023), (469.5, 80.5, .023), (464.5, 65.5, .023), (495.5, 91.5, .022), (476.5, 76.5, .022), (546.5, 70.5, .02), (509.5, 92.5, .02), (491.5, 85.5, .02), (482.5, 95.5, .02),
            (477.5, 87.5, .02), (537.5, 63.5, .019), (519.5, 56.5, .019), (500.5, 75.5, .019), (533.5, 68.5, .018)]
FRECKLES += [(x, y, .06 + .5 * s, .045 + 1.2 * s) for x, y, s in FOREHEAD]
CLUSTERS = [(492, 142, 15, 10, 24), (522, 134, 7, 9, 8), (548, 141, 5, 7, 8), (508, 76, 20, 17, 16), (490, 176, 14, 12, 6)]


class Shade:
    def __init__(self, b):
        self.b = b
        head = np.isin(b.fpart, ["Head", "Eyes"])
        self.alb, self.lit = {}, {}
        for r in np.unique(b.reg[head]):
            q = head & (b.reg == r)
            self.alb[r], self.lit[r] = (b.base * b.tint)[q].mean(0), float(kit.lit(b.nrm[q]).mean())
        px = lambda k: kit.project(b.v[b.at["Head", k]])[:2]
        self.lid = {t: [np.array([px(f"{c}{i}{t}") for i in range(6)]) for c in "ea"] for t in ("", "'")}
        self.spots = self.place()

    def like(self, r, me):
        """Albedo that makes region me look like region r under the painted light."""
        return self.alb[r] * self.lit[r] / self.lit[me]

    def place(self):
        b, rng = self.b, np.random.default_rng(7)
        want = list(FRECKLES)
        for x, y, sx, sy, n in CLUSTERS:
            for _ in range(n):
                u, w = rng.normal(size=2)
                want.append((x + sx * u, y + sy * w, rng.uniform(.03, .065), rng.uniform(.02, .06)))
        f = b.f[(b.fpart == "Head") & np.char.startswith(b.mat, "skin")]
        q = kit.project(b.v)
        out = []
        for x, y, r, a in want:
            A, B, C = (q[f[:, i]] for i in range(3))
            d = (B[:, 0] - A[:, 0]) * (C[:, 1] - A[:, 1]) - (C[:, 0] - A[:, 0]) * (B[:, 1] - A[:, 1])
            d = np.where(d < -1e-6, d, np.nan)  # front faces only
            u = ((x - A[:, 0]) * (C[:, 1] - A[:, 1]) - (C[:, 0] - A[:, 0]) * (y - A[:, 1])) / d
            w = ((B[:, 0] - A[:, 0]) * (y - A[:, 1]) - (x - A[:, 0]) * (B[:, 1] - A[:, 1])) / d
            hit = np.where((u >= 0) & (w >= 0) & (u + w <= 1))[0]
            if len(hit):
                z = A[hit, 2] + u[hit] * (B[hit, 2] - A[hit, 2]) + w[hit] * (C[hit, 2] - A[hit, 2])
                i = hit[np.argmax(z)]; v = b.v[f[i]]
                out.append([*(v[0] + u[i] * (v[1] - v[0]) + w[i] * (v[2] - v[0])), r, a])
        return np.array(out)

    def skin(self, p, q, r, col):
        k = np.zeros(p.shape[:-1])
        near = self.spots[np.linalg.norm(self.spots[:, :3] - p.reshape(-1, 3).mean(0), axis=1) < 9]
        for *c, rad, a in near:
            rad, a = 1.25 * rad, 1.5 * a
            k = k + a * np.clip(1.6 - np.linalg.norm(p - c, axis=-1) / rad, 0, 1)
        col = col * np.stack([1 - 0.45 * k, 1 - k, 1 - 1.15 * k], -1)
        front = p[..., 2] > 6
        # cheeks and nose tip flush warm without getting darker
        w = np.where(p[..., 0] < 0, blob(q, 488, 144, 21, 16), blob(q, 551, 143, 9, 13)) + 0.55 * blob(q, 526, 146, 9, 7)
        w = np.clip(w, 0, 1) * front * (0 if r.startswith(("*", "under", "neck", "hollow")) else 1)
        col = col * (1 + w[..., None] * np.array([0.02, -0.042, -0.045]))
        # hollow under the lower lip fades out downwards
        s = blob(q, 527, 182.2, 9.5, 5.0) * step(179.5, 181, q[..., 1]) * front
        return col * (1 - (0 if "lip" in r and r != "*lipshade" else 1) * s[..., None] * np.array([0.17, 0.20, 0.23]))

    def __call__(self, p, part, r, mat, col):
        if part not in ("Head", "Eyes"):
            return col
        q = kit.project(p)[..., :2]
        x, y = q[..., 0], q[..., 1]
        t = "'" if p[..., 0].mean() > 0 else ""
        if part == "Eyes":
            cx, cy = (545, 116.7) if t else (498.2, 116.8)
            d = np.hypot((x - cx) / 5.2, (y - cy) / 5.0)
            stops = [0, .16, .48, .80, 1.0, 1.16]
            ramp = np.array([(34, 22, 14), (42, 27, 17), (142, 104, 71), (122, 83, 54), (74, 48, 31), (0, 0, 0)], float)
            ramp[-1] = col.reshape(-1, 3).mean(0)
            iris = np.stack([np.interp(d, stops, ramp[:, i]) for i in range(3)], -1)
            glow = blob(q, cx - 2.2, cy + 0.6, 1.8, 2.0) * step(.3, .5, d) * step(1.0, .8, d)
            iris = iris * (1 + 0.22 * glow[..., None])
            return iris * (1 - 0.34 * step(2.6, 0.2, dist(q, self.lid[t][0])))[..., None]
        if mat == "lash":
            a, b = (dist(q, l) for l in self.lid[t])
            w = a / (a + b + 1e-6)
            ends = 1 - np.clip(np.abs(x - (546 if t else 497.3)) / (10 if t else 12.5), 0, 1) ** 2
            f = step(0.35 + 0.35 * ends, 1.0, w)[..., None]
            return col * (1 - f) + self.like("lid" + t, r) * f
        if mat != "skin":
            return col
        if r == "*under":
            k = 0.30 * blob(q, 521.5, 153.2, 5.5, 1.5) + 0.10 * blob(q, 536.5, 153.8, 3.5, 1.4) + 0.12 * step(154, 158.5, y)
            return col * (1 - k)[..., None]
        if r == "*lowerlip":
            f = step(524, 540, x)[..., None]
            m = self.like("muzzle", r) * (1 - f) + self.like("muzzle'", r) * f
            f = np.clip(step(515, 507, x) + step(537.5, 541.5, x) + 0.35 * step(178.6, 180.6, y), 0, 1)[..., None]
            col = col * (1 - f) + m * f
        elif r == "*upperlip":
            col = col * (1 - 0.16 * step(172.2, 174.2, y))[..., None]
        elif r.startswith(("neck", "underjaw")):
            # shadow under the jaw: one soft diagonal from the sideburn corner, fading down the throat; kept close to the underjaw's own tone
            side = x - np.interp(y, [183, 195, 205, 215, 235, 252], [459, 465, 473, 485, 509, 525])
            w = step(-3, 4, side) * step(255, 214, y) * (p[..., 2] > 1) * (0 if r.startswith("under") else 1)
            col = col * (1 - w[..., None] * np.array([0.08, 0.12, 0.15]))
        return self.skin(p, q, r, col)
