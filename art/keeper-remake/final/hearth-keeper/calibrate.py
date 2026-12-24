"""Match each painted plane under the render light. args: model.npz [passes]

Cast shadows and bounce light darken some planes beyond the painted tone. This renders the
model from the painting camera, compares plane medians and corrects the plane tone, within limits.
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import bpy
import numpy as np

import kit
import model
import stage

a = sys.argv[sys.argv.index("--") + 1 :]
path = Path(a[0]); passes = int(a[1]) if len(a) > 1 else 2
W = model.W


def scene(d, tint):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    s = bpy.context.scene
    v, f = d["v"] * 0.01, d["f"]
    V = np.stack([v[:, 0], -v[:, 2], v[:, 1]], -1)
    me = bpy.data.meshes.new("m"); me.from_pydata(V[f].reshape(-1, 3).tolist(), [], np.arange(f.size).reshape(-1, 3).tolist())
    c = np.clip(d["base"] * tint[:, None], 0, 255) / 255
    c = np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4)
    ca = me.color_attributes.new("c", "FLOAT_COLOR", "CORNER"); ca.data.foreach_set("color", np.repeat(np.c_[c, np.ones(len(c))], 3, 0).ravel())
    n = d["nrm"]; me.shade_smooth(); me.normals_split_custom_set(np.repeat(np.stack([n[:, 0], -n[:, 2], n[:, 1]], -1), 3, 0).tolist())
    o = bpy.data.objects.new("m", me); s.collection.objects.link(o)
    mt = bpy.data.materials.new("m")
    if not mt.node_tree:
        mt.use_nodes = True
    nt = mt.node_tree; bs = next(k for k in nt.nodes if k.type == "BSDF_PRINCIPLED"); at = nt.nodes.new("ShaderNodeVertexColor"); at.layer_name = "c"
    nt.links.new(at.outputs[0], bs.inputs["Base Color"]); bs.inputs["Roughness"].default_value = 1; bs.inputs["Specular IOR Level"].default_value = 0
    me.materials.append(mt)
    return stage.light(s)


def shot(s, cam, so, box, k, out):
    stage.match(s, cam, so, box, k); stage.shot(s, out)
    im = bpy.data.images.load(str(out)); im.colorspace_settings.name = "Non-Color"
    p = np.empty(len(im.pixels), "f4"); im.pixels.foreach_get(p); p = p.reshape(im.size[1], im.size[0], 4)[::-1]
    bpy.data.images.remove(im)
    return p[..., :3] * 255, p[..., 3]


d = dict(np.load(path)); tint = d["tint"].copy(); start = tint.copy()
ib = model.visible(d["v"], d["f"]); gb = np.where(ib >= 0, d["group"][ib], -1)
edge = np.ones_like(gb, bool)
for ax in (0, 1):
    for k in (1, -1):
        edge &= np.roll(gb, k, ax) == gb
im = kit.painting()
mat = {int(g): d["m"][d["group"] == g][0] for g in np.unique(d["group"])}
FIX = ("skin", "skin_deep", "hair", "brow", "lip", "lipline", "sclera", "iris", "tunic", "belt", "breeches", "boot", "sole")
for n in range(passes):
    s, cam, so = scene(d, tint); s.cycles.samples = 24
    r, _ = shot(s, cam, so, (0, 0, 1024, 1536), 1, path.parent / "calibrate.png")
    err = []
    for g in np.unique(gb[gb >= 0]):
        if mat[int(g)] not in FIX or (mat[int(g)] == "hair" and not d["tag"][d["group"] == g][0]):
            continue
        q = gb == g; e = q & edge; e = e if e.sum() > 5 else q
        if e.sum() < 6:
            continue
        p, c = np.median(im[e], 0), np.median(r[e], 0)
        if (p[0] - p[2] > 22) == (mat[int(g)] in ("hair", "sclera")):
            continue
        k = (p @ W) / max(c @ W, 1); err.append((abs(k - 1), e.sum()))
        t = d["group"] == g
        tint[t] = np.clip(tint[t] * k**0.85, start[t] * 0.72, start[t] * (1.12 if mat[int(g)] == "sclera" else 1.2 if mat[int(g)] == "tunic" else 1.1 if mat[int(g)] in ("belt", "iris") else 1.42))
    err = np.array(err); print(f"calibrate pass {n}: weighted tone error {np.average(err[:, 0], weights=err[:, 1]):.3f} over {len(err)} planes")
for k in ("Shins",):  # the painted shade under the trouser hem is faint; the hem's own shadow already darkens it
    q = (d["n"] == k) & (tint != 1.0); tint[q] = 0.90 + 0.3 * (tint[q] - 0.90)
q = (d["n"] == "Head") & (d["m"] == "skin") & (d["tag"] == "")  # neck and chest under the collar's shadow: never lift them past plain skin
tint[q] = np.minimum(tint[q], 0.92); d["base"][q] = model.ALBEDO["skin"]
d["tint"] = tint
np.savez(path, **d)
