# Animals

Each animal is one script, `KIND/build.py`, that writes `KIND/KIND.glb`: shape, skeleton, anchors and ten clips. `./build.sh` builds all, `./build.sh sheep` one. The same script gives the same bytes. The GLB files are not in Git.

## Shared kit, `_kit`

Metres and axes as in glTF: +X the animal's left, +Y up, +Z forward.

| File | Holds |
| --- | --- |
| `shape.py` | rings, tubes and closed shells with a color per facet and weights per ring |
| `rig.py` | skeleton, poses, legs that reach a point on the ground |
| `motion.py` | curves and the path of a foot |
| `four.py` | legs, hooves and the ten clips of animals on four hooves |
| `bird.py` | legs, wings, neck and the ten clips of birds |
| `finish.py` | poses all clips, tests them, prints one `CLIP` line each |
| `pack.py` | writes the GLB |
| `stage.py`, `film.sh` | pictures and films of the clips |

## Add an animal

1. Copy the closest `build.py`. Set the joints `J`: keep the names, move the places. The rest pose stands on y = 0.
2. Change the rings of each part. `paint` returns the color and 1 where a team color may tint, otherwise 0. Give parts that cut into each other different names, so that `check.py` can measure each one.
3. Set `Style`: size, stride, frames, share of the cycle on the ground, lift. For a hoofed animal also the grazing neck and the lying neck.
4. Set the anchors (`Cast.L`, `Cast.R`, `Mouth`, `Back`, `HeadTop`) and the extras (`height`, `shoulder`, `radius`, `mass`).
5. Build. `REACH` names a planted foot that the leg cannot reach: lower the hips or shorten the stride. `slide_mm` has to stay near 0, `lowest_mm` lists what dips below the ground.
6. Add the name to `build.sh` and look at every clip with `stage.py`, from the side and in the play view.

Another kind of body, such as a snake, needs its own module next to `four.py` and `bird.py`.
