"""Blender --background --factory-startup --python tools/actors.py [-- keepers arms ...]."""
from importlib import import_module
from pathlib import Path
import sys

sys.path.insert(0, str(Path(__file__).resolve().parent))
sys.dont_write_bytecode = True
from sculpt import bpy, scene, V, Matrix, radians, models

groups = ("keepers", "arms", "dragons", "dark", "brutes", "vermin", "merchant")
args = sys.argv[sys.argv.index("--")+1:] if "--" in sys.argv else []
selected = [name for name in groups if name in args]
for name in selected or groups:
    import_module(name).build()


def sheet(angle, fittings=False, portraits=False):
    for obj in list(scene.objects):
        bpy.data.objects.remove(obj,do_unlink=True)
    camera=bpy.data.cameras.new("Sheet")
    camera.type="ORTHO"
    camera.ortho_scale=19
    camera_obj=bpy.data.objects.new("Sheet",camera)
    scene.collection.objects.link(camera_obj)
    scene.camera=camera_obj
    rot=Matrix.Rotation(radians(90-angle),4,"X")
    camera_obj.matrix_world=rot @ Matrix.Translation((0,0,38))
    groups=["keeper coat sword shield","scholar mail wand","apothecary jack flask",
            "keeper steel greatsword pilgrim","goblin","skeleton","zombie","ghost",
            "vampire","demon","serpent","spider","troll","scorpion","dragon","wyvern",
            "keeper jack cinderheart","scholar steel tidefork","apothecary mail moonspool","keeper coat hammer"]
    if fittings:
        groups=[f"{base} {armor} {weapon} {offhand}" for base in ("keeper","scholar","apothecary")
                for armor,weapon,offhand in (("coat","wand",""),("jack","hammer","shield"),
                                             ("mail","sword","pilgrim"),("steel","flask",""))]
    if angle==33:
        groups=["sapper","pikeman","plague","thief","countess","cinder","adder",
                "brood","stoneback","sandstalker","frost","barbtail"]
    if portraits:
        groups=["keeper coat","scholar mail","apothecary jack","vampire","goblin","pikeman",
                "zombie","demon","ghost","troll","serpent","dragon"]
    for i,group in enumerate(groups):
        objects=[item for name in group.split() for item in models[name]]
        facing=Matrix.Rotation(radians(-19 if angle==20 else 13 if portraits else 33),4,"Z")
        view=rot.inverted() @ facing
        points=[view @ (v.co+p) for m,p in objects if not portraits or m.name.endswith("_head")
                for v in m.vertices]
        lo=V(map(min,zip(*points)))
        hi=V(map(max,zip(*points)))
        k=min(5 if portraits else 1.41,4.42/(hi.x-lo.x),3.21/(hi.y-lo.y))
        center=V(((i%4-1.5)*4.75,((1 if fittings else 2)-i//4)*3.59,0))-k*(lo+hi)/2
        for mesh,pivot in objects:
            if portraits and not mesh.name.endswith("_head"):
                continue
            obj=bpy.data.objects.new("rig",mesh)
            scene.collection.objects.link(obj)
            obj.matrix_world=Matrix.Translation(rot @ center) @ facing @ Matrix.Scale(k,4) @ Matrix.Translation(pivot)
    world=scene.world
    if world.node_tree is None:
        world.use_nodes=True
    bg=next(n for n in world.node_tree.nodes if n.type=="BACKGROUND")
    bg.inputs[0].default_value=(.695,.633,.583,1)
    sun=bpy.data.lights.new("Key","SUN")
    sun.energy=3.6
    light=bpy.data.objects.new("Key",sun)
    scene.collection.objects.link(light)
    light.rotation_euler=V((.53,.648,-1)).to_track_quat("-Z","Y").to_euler()
    scene.render.engine="CYCLES"
    scene.cycles.samples=6
    scene.cycles.max_bounces=1
    scene.cycles.use_denoising=True
    scene.render.resolution_percentage=100
    scene.render.resolution_x=1680
    scene.render.resolution_y=960 if fittings else 1600
    directory=Path("/tmp/opencode/bw-actors")
    if "--output" in sys.argv:
        directory=Path(sys.argv[sys.argv.index("--output")+1])
    scene.render.filepath=str(directory/f"roster{angle}.png")
    bpy.ops.render.render(write_still=True)


if "sheet" in sys.argv:
    sheet(20)
    sheet(60)
    sheet(15,True)
if "variants" in sys.argv:
    sheet(33,True)
if "portraits" in sys.argv:
    sheet(8,True,True)
if "roster" in sys.argv:
    sheet(20)
