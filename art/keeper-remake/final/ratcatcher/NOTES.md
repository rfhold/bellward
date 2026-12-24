# Ratcatcher, final

`ratcatcher.glb` holds the final Ratcatcher (keeper-07), his fitted clothes and an explicit dye mask.
Each body region switches on its own.

**The game needs a loader change first.** The loader before stage 2R draws the whole index buffer and guesses dye from color.

## Changes from the approved model

- Jaw shadow: the ring of facets between underjaw and neck is now its own plane, `throat`. It takes the tone of the shadow around it, so the angular step is gone. The painted throat shadow is softer.
- Far lower lip: the short dark line was a sliver of cheek plane between the lip and the hollow below it. It now belongs to the hollow. One chin point (`s2'`) moved 2.5 painting pixels to match.
- Forehead: 27 freckles, placed and weighted from measurements of the painting.
- Bell and buckle: true brass, not dyed.
- Texture: alpha now holds the dye amount.

`same.py` proves that nothing else changed. Five head triangles have a new shape. All other shapes, weights and clips match the approved model exactly.

## Regions

The mesh extras record these ranges as `regions`. Each pair is the first index and the index count.

| Region | Loose | Fitted | Third state | Contents |
|---|---|---|---|---|
| base | 0, 3552 | none, always drawn | | head, arms, hidden wrist caps |
| torso | 3552, 3192 | 14376, 2376 | | tunic body, sleeves, cuffs, belt, bell |
| skirt | 6744, 1356 | 16752, 672 | `tucked` 19704, 432 | tunic below the belt, belt tail |
| hands | 8100, 2172 | empty | | hands and wrists |
| legs | 10272, 1200 | 17424, 2280 | | trousers and shins |
| feet | 11472, 1344 | empty | | own boots |
| hair | 12816, 1560 | empty | | hair and sideburns |

- The file has 6,712 triangles. The default draw uses indices 0 to 14375, which is 4,792 triangles.
- `hair_index_start` is 12816 and `hair_index_count` is 1560. Hair ends the loose block, not the file.
- The texture is 2048 x 3072 RGBA.
- Which state each item needs, and how regions join, is the same as in `../ferryman/NOTES.md`. The forearm splits about 91 cm above the ground.

## Dye mask

Alpha is 255 on tunic cloth and its lining, loose and fitted. It is 0 on everything else. Alpha is not opacity, and the material stays OPAQUE.
`DYE` in `paint.py` sets the amount per material. The cloth reference brightness is 0.284, linear.

## Arm size for armored sleeves (contract 5)

Largest outer radius in rest, in centimetres, square to the arm. "Own centre" is the radius of the arm itself. "Bone axis" is the radius measured from the bone line, which plates on a bone must clear.

| Place | Covered by | Left, own centre | Left, bone axis | Right, own centre | Right, bone axis |
|---|---|---|---|---|---|
| Mid upper arm | fitted sleeve | 4.9 | 5.6 | 4.9 | 5.3 |
| Elbow | fitted sleeve | 5.1 | 6.4 | 5.1 | 5.8 |
| Mid forearm | skin | 3.3 | 4.8 | 3.5 | 4.2 |
| Wrist | skin | 2.7 | 2.9 | 3.4 | 3.7 |

- The fitted sleeve ends just below the elbow, about 109 cm above the ground. The forearm is bare from there.
- The left arm sits up to 1.6 cm off its bone line at the elbow, mostly backward and outward.

## Room for full-leg greaves

`room.json` has every number, for the fitted torso, `tucked` and fitted legs in rest, idle and walk.

| Height | Half width | Front | Back |
|---|---|---|---|
| 92 cm | 15.1 | 10.9 | 10.7 |
| 95 cm | 14.2 | 11.7 | 10.7 |
| 98 cm | 14.0 | 12.4 | 10.8 |
| 101 cm | 13.7 | 15.4 | 10.5 |

The space left under a cuirass is not measured, because K01-K05 are being rebuilt.

## Armor placement

`armor-fit.json` holds the change for each item, on top of a plain bone-to-bone carry from Reed Cutter.
Offsets are in centimetres: outward for paired items, up, forward.

