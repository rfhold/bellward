"""Weights for the wide K06 sleeve. It stands off the hanging arm by about 45 degrees, so weights that follow the arm rigidly swing it past the head.
goal(): where the sleeve should be, lying along the arm once it is raised. solve(): weights that come closest over real game poses (poses-game.npz)."""
import sys; sys.path.insert(0, __file__.rsplit('/', 1)[0])
from lib import *
def nnls(A, b, it=400):
    H, g = A.T @ A, A.T @ b; L = np.linalg.eigvalsh(H)[-1]; x = np.full(len(g), 1. / len(g)); y, t = x, 1.
    for _ in range(it):
        z = np.maximum(y - (H @ y - g) / L, 0); s = (1 + math.sqrt(1 + 4 * t * t)) / 2; y = z + (t - 1) / s * (z - x); x, t = z, s
    return x
def solve(P, amount, axis_end, Ms, poses, joints, side, edges):
    """P: points of the item; amount: 0 trunk to 1 sleeve; axis_end: centre of the opening; Ms: item matrix per Keeper."""
    sd = '.L' if side > 0 else '.R'; J = [j for j in joints if not j.endswith(('.L', '.R')) or (j.endswith(sd) and 'Skirt' not in j)]; J = [j for j in J if j in ('Chest', 'UpperArm' + sd, 'Forearm' + sd)]; use = np.where(amount > .02)[0]; A = {i: [] for i in use}; B = {i: [] for i in use}
    for kn in KEEPERS:
        k = Keeper(kn); M = Ms[kn]; R0 = app(M, P); e0 = app(M, axis_end[None])[0]; h = k.head['UpperArm' + sd]; a0 = e0 - h; a0 = a0 / np.linalg.norm(a0); d0 = k.head['Forearm' + sd] - h; d0 = d0 / np.linalg.norm(d0)
        for D in poses[kn]:
            C = D['Chest']; hp = app(C, h); d = C[:3, :3].T @ (D['UpperArm' + sd][:3, :3] @ d0); ang = math.acos(np.clip(d @ d0, -1, 1)); lag = 1 - float(smooth(0, 1.75, ang)); a = d + (a0 - d0) * lag; a = a / np.linalg.norm(a); q = arc(a0, a)
            for i in use:
                rel = R0[i] - h; t = hp + C[:3, :3] @ (q @ rel); c = app(C, R0[i]); m = amount[i]; A[i].append(np.stack([app(D[j], R0[i]) for j in J], 1)); B[i].append(c * (1 - m) + t * m)
    W = np.zeros((len(P), len(J))); W[:, J.index('Chest')] = 1; err = []
    for i in use:
        a, b = np.concatenate(A[i]), np.concatenate(B[i]); o = b.reshape(-1, 3)[:, None] ; mid = a.reshape(-1, 3, len(J)).mean(2); a = (a.reshape(-1, 3, len(J)) - mid[:, :, None]).reshape(-1, len(J)); b = (b.reshape(-1, 3) - mid).ravel()
        a = np.vstack([a, np.full((1, len(J)), 30.)]); b = np.append(b, 30.); W[i] = nnls(a, b); W[i] /= W[i].sum(); err.append(np.sqrt(((a @ W[i] - b)[:-1].reshape(-1, 3) ** 2).sum(1).mean()))
    nb = {i: [] for i in range(len(P))}
    for a, b in edges: nb[a].append(b); nb[b].append(a)
    for _ in range(3): W = np.stack([.5 * W[i] + .5 * W[nb[i]].mean(0) if nb[i] and amount[i] > .02 else W[i] for i in range(len(P))])
    # even around the sleeve: points at the same distance from the shoulder share one mix, so rings stay rings
    ring = .6; s = np.abs(P[:, 0]) - .35 * P[:, 1]
    V = W.copy()
    for i in use:
        k = np.exp(-((s[use] - s[i]) / .025) ** 2) * np.maximum(amount[use], .05); r = ring * amount[i]; W[i] = V[i] * (1 - r) + r * (k[:, None] * V[use]).sum(0) / k.sum()
    return J, W, np.array(err)
