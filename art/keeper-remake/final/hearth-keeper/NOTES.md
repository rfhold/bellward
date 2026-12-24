# Hearth Keeper, final

`hearth-keeper.glb` holds the final Hearth Keeper (keeper-08), her fitted clothes and an explicit dye mask.
Each body region switches on its own. The file md5 is `887e197037586440fdf22424eb250dc8`.

**The game needs the same loader change as for the Ferryman.** It must draw by region and read the dye amount from texture alpha.

## Changes from the approved model

- Shut eyelids: every lid point now stops on the lower rim, so the dark gap is gone. A lid bone travels 1.95 cm to shut.
- Near eye: the upper lid is lower and the lower lid is higher, so the open eye is narrower.
- Hair: fewer and larger clumps cover the back and right side.
- Shin: the painted shade under the trouser hem is much weaker, so the hard band is gone.
- Neck: the red plane now has the plain skin color.
- Bell: true brass, with no dye.
- Tunic: 9 of 150 corners moved. They belong to the right sleeve lining and one corner behind the belt, where the approved mesh cut itself.

`same.py` proves that all other shapes, weights and normals match the approved model. All six clips are byte-identical.
The fall settles on the head, so `export.py` solves the clips with the approved curls in `approved-hair.npz`.

## Regions

The mesh extras record these ranges as `regions`. Each pair is the first index and the index count.

| Region | Loose | Fitted | Third state | Contents |
|---|---|---|---|---|
| base | 0, 2952 | none, always drawn | | head, arms, hidden wrist caps |
| torso | 2952, 2274 | 10800, 2496 | | tunic body, sleeves, belt, bell |
| skirt | 5226, 1380 | 13296, 672 | `tucked` 16248, 432 | tunic below the belt, belt tail |
| hands | 6606, 984 | empty | | hands and wrists |
| legs | 7590, 1056 | 13968, 2280 | | trousers and shins |
| feet | 8646, 1344 | empty | | own boots |
| hair | 9990, 810 | empty | | hair |

- The file has 5,560 triangles. The default draw uses indices 0 to 10799, which is 3,600 triangles.
- `hair_index_start` is 9990 and `hair_index_count` is 810. Hair ends the loose block, not the file.
- The texture is 2048 x 3072 RGBA. The material stays OPAQUE.
- The states for each item match the table in `../ferryman/NOTES.md`. Chest armor needs torso fitted.

## Dye mask

Texture alpha is the dye amount: 255 on tunic cloth and its lining, and 0 on everything else.
The preview formula is the Ferryman's. The reference brightness for this Keeper is 0.2708.
The six test dyes changed no undyed texel and no undyed pixel.

## Arm size for the new chest armor

`room.json` has these numbers for rest, idle and walk. All values are centimetres, across the bone.
They cover the fitted sleeve, and the bare arm where the sleeve ends. The larger arm decides each value.

| Place | Largest radius from the middle of the arm | Largest radius from the bone line, right / left | Half widths |
|---|---|---|---|
| Mid upper arm | 5.9 | 6.2 / 6.0 | 5.1, 5.7 |
| Elbow | 5.8 | 6.2 / 6.1 | 4.9, 5.6 |
| Mid forearm | 6.1 | 6.8 / 8.5 | 5.1, 6.1 |
| Wrist | 4.2 | 5.2 / 5.6 | 3.5, 4.0 |

- The left forearm lies off its bone line. A plate centred on the bone needs 8.5 cm there, but a plate centred on the arm needs 6.1 cm.
- The fitted sleeve ends about 99 cm above the ground, near mid forearm. Bare skin continues to the wrist.
- Armor sleeves must cover that skin, or they must meet the glove cuff.

## Room for full-leg greaves

`room.json` lists every height for the waist, thighs and shins. The body needs this space in rest, idle and walk:

| Height | Right, left | Front | Back |
|---|---|---|---|
| 92 cm | 18.0, 20.6 | 16.5 | 11.5 |
| 95 cm | 16.3, 18.0 | 17.5 | 11.4 |
| 98 cm | 16.1, 17.9 | 21.5 | 11.2 |
| 101 cm | 18.2, 19.8 | 21.9 | 12.4 |

Her belly lies far forward, so waist bands need more depth than on other Keepers.

## Armor placement

`armor-fit.json` holds the change for each item, on top of a plain bone-to-bone carry from Reed Cutter.
Scale is across, up, and front to back. Offsets are in centimetres: outward for paired items, up, forward.

