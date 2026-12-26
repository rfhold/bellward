# Animals

Each animal is one script, `KIND/build.py`, that writes `KIND/KIND.glb`: shape, skeleton, anchors and clips. All have the same ten, and mobs with more moves have a clip for each. `./build.sh` builds all, `./build.sh sheep` one. The same script gives the same bytes. The GLB files are not in Git.

## Shared kit, `_kit`

Metres and axes as in glTF: +X the animal's left, +Y up, +Z forward.

| File | Holds |
| --- | --- |
| `shape.py` | rings, tubes and closed shells with a color per facet and weights per ring |
| `rig.py` | skeleton, poses, legs that reach a point on the ground |
| `motion.py` | curves and the path of a foot |
| `four.py` | legs, hooves and the clips of animals on four hooves: `clips` for deer, sheep, goats and cattle, `equids` for donkeys and horses |
| `paw.py` | legs, paws, fur and the clips of hunters: `clips` for every hunter, `wolves` with Pounce and Howl, `flat=True` for a bear |
| `bird.py` | legs, wings, neck and the clips of birds: `clips` for a bird on the ground, `flyers` for one that flies |
| `long.py` | legs that stand out to the side, plates, crest and the clips of long low bodies: `clips` for lizards, `crocodiles`, and `lay` for eels |
| `many.py` | legs that stand out to the side with their own solver, hairy shells, the clips of a spider |
| `upright.py` | the joints of a human as a table for any height, bones and cloth, test poses, a build without clips |
| `dragon.py` | trunk, plates, paws, wings that fold, contact with the ground, the clips of a dragon |
| `finish.py` | poses all clips, tests them, prints one `CLIP` line each |
| `pack.py` | writes the GLB |
| `stage.py`, `film.sh` | pictures and films of the clips |

## Add an animal

1. Copy the closest `build.py`. Set the joints `J`: keep the names, move the places. The rest pose stands on y = 0.
2. Change the rings of each part. `paint` returns the color and 1 where a team color may tint, otherwise 0. Give parts that cut into each other different names, so that `check.py` can measure each one.
3. Set `Style`: size, stride, frames, share of the cycle on the ground, lift. For a hoofed animal also the grazing neck and the lying neck.
4. Set the anchors (`Cast.L`, `Cast.R`, `Mouth`, `Back`, `HeadTop`) and the extras (`height`, `shoulder`, `radius`, `mass`).
5. Build. `REACH` names a planted foot that the leg cannot reach: lower the hips or shorten the stride. `slide_mm` has to stay near 0, `lowest_mm` lists what dips below the ground. `SEAM` names a clip that does not begin or end where its neighbour does, `SLIDE` a gait whose feet drag between two frames.
6. Add the name to `build.sh` and look at every clip with `stage.py`, from the side and in the play view.

Another kind of body needs its own module next to these.

## Gaits and shapes

- Each foot lands on a whole frame, and comes down from above: `four.drop` holds it high until one frame before. The game mixes two frames along a straight line, and a flat landing between frames drags the foot.
- When an animal lies down, `held` names its tail and its wings. Otherwise the floor carries it on the tip of its tail.
- While a body sinks, its feet stay planted. A leg goes limp only after the body lies low. `four.under` gives the turns for this change, and `rig.between` mixes the turns of folded legs.
- The first ring of a leg lies clearly inside the trunk, the second clearly outside. Otherwise corners show at the hip in a gallop. A leg ends inside its hoof or paw.
- A paint rule for a mirrored part uses `c[0] * n[0]`. The sign of `n[0]` alone gives the two sides different colors.
- Feathers that overlap in a folded wing lie in layers 1.25 mm apart.
