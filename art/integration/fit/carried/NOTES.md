# Carried and small item fit, stage 2F part B

102 items on six humans. The counts and faults below are from the first 54. Skinned capes: `items/O01.glb` to `O07.glb`.
Load those seven from here and the rest from `models/ID/ID.glb`.
Mauls A07 and A08 use aim family M: a staff carry tilted away from the head and an axe strike.

## Rerun

    bash run.sh            # capes, fit.json, formula proof, contact counts: about 3 minutes
    bash run.sh --sheets   # also redraws every sheet: about 10 more minutes
    bash py.sh place.py I11 I12   # only these rows of fit.json

Edit numbers in `place.py`, `cape.py` (`SHAPE`), `neck.json` or `aims.json`, never in `fit.json`.
`tune_*.py` are the searches that found them. Run one with `bash bl.sh tune_X.py`.
`test-armor/` is a copy of part A's accepted rows, used as the shapes that capes, necklaces and back carries must clear.

## Format and formula

`fit.json`: human, item, then `parts` (default state), `grip` (held items) and `states`. Each state has its own `parts` and, if held, `grip`.
glTF axes, metres. `matrix` is 16 numbers, column major, called M.

    rigid:  p = D(bone) * M * v
    capes:  p = sum over the vertex's 4 joints of  weight * D(joint) * M(joint) * v

- D(bone) is the joint's posed world matrix times its inverse bind matrix. It is identity at rest.
- v is the vertex as stored. M already holds the item's node transform: ignore node transforms and the item's own inverse bind matrices.
- Several parts can cover the same node in a rigid item. Each one is a separate copy to draw (three arrows on the back).
- Cape parts cover "all", one per joint: Neck, Chest, Hips, UpperArm.L/R, Apron.L/R. The Apron joints carry no weight now. Joint names are in the GLB skin.

`prove.py` applies this from `fit.json` and the GLBs alone, without Blender or project code.

## States

| Items | Default | Other states |
|---|---|---|
| A swords, I01 to I10 axes and pickaxes, E staffs | carry, right hand | strike; back, back armor, back cape, back cape armor |
| B knives | carry, right hand | strike; left carry, left strike; the four back states; the same four as left back... |
| I11 to I30 sickles, hammers, needles, chisels | carry, right hand | strike |
| C bows | carry, left hand | draw; the four back states |
| D arrows | three on the back | nocked (right hand); armor, cape, cape armor |
| F wands | carry, right hand | strike |
| G books | carry, left hand, scale 0.85 | use (raised arm in casts) |
| H shields | carry, left hand | the four back states |
| O capes | over the loose tunic | armor: over any K |
| P rings | right hand, bare | left; gloved, left gloved: over any N |
| Q necklaces | over the loose tunic | armor: over any K |

"armor" means any K is worn, "cape" any O. Wands, books and the one-handed tools have no back state; the game hides them there today.

## Items the game must aim

A hand bone alone turns a sword, staff or bow with the wrist. In a block, a shield would hang upside down.
For the states in `aims.json`, turn the item about its grip each frame, as `standin.rs` `held()` already does:

    p = T(palm) * Q * T(-palm) * D(bone) * M * v
    palm = D(bone) * grip.palm
    Q = target * transpose(rotation(D(bone)) * grip.turn)

- `grip.turn` is a column-major 3x3: where the item's X, Y, Z axes point at rest.
- `target` is the same 3x3 for where they should point now. Y is exact, X or Z is a hint made square to it.
- Directions are weights on the human's forward, out (away from the body on that hand's side) and up. `hands` is the unit line from the off palm to the main palm.
- C `low`: below 0.8 m the bow lies over so its string stays off the grass. E `reach`: the staff leans when the hand is lower than its foot is long.
- I `bit`: the cutting edge leads the swing.
- The one-handed tools I11 to I30 are aimed like knives, family B: `family()` in `aim.py`. `ROLL` in `place.py` turns them about their own length at rest. That turn is in `matrix` and not in `grip.turn`.
- `H` has `block` only, using the default parts. States not listed follow the bone.

`aim.py` is the reference code, 20 lines. `prove.py` does not cover it: the aimed poses were checked by counts and pictures only.
A drawn bow's string does not bend. The game must draw it to the nock.

## Hidden faces, stage 4C

On O01 and O02, leaves and slats slide over each other in motion. Their dark undersides, and on O02 the dark backing under the collar, looked like holes.
`cape.py` gives those hidden faces (266 and 729 triangles) the outer tone and turns their normals outward. Shape, weights, fit and all other faces are unchanged. `same.py` proves it.

## Faults left

Counts are triangles crossing, worst item and pose, from `check.json`. Small contacts read as resting on cloth. The gripping hand and forearm are not counted.

| Item | Human | Fault |
|---|---|---|
| O with K05 | Ferryman | Pauldron corners stand out above the cape beside the face, also at idle. Seen, plain |
| O with K03 | Ferryman 195, Potter 145, Ratcatcher 54 in walk | Pauldrons through the cape's shoulders |
| O over tunic | all, 160 to 383 in run | Arm and sleeve through the front edges. Ferryman worst |
| O in casts | all, up to 499 (Potter) | Raised arms push through the cape |
| O02 | Ferryman, Potter | Collar rises to the mouth in run and in forward casts |
| O01 to O04 | most | Seen in the game: an arm swinging back pushes 25 to 113 mm through the cape in walk and sprint. Needs a change to `drape` in the game's `dress.rs`: follow the arm fully when it points behind the chest |
| O armor | Drover | Hair bun shows through the collar |
| O01 | all | Reed rows open slightly at the lower back in walk, more in run |
| A | Drover 78 at idle, 102 in walk, others to 63; run to 94 | Guard or pommel brushes the skirt |
| C | Drover 133 in run, others to 94 in run and crouch | Bow limb brushes the skirt |
| E | up to 110 in crouch, 121 in swing | Shaft touches skirt or sleeve. In the pickup crouch the foot is 2.2 cm underground |
| H | Drover 90 at idle, 101 in walk; Hearth Tender 88 in walk | Rim touches the skirt, hidden behind the shield |
| I | Drover 101 in walk | Handle brushes the skirt |
| C, H, I on back | Reed Cutter, Drover, Hearth Tender, to 24 | Touches the back of the head or hair in raised casts |
| D nocked | all, to 68 (Potter) | Feathers touch cheek and hair at full draw. The hand is at the face |
| D on back | Hearth Tender 149, Reed Cutter 107 in casts | Shoulders press into the arrows |
| D on back | Drover 75 in run, 55 in walk | Arrow tips dip into the skirt |
| A with D on back | all | The slung sword overlaps the arrows |
| P bare | Drover, Hearth Tender | Their hands have merged fingers, so the ring circles the group and looks large |

No item mesh faults were found.

## Untested

The game itself; swimming, roll, falling and being down; head turn; two rings on one hand; K01, K02, K04, K06 under capes and necklaces;
capes with helmets; cape and back item together in motion; held items against armor; gloves other than N01 and N02.
