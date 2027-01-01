"""Render the clips of an animal.
blender -b -t 2 --factory-startup --python-exit-code 1 -P stage.py -- FILE.glb OUTDIR [--view play|side] [--px 90] [--size 300 300] [--frames 6 | --all] [--clips A,B] [--turn 35]
--frames N: N pictures per clip, CLIP-0.png .. ; --all: every frame, with marks on the ground that pass at the speed of the clip.
The file tells which clips there are, which go round and how far a round goes."""
import argparse
import json
import math
import pathlib
import struct
import sys

import bpy
from mathutils import Vector

p = argparse.ArgumentParser(); p.add_argument('file'); p.add_argument('out', type=pathlib.Path); p.add_argument('--view', default='play'); p.add_argument('--px', type=float, default=90); p.add_argument('--size', type=int, nargs=2, default=(300, 300))
p.add_argument('--frames', type=int, default=6); p.add_argument('--all', action='store_true'); p.add_argument('--clips'); p.add_argument('--turn', type=float, default=55); p.add_argument('--samples', type=int, default=12); p.add_argument('--high', type=float); p.add_argument('--human', type=float)
a = p.parse_args(sys.argv[sys.argv.index('--') + 1:]); a.out.mkdir(parents=True, exist_ok=True)
raw = pathlib.Path(a.file).read_bytes(); facts = {c['name']: c.get('extras', {}) for c in json.loads(raw[20:20 + struct.unpack('<I', raw[12:16])[0]])['animations']}
bpy.ops.wm.read_factory_settings(use_empty=True); s = bpy.context.scene; s.render.fps = 30
bpy.ops.import_scene.gltf(filepath=a.file); arm = next(o for o in s.objects if o.type == 'ARMATURE'); arm.rotation_mode = 'XYZ'
for o in s.objects:
    if o.users_collection[0].name == 'glTF_not_exported': o.hide_render = True
turn = math.radians(90 if a.view == 'side' else a.turn); top = bpy.data.objects.new('top', None); s.collection.objects.link(top); arm.parent = top; top.rotation_euler.z = turn
high = a.high or arm['height'] * .55
if a.human:
    old = set(s.objects); bpy.ops.import_scene.gltf(filepath=str(pathlib.Path(__file__).resolve().parents[3] / 'game/assets/humans/reed-cutter.glb'))
    import bmesh
    for o in set(s.objects) - old:
        if o.type == 'ARMATURE': o.location.x = a.human; o.animation_data.action = None; o.data.pose_position = 'REST'; o.rotation_mode = 'XYZ'; o.rotation_euler.z = .5
        if o.type == 'MESH' and 'hair_index_start' in o.data:
            bm = bmesh.new(); bm.from_mesh(o.data); bm.faces.ensure_lookup_table(); n = o.data['hair_index_start'] + o.data['hair_index_count']
            bmesh.ops.delete(bm, geom=[bm.faces[i] for i in range(n // 3, len(bm.faces))], context='FACES'); bm.to_mesh(o.data); bm.free()
        elif o.type == 'MESH': o.hide_render = True


def flat(name, rgb):
    m = bpy.data.materials.new(name); m.use_nodes = True; b = m.node_tree.nodes['Principled BSDF'].inputs; b['Base Color'].default_value = (*rgb, 1); b['Roughness'].default_value = 1; return m


bpy.ops.mesh.primitive_plane_add(size=200); bpy.context.object.data.materials.append(flat('grass', (.075, .105, .062)))
marks = []
if a.all:
    m = flat('mark', (.10, .125, .075)); step = max(.25, min(1., arm['height'] * .6))
    for i in range(-9, 10):
        for x in (-.9, .75):
            bpy.ops.mesh.primitive_circle_add(vertices=6, radius=step * (.07 + .02 * (i % 3)), fill_type='NGON'); o = bpy.context.object; o.data.materials.append(m); o.parent = top; o.scale.x = 1.7; marks.append((o, step * (x + .2 * (i % 2)), i * step))
s.render.engine = 'CYCLES'; s.cycles.device = 'CPU'; s.cycles.samples = a.samples; s.cycles.use_denoising = False; s.cycles.max_bounces = 1; s.render.use_persistent_data = True
s.render.threads_mode = 'FIXED'; s.render.threads = 2; s.view_settings.view_transform = 'Standard'; s.render.resolution_x, s.render.resolution_y = a.size
e = math.radians(6 if a.view == 'side' else 48); cam = bpy.data.objects.new('cam', bpy.data.cameras.new('cam')); s.collection.objects.link(cam); s.camera = cam
cam.data.type = 'ORTHO'; cam.data.ortho_scale = max(a.size) / a.px; d = Vector((0, -math.cos(e), math.sin(e))); cam.location = Vector(((a.human or 0) / 2, 0, high)) + d * 60; cam.data.clip_end = 300; cam.rotation_euler = (-d).to_track_quat('-Z', 'Y').to_euler()
s.world = bpy.data.worlds.new('w'); s.world.use_nodes = True; bg = s.world.node_tree.nodes['Background'].inputs; bg[0].default_value = (.36, .42, .66, 1); bg[1].default_value = .75
l = bpy.data.objects.new('sun', bpy.data.lights.new('sun', 'SUN')); l.data.energy = 2.2; l.data.color = (.86, .87, 1.); l.data.angle = .06; l.rotation_euler = Vector((.62, .38, -.95)).to_track_quat('-Z', 'Y').to_euler(); s.collection.objects.link(l)
n = 0
for name in a.clips.split(',') if a.clips else facts:
    act = bpy.data.actions[name]; arm.animation_data_create(); arm.animation_data.action = act; arm.animation_data.action_slot = act.slots[0]; end = round(act.frame_range[1]); speed = facts[name].get('stride', 0) / end
    loop = facts[name].get('loop', False); times = [round(i * end / (a.frames if loop else a.frames - 1)) for i in range(a.frames)]
    if a.all: times = [i % end for i in range(max(end, 75 if loop else 0))] if loop else [0] * 8 + list(range(end + 1)) + [end] * 14
    for i, f in enumerate(times):
        s.frame_set(f)
        for o, x, y in marks: o.location = (x, (y + speed * i + 9.5 * step) % (19 * step) - 9.5 * step, .002)
        s.render.filepath = str(a.out / (f'{n:05d}.png' if a.all else f'{name}-{i}.png')); bpy.ops.render.render(write_still=True); n += 1
    print('STAGE', name, end + 1, 'frames', n, flush=True)
