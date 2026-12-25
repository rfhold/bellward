"""Render every deliverable frame from the exported GLB. args: tmp dir [fitted dye face armor walk], or fit for the tone pass"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import bpy

import armor
import stage
import wear

HERE = Path(__file__).resolve().parent
NEW, OLD = HERE / "ratcatcher.glb", HERE.parents[1] / "ratcatcher/ratcatcher.glb"  # approved
a = sys.argv[sys.argv.index("--") + 1 :]
tmp, sets = Path(a[0]), a[1:] or ["fitted", "dye", "face", "armor", "walk"]
out = tmp / "shots"; out.mkdir(parents=True, exist_ok=True)
ALL, TROUSERS = ["torso", "skirt", "legs", "feet", "hair"], ["torso", "skirt:tucked", "legs", "feet", "hands"]
OUTFIT = ["K07", "L07", "M01", "N01"]


def pose(rig, name=None, frame=0):
    if name:
        rig.animation_data.action = bpy.data.actions[name]; bpy.context.scene.frame_set(frame)
    else:
        rig.animation_data.action = None
        for b in rig.pose.bones:
            b.matrix_basis.identity()


DYES = dict(undyed=None, crimson=(176, 28, 40), blue=(32, 74, 168), green=(36, 120, 58), violet=(112, 48, 150), white=(232, 230, 222), black=(38, 38, 44))
if "fit" in sets:  # quick matched frames for tone.py
    s, rig, mesh, cam, so = stage.load(NEW); pose(rig); s.cycles.samples = 12
    stage.match(s, cam, so, (385, 10, 595, 230), 4); stage.shot(s, out / "new-head.png")
    stage.match(s, cam, so, (150, 20, 800, 1500), 1); stage.shot(s, out / "new-full.png")
if "dye" in sets:
    for g, fit in enumerate(([], ["torso", "skirt", "legs"])):
        for n, c in [*DYES.items(), ("mask", None)]:
            s, rig, mesh, cam, so = stage.load(NEW, fit=fit); s.cycles.samples = 12; s.cycles.seed = 1; s.cycles.max_bounces = 0  # no light bounced off cloth onto skin
            pose(rig)
            if n == "mask":
                nt = mesh.data.materials[0].node_tree; e = nt.nodes.new("ShaderNodeEmission"); stage.packed(mesh)
                nt.links.new(next(x for x in nt.nodes if x.type == "TEX_IMAGE").outputs["Alpha"], e.inputs["Color"])
                nt.links.new(e.outputs[0], next(x for x in nt.nodes if x.type == "OUTPUT_MATERIAL").inputs["Surface"])
            elif c:
                stage.dye(mesh, c)
            for j, y in enumerate((0, 180)):
                stage.orbit(s, cam, so, y, (0, 0.92, 0), 1.96, (300, 600)); stage.shot(s, out / f"dye-{g}-{n}-{j}.png")
if "face" in sets:
    for tag, p in (("old", OLD), ("new", NEW)):
        s, rig, mesh, cam, so = stage.load(p); s.cycles.samples = 40; pose(rig)
        stage.match(s, cam, so, (400, 30, 610, 255), 3); stage.shot(s, out / f"face-{tag}.png")
    for j, y in enumerate((0, 75, -35)):
        stage.orbit(s, cam, so, y, (0, 1.65, 0), 0.36, (630, 675)); stage.shot(s, out / f"face-{j}.png")
if "fitted" in sets:
    for i, fit in enumerate(([], ALL, ["hair"], ["torso"], ["skirt"], ["skirt:tucked"], ["legs"], ["feet"], ["hands"])):
        s, rig, mesh, cam, so = stage.load(NEW, fit=fit); s.cycles.samples = 12; pose(rig)
        for j, y in enumerate((0, 90, 180, 35)):
            stage.orbit(s, cam, so, y, (0, 0.92, 0), 1.96, (300, 600)); stage.shot(s, out / f"fit-{i}{j}.png")
ARMOR = [(["J03"], ["hair"]), (["J05"], ["hair"]), (["K07"], ["torso", "skirt"]), (["L07"], ["skirt:tucked", "legs"]), (["M04"], ["feet", "legs"]), (["M03"], ["feet", "legs"]), (["M01"], ["feet", "legs"]), (["N02"], ["hands"]), (OUTFIT, TROUSERS), (["J03", "M04", "N02"], ALL + ["hands"])]
FRAME = [((0, 1.66, 0), 0.6), ((0, 1.66, 0), 0.6), ((0, 1.2, 0), 1.0), ((0, 0.6, 0), 1.1), ((0, 0.28, 0), 0.7), ((0, 0.28, 0), 0.7), ((0, 0.28, 0), 0.7), ((0, 0.92, 0), 0.95)] + [((0, 0.95, 0), 2.1)] * 2
if "armor" in sets:
    for i, (items, fit) in enumerate(ARMOR):
        for k, use in enumerate(([], fit)):
            s, rig, mesh, cam, so = stage.load(NEW, fit=use); s.cycles.samples = 12; pose(rig)
            w = wear.Worn(items, rig, armor.joints(NEW), skin=wear.skin(tmp, rig))
            for j, y in enumerate((20, 160)):
                stage.orbit(s, cam, so, y, *FRAME[i], (420, 420) if i < 8 else (420, 560), alt=6); stage.shot(s, out / f"armor-{i:02}{k}{j}.png")
if "walk" in sets:
    for i, (items, fit, bend) in enumerate(((["J03", "M04", "N02"], ALL + ["hands"], ["M04"]), (["J05", "L07"], ["torso", "skirt:tucked", "legs", "hair"], []), (OUTFIT, TROUSERS, ["M01"]))):
        s, rig, mesh, cam, so = stage.load(NEW, fit=fit); s.cycles.samples = 12
        w = wear.Worn(items, rig, armor.joints(NEW), bend=bend, skin=wear.skin(tmp, rig))
        for j, (clip, f, y) in enumerate((("Walking", 0, 55), ("Walking", 8, 55), ("Walking", 16, 55), ("Walking", 24, 55), ("Walking", 8, 200), ("Running", 6, 55), ("Crouching", 36, 35))):
            pose(rig, clip, f); w.pose(); stage.orbit(s, cam, so, y, (0, 0.95, 0), 2.1, (360, 460), alt=8); stage.shot(s, out / f"walk-{i}{j}.png")
