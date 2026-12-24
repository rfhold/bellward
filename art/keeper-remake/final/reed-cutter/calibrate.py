"""Match each painted plane's rendered tone to the painting. In Blender: render. In Python: solve one gain per plane. arg: tmp dir"""
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
tmp = Path(sys.argv[sys.argv.index("--") + 1] if "--" in sys.argv else sys.argv[1])
BOX = (220, 15, 750, 1515)
LUM = np.array([0.2126, 0.7152, 0.0722])
FREE = ("tunic_in", "hair_in", "sclera", "sclera_far", "iris", "pupil", "lash", "bell_in", "cord")

try:
    import bpy
except ImportError:
    bpy = None

if bpy:
    import stage

    s, rig, mesh, cam, so = stage.load(HERE / "reed-cutter.glb")
    rig.animation_data.action = None
    for b in rig.pose.bones:
        b.matrix_basis.identity()
    stage.match(s, cam, so, BOX, 2)
    stage.shot(s, tmp / "calibrate.png")
else:
    from PIL import Image

    from model import FLOOR, visible

    lin = lambda c: np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4)
    d = np.load(tmp / "model.npz"); v, f, m, n = (d[k] for k in "vfmn")
    im = np.array(Image.open(tmp / "calibrate.png").convert("RGBA")).astype(float) / 255
    h, w = im.shape[:2]
    im = im.reshape(h // 2, 2, w // 2, 2, 4).mean((1, 3))
    x0, y0, x1, y1 = BOX
    con = np.array(Image.open(HERE.parents[2] / "media/keeper-1-revised-01.png").convert("RGB")).astype(float)[y0:y1, x0:x1] / 255
    ib = visible(v, f)[y0:y1, x0:x1]
    ok = (ib >= 0) & (im[..., 3] > 0.99)
    for ax in (0, 1):
        for q in (1, -1):
            ok &= np.roll(ib, q, ax) == ib
    A, B = lin(im[..., :3]) @ LUM, lin(con) @ LUM
    _, group = np.unique(np.c_[d["nrm"].round(6), np.unique(m, return_inverse=True)[1], np.unique(n, return_inverse=True)[1]], axis=0, return_inverse=True)
    group = group.ravel()
    from kit import project

    c = project(v[f].mean(1)); skip = (n == "Neck") | (n == "Skirt") & (c[:, 0] < 346) & (c[:, 1] > 740) & (c[:, 1] < 960)
    ok &= ~skip[ib]
    g = np.full(len(f), np.nan); cnt = np.zeros(len(f))
    order = np.argsort(group[ib[ok]], kind="stable"); ids = group[ib[ok]][order]; a, b = A[ok][order], B[ok][order]
    for k, i, c in zip(*np.unique(ids, return_index=True, return_counts=True)):
        if c >= 6:
            q = group == k; g[q] = (np.median(b[i : i + c]) / max(np.median(a[i : i + c]), 1e-4)) ** (1 / 2.3); cnt[q] = c
    p = d["tint"].copy()
    old = np.load(tmp / "gain.npy") if (tmp / "gain.npy").exists() else np.ones(len(f))
    out = old.copy()
    for k in np.unique(m):
        q = m == k
        if k in FREE:
            continue
        s = q & np.isfinite(g)
        if s.any():
            o = np.argsort(g[s]); c = np.cumsum(cnt[s][o]); mid = g[s][o][np.searchsorted(c, c[-1] / 2)]
            out[q] = old[q] * np.clip(np.where(np.isfinite(g[q]), g[q], mid), 0.6, 1.5)
            lo = np.array([FLOOR.get(z, 0.8) for z in n[q]]) * 0.92
            # planes half in a cast shadow must not be brightened to compensate
            cap = np.select([n[q] == "Head", np.isin(n[q], ["Tunic", "Sleeves", "Skirt"])], [1.04 * np.average(p[s] * out[s], weights=cnt[s]), 1.06], 1.18)
            cap = np.where(np.isin(np.char.rstrip(d["label"][q], "'"), ["under", "underlip", "philtrum"]), 1.3, cap)
            out[q] = np.where(n[q] == "Neck", 1.0, np.clip(out[q] * p[q], lo, cap) / p[q])
            print(f"  gain {k:10} median {mid:.3f} mean error before {np.average(abs(g[s] - 1), weights=cnt[s]):.3f}")
    np.save(tmp / "gain.npy", out)