| Item | Scale | Offset | Other |
|---|---|---|---|
| J03 | 1.14 | 0, -2.5, -3 | |
| J05 | 1.12 | 0, -3.5, -3 | |
| K01-K05 | pending | pending | wait for the armored sleeves |
| L01-L05 | pending | pending | wait for the full-leg fit |
| K07 | 1.14, 1.09, 1.6 | 0.7, 1.5, -3 | sleeves 1.95, 1.05, 1.85, offset -4.5, 0, 2.7 |
| L07 | 1.07, 0.96, 1.36 | 0.4, 0.5, 2.4 | |
| M01 | 1.2, 1, 1.12 | -0.6, 0, 1 | yaw 20 degrees |
| M03 | 1.25, 1, 1.18 | -1.2, 0, 0.5 | yaw 15 degrees |
| M04 | 1.15, 1, 1.12 | 0, 0, 0.6 | yaw 17 degrees |
| N01 | 1.65, 1, 2.35 | -0.8, -0.5, -0.8 | |
| N02 | 1.72, 0.95, 2.4 | -1.4, -0.4, -1.2 | |

K07 and L07 have no left or right side, so their first offset moves the whole item to her left.
The K07 fit uses the file with armpit gussets, md5 `0eae755e3c5f20ddf3015132a1f5f4e0`. If stage 1C changes that file, run `--fit` again.
`fit.py` does not treat a gusset as a sleeve plate, because the arm passes through that web by design.

## Fit results

Each cell shows loose clothes, then fitted clothes.
The count is the most body triangles outside the armor in any sampled frame. The test samples every fourth frame.
Boots flex from Foot to Shin, 7 to 17 cm above the ground. `fit.json` has every count.

| Test | Rest | Idle | Walk | Run | Crouch | Jump | Ragdoll |
|---|---|---|---|---|---|---|---|
| J03 | 153, 0 | 153, 0 | 153, 0 | 153, 0 | 153, 0 | 153, 0 | 153, 0 |
| J05 | 137, 0 | 137, 0 | 137, 0 | 137, 0 | 137, 0 | 137, 0 | 137, 0 |
| K07 | 78, 2 | 76, 2 | 85, 3 | 89, 34 | 192, 128 | 106, 72 | 137, 136 |
| L07 | 254, 0 | 257, 0 | 275, 0 | 290, 46 | 363, 127 | 288, 10 | 288, 5 |
| K07 over L07 | 305, 2 | 307, 2 | 338, 3 | 356, 80 | 456, 197 | 365, 73 | 365, 137 |
| M01 | 414, 0 | 414, 0 | 415, 0 | 428, 19 | 426, 28 | 414, 0 | 416, 0 |
| M03 | 422, 0 | 422, 0 | 422, 0 | 445, 22 | 451, 34 | 438, 3 | 422, 0 |
| M04 | 528, 0 | 526, 0 | 527, 0 | 541, 24 | 542, 38 | 528, 11 | 527, 6 |
| N01 | 228, 0 | 228, 0 | 228, 0 | 232, 4 | 230, 2 | 228, 0 | 228, 0 |
| N02 | 214, 0 | 214, 0 | 214, 0 | 220, 6 | 220, 6 | 216, 2 | 217, 3 |
| Cloth outfit | 930, 2 | 931, 2 | 961, 3 | 983, 94 | 1090, 219 | 986, 73 | 989, 137 |
| K01-K05, L01-L05 | pending | pending | pending | pending | pending | pending | pending |

- In rest, idle and walk, only K07 has any count: 2 or 3 sleeve triangles. `seen.py` found none of them visible from outside.
- J03 also lists 18 head skin triangles outside the helm. The counts above exclude head skin, and the sheet shows none.
- In crouch, up to 104 sleeve and 24 torso triangles pass K07, and up to 43 leg triangles pass L07.
- The tunic body also passes the L07 waistband in crouch, by up to 83 triangles.

## Known weaknesses

- Gloves, K07 sleeves and jerkin depth need large scales. Their shapes look broad on her.
- The wide glove cuff shows a dark space round the wrist from above.
- The fitted sleeves meet the torso in a visible crease at the back of the shoulder. Current armor hides it.
- In crouch, some rays from below meet the inside of the loose skirt. The approved model has the same fault at the same points.
- In rest, 1 of 21,311 rays grazes the back of the approved belt buckle.

## Limits of the test

- K07 and L07 have no skin weights. The test borrows weights from the nearest fitted clothes.
- The flexing boot weights exist only in the test. The game must add them.
- The hole test covers all 48 mixes in rest, and 12 mixes each in one walk frame and one crouch frame.
- Nobody tested this file in the game.

## Commands

Run these from this folder.

- Rebuild the GLB and Blender file: `bash build.sh`
- Rebuild, then prove the changes, contract, dye mask, ranges and joins: `bash build.sh --check`
- Count clips through armor, test visibility, and measure arms and waist: `bash build.sh --keep --fit`
- Render the sheets: `bash build.sh --keep --sheets`

`--keep` skips the rebuild. The first build must run without it.
