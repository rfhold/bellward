"""Compare the matched render with the painting plane by plane and correct each plane's albedo. args: model.npz shots-dir"""
import sys
from pathlib import Path

import numpy as np
from PIL import Image

from model import TARGET, measure, visible

HERE = Path(__file__).resolve().parent
FULL, HEAD = (150, 20, 800, 1500), (385, 10, 595, 230)
src, shots = sys.argv[1], Path(sys.argv[2])
d = dict(np.load(src))
con = Image.open(HERE.parents[2] / "media/keeper-7-revised-01.png").convert("RGB")
v, f, n, g, t = d["v"], d["f"], d["n"], d["group"], d["tint"].copy()
head = np.isin(n, ["Head", "Eyes", "Brows", "Ears", "Hair"])
want, got, cnt = np.zeros((len(f), 3)), np.zeros((len(f), 3)), np.zeros(len(f))
for box, k, name, sel in ((FULL, 1, "new-full", ~head), (HEAD, 4, "new-head", head)):
    ib = visible(v, f, box, k)
    ref = np.array(con.crop(box).resize((ib.shape[1], ib.shape[0]), Image.LANCZOS)).astype(float)
    im = np.array(Image.open(shots / f"{name}.png").convert("RGBA").resize((ib.shape[1], ib.shape[0]))).astype(float)[..., :3]
    a, c = measure(ref, ib, len(f)); b, _ = measure(im, ib, len(f))
    want[sel], got[sel], cnt[sel] = a[sel], b[sel], c[sel] / k**2
cnt[np.char.startswith(d["reg"], "neck") | np.char.startswith(d["reg"], "earback") | ((n == "Head") & (d["reg"] == ""))] = 0  # its painted shadow is cast by the jaw
cnt[((want[:, 0] - want[:, 2] < np.where(d["m"] == "skin", 38, 12)) | (want[:, 0] - want[:, 1] < 4)) & (n != "Eyes")] = 0  # background showing past a mismatched edge
cnt[n == "Eyes"] = 0  # authored in shade.py
err = []
for k in np.unique(g):
    q = g == k
    w = cnt[q]
    if w.sum() < 1.5:
        continue
    name = str(d["reg"][q][0])
    if name in TARGET:
        t[q] = t[q] * TARGET[name] / np.maximum(np.average(got[q], weights=w, axis=0), 4)
        continue
    r = np.average(want[q], weights=w, axis=0) / np.maximum(np.average(got[q], weights=w, axis=0), 4)
    err.append((w.sum(), np.abs(r - 1).mean()))
    r = np.repeat(r @ [0.35, 0.5, 0.15], 3)  # brightness only; hue is set by model.py
    t[q] = t[q] * r**0.85
lo, hi = (0.62, 1.22) if len(sys.argv) < 4 else map(float, sys.argv[3:5])
top = np.where(n == "Hair", 1.06, np.where(head, hi, 1.03))[:, None]
fixed = np.isin(d["reg"], list(TARGET))
d["tint"] = np.where(fixed[:, None], np.clip(t, 0.2, 1.3), np.clip(t, d["tint0"] * lo, np.minimum(np.maximum(d["tint0"] * hi, 1.0), top)))
err = np.array(err)
print("mean plane tone difference", np.average(err[:, 1], weights=err[:, 0]).round(3), "planes", len(err))
np.savez(src, **d)