| Item | Scale | Offset |
|---|---|---|
| J03 | 1.01, 1, 1.215 | 0, 0, -1.4 |
| J05 | 1.01, 1, 1.175 | 0, 0, -0.2 |
| K07 | 1.03, 1, 1.1 | 0, 0, -0.4; sleeves 1.44, 1, 1.405, offset -4.5, 0, 1.5 |
| L07 | 0.96, 1, 1.04 | 0.2, 0, -0.2 |
| M04 | 1.005, 1, 1.005 | 0, 0, -2.1 |
| M03 | 1, 1, 1.01 | 0.1, 0, 0 |
| M01 | 1, 1, 1.06 | 0.1, 0, 0 |
| N01 | 1, 1, 1.07 | 0, -1.2, -1.5 |
| N02 | 1, 1, 1.1 | 0, -1.5, -1.5 |
| K01-K05 | pending | wait for the armored sleeves (contract 5) |
| L01-L05 | pending | wait for the full-leg files (contract 4) |

Tall boots flex at the ankle. The blend runs from Foot to Shin, 7 to 17 cm above the ground, as `wear.py` shows.

## Fit results

Each cell shows loose clothes, then fitted clothes: the most body triangles outside the armor in any sampled frame. The test samples every fourth frame.
Boots flex in every test. K07 is the file of 23 Dec 23:36, with the armpit closed.

| Test | Rest | Idle | Walk | Run | Crouch | Jump | Ragdoll |
|---|---|---|---|---|---|---|---|
| J03 | 30, 0 | 30, 0 | 30, 0 | 30, 0 | 30, 0 | 30, 0 | 30, 0 |
| J05 | 35, 0 | 35, 0 | 35, 0 | 35, 0 | 35, 0 | 35, 0 | 35, 0 |
| K07 | 190, 90 | 188, 90 | 201, 89 | 206, 96 | 261, 137 | 250, 179 | 281, 130 |
| L07 | 96, 0 | 95, 0 | 113, 0 | 172, 50 | 163, 71 | 155, 11 | 176, 50 |
| M04 | 438, 0 | 438, 0 | 440, 0 | 465, 25 | 486, 51 | 452, 12 | 461, 21 |
| M03 | 363, 0 | 363, 0 | 364, 0 | 387, 21 | 410, 33 | 377, 0 | 384, 15 |
| M01 | 395, 0 | 391, 0 | 393, 0 | 397, 18 | 412, 30 | 390, 0 | 417, 13 |
| N01 | 494, 0 | 494, 0 | 494, 0 | 504, 11 | 496, 3 | 495, 1 | 496, 4 |
| N02 | 388, 0 | 387, 0 | 387, 0 | 410, 20 | 403, 16 | 390, 3 | 401, 14 |
| K07 L07 M01 N01 | 1174, 90 | 1167, 90 | 1192, 89 | 1257, 166 | 1281, 227 | 1275, 180 | 1300, 193 |

- In rest and idle, no counted triangle can be seen from outside. In walk, one to three K07 sleeve triangles show in some frames. The other K07 hits lie hidden inside the jerkin.
- In run, crouch, jump and ragdoll, trouser cloth passes boot cuffs and L07 at the bent knee. The forearm passes the glove rim. The tunic sleeve shows at the K07 cuff in crouch.

## Limits

- K07 and L07 have no skin weights of their own. The test borrows them from the nearest fitted clothes.
- The flexing boot weights exist only in the test. The game must add them.
- The hole test covers all 48 mixes in rest, and 12 mixes each in one walk frame and one crouch frame. Of about 20,000 rays per mix, at most 2 meet a back face: one at the back of the hair, or two inside the loose skirt in crouch. Both parts are unchanged from the approved model.
- The hair has 7 small self-intersections in rest, also unchanged.
- A thin dark gap remains between ear and sideburn from some angles.

## Commands

- Rebuild the GLB and Blender file: `bash build.sh`
- Rebuild, then prove the changes, contract, dye mask, ranges and joins: `bash build.sh --check`
- Count clips through armor, test visibility, and measure room: `bash build.sh --keep --fit`
- Render the sheets: `bash build.sh --keep --sheets`

`--keep` skips the rebuild. Never render or test while a rebuild runs: the tone pass writes unfinished GLBs on the way.
`--sheets` takes about ten minutes. `shots.py` and `sheets.py` accept sheet names, so it can run in parts.
