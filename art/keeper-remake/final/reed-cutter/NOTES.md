# Reed Cutter, final

`reed-cutter.glb` holds the final Reed Cutter, her fitted clothes and an explicit dye mask.
Each body region switches on its own.

**The game must draw by region and read dye from alpha.** A loader that draws the whole index buffer shows every clothing state at once.

GLB sha256: `518489c81dcbca8e207b8059951402ac8ed0f32eb238125e71ba816e484bc88d`. A second full build gave the same hash.

## Changes from the approved model

- Eyes: the socket planes sit closer to the cheek tone, so their edges are softer.
- Mouth: the dark block under the lip now matches the skin around it.
- Upper lip and chin: the straight shadow edge now has a half-lit step beside it.
- Far shoulder: the top of the far sleeve sits lower, under the shoulder seam.
- Bell: true brass.
- Texture: alpha now holds the dye amount.

The straight edges came from the shape of the face, not from the texture. The face forms a ridge at the midline, and its far side turns away from the key light.
`HALF` in `rig.py` turns the painted normals beside that ridge. The face shape did not change.

`same.py` shows what else stayed the same. Only the sleeves and the hidden wrist caps have new shapes. All animation curves match the approved model byte for byte.

## Regions

The mesh extras record these ranges as `regions`. Each pair is the first index and the index count.

| Region | Loose | Fitted | Third state | Contents |
|---|---|---|---|---|
| base | 0, 4008 | none, always drawn | | head, neck, arms, hidden wrist caps |
| torso | 4008, 3528 | 15096, 2376 | | tunic body, collar, sleeves, belt, bell |
| skirt | 7536, 1500 | 17472, 672 | `tucked` 20424, 432 | tunic below the belt |
| hands | 9036, 2136 | empty | | hands and wrists |
| legs | 11172, 1392 | 18144, 2280 | | breeches and shins |
| feet | 12564, 1344 | empty | | own boots |
| hair | 13908, 1188 | empty | | hair |

- The file has 6,952 triangles. The default draw uses indices 0 to 15095, which is 5,032 triangles.
- `hair_index_start` is 13908 and `hair_index_count` is 1188. Hair ends the loose block, not the file.
- The texture is 2048 x 3072 RGBA.

## Dye mask

Texture alpha is the dye amount: 255 on tunic cloth, collar trim and lining, loose and fitted. It is 0 on everything else.
Alpha is not opacity, and the material stays OPAQUE. Treat the image as channel packed, and use at most two mip levels.

- `verify.py` reads every texel that bilinear filtering can reach. It fails if an undyed material has alpha or lost its color.
- `check.py` imports the GLB into a clean scene. Alpha, color under alpha 0 and region ranges survive.
- `dye.jpg` shows six dyes, front and back, loose and fitted. The largest change on an undyed pixel is 0.
  That test turns off bounced light.

`../ferryman/NOTES.md` gives the preview formula.

## Which state each item needs

| Item worn | States |
|---|---|
| Helmet | hair fitted |
| Chest armor K01-K05 | torso fitted, skirt fitted |
| K07 jerkin | torso fitted, skirt fitted |
| Greaves L01-L05, trousers L07 | skirt `tucked`, legs fitted |
| Chest item with greaves or trousers | torso fitted, skirt `tucked`, legs fitted |
| Boots | feet fitted, legs fitted |
| Gloves | hands fitted |

- `tucked` always wins over the fitted skirt.
- Use `tucked` only with greaves or trousers. Use empty hands only with gloves, and empty feet only with boots.

## Room for the new chest armor: arms

All values are centimetres in the rest pose. `room.json` has the same numbers under `arm`.
Largest radius is the distance from the straight bone line to the farthest surface point.
Half width is across the body and half depth is front to back, both from the center of the arm.

| Place | Surface | Left: largest radius | Right: largest radius | Half width, half depth |
|---|---|---|---|---|
| Mid upper arm | fitted sleeve | 5.2 | 6.1 | 3.9, 4.6 |
| Elbow | fitted sleeve | 5.8 | 6.2 | 4.7, 5.2 |
| Mid forearm | skin | 4.2 | 3.9 | 2.9 to 3.1, 3.6 |
| Wrist | skin | 3.5 | 4.5 | 3.0 to 3.4, 2.3 to 2.5 |

- The arms do not sit exactly on the bone line. The right upper arm sits 1.5 cm forward and 0.8 cm toward the body.
- A plate centered on the arm needs the half width and half depth. A plate centered on the bone needs the largest radius.
- The fitted sleeve ends just below the elbow, about 108 cm above the ground. The forearm below it is bare skin.
- The sleeve is widest at its cuff. It must clear the forearm there, or skin shows through.

## Room for full-leg greaves

`room.json` covers the fitted torso, `tucked` and fitted legs in rest, idle and walk. No greaves or cuirass took part.

| Height | Waist band must clear: half width, front, back |
|---|---|
| 89 cm | 15.3, 10.1, 10.3 |
| 92 cm | 15.1, 10.7, 10.3 |
| 95 cm | 14.2, 11.4, 10.2 |
| 98 cm | 13.9, 12.1, 10.0 |
| 101 cm | 13.6, 12.7, 9.9 |
| 104 cm | 13.3, 15.0, 9.3 |

- The waist is slim enough for a hard belt. Keep the band below 102 cm, because the belt ties hang in front above that.
- The space under a cuirass is unknown until the new K01-K05 are final.

## Armor placement

`armor-fit.json` holds the change for each item, on top of a plain bone-to-bone carry.
Scale is across, up, and front to back. Offsets are in centimetres: outward for paired items, up, forward.

| Item | Scale | Offset | Other |
|---|---|---|---|
| J03 | 1.01, 1, 1.2 | 0, 0, -1.4 | |
| J05 | 1.01, 1, 1.19 | 0, 0, -0.2 | |
| K01-K05 | pending | pending | wait for the armored sleeves, contract 5 |
| L01-L05 | pending | pending | wait for the full-leg files, contract 4 |
| M04 | 1.12, 1, 1.24 | -0.15, 0, -0.1 | |
| M03 | 1.09, 1, 1.1 | -1.1, 0, 1.2 | |
| M01 | 1.06, 1, 1.06 | -0.5, 0, 0 | |
| N01 | 1.13, 1, 1.26 | -0.1, -0.1, -0.1 | |
| N02 | 1.15, 1, 1.33 | -0.1, -0.1, -0.1 | |
| K07 | 1.02, 1.02, 1.06 | 0, 0.4, -1.2 | sleeves 1.74, 1, 1.5, offset -5.8, 0, 2; provisional |
| L07 | 1.02, 0.98, 1.03 | 0.4, 0, 0 | |

Tall boots flex at the ankle. The blend runs from Foot to Shin, 7 to 17 cm above the ground, as `wear.py` shows.

## Fit results

Each cell shows loose clothes, then fitted clothes.
The count is the most body triangles outside the armor in any sampled frame. The test samples every fourth frame.
Boots flex in every test. `fit.json` has every count, including armor against armor.

| Test | Rest | Idle | Walk | Run | Crouch | Jump | Ragdoll |
|---|---|---|---|---|---|---|---|
| J03 | 130, 0 | 130, 0 | 130, 0 | 130, 0 | 130, 0 | 130, 0 | 130, 0 |
| J05 | 78, 0 | 78, 0 | 78, 0 | 78, 0 | 78, 0 | 78, 0 | 78, 0 |
| L07 | 155, 1 | 155, 1 | 173, 1 | 214, 29 | 198, 24 | 217, 1 | 221, 5 |
| K07 | 76, 85 | 71, 83 | 73, 90 | 90, 104 | 111, 110 | 111, 133 | 141, 128 |
| M04 | 444, 0 | 444, 0 | 444, 0 | 458, 23 | 473, 37 | 448, 0 | 454, 8 |
| M03 | 440, 0 | 440, 0 | 440, 0 | 450, 14 | 459, 19 | 440, 0 | 441, 2 |
| N02 | 579, 0 | 579, 0 | 579, 0 | 604, 25 | 594, 15 | 584, 5 | 589, 10 |
| N01 | 619, 0 | 619, 0 | 619, 0 | 633, 14 | 628, 9 | 619, 0 | 625, 6 |
| J03 L07 M04 N02 | 1291, 1 | 1291, 1 | 1309, 1 | 1372, 70 | 1346, 72 | 1358, 6 | 1359, 12 |
| J05 L07 M03 N01 | 1275, 1 | 1275, 1 | 1293, 1 | 1345, 53 | 1318, 49 | 1336, 1 | 1341, 8 |
| K07 L07 M01 N01 | 1245, 82 | 1238, 80 | 1254, 87 | 1316, 147 | 1299, 158 | 1324, 136 | 1324, 136 |
| K01-K05, L01-L05 | pending | pending | pending | pending | pending | pending | pending |

### What stays visible in rest, idle and walk

- **K07** shows 1 to 10 sleeve triangles in the walk frames checked, near the armpit and sleeve opening. Rest and idle show none.
  Most counted triangles lie inside the jerkin, where nobody can see them.
- **L07** counts one leg triangle at the hem. No tested view shows it.
- **L07 without a chest item** leaves a dark open ring at the waist. The waistband is much wider than her waist.
- Boots poke through the L07 hem in walk. That is armor against armor, not body.

### What stays visible in the other clips

- Boots and L07: leg cloth passes the cuff or hem when the knee bends, mostly in run and crouch.
- Gloves: forearm skin passes the cuff, by at most 25 triangles in run.

## K07 changed during this work

`G/models/K07/K07.glb` was replaced at 23:36 on 23 December, with new armpit gussets.
Its placement was set on the older file. The counts and sheets here use the new file, sha256 `db5f9fa2...`.
Rerun the fit when stage 1C is final.

## Limits of the test

- K07 and L07 have no skin weights in their files. The test borrows weights from the nearest fitted clothes.
- The flexing boot weights exist only in the test. The game must add them.
- The hole test covers all 48 mixes in rest, and 12 mixes each in one walk frame and one crouch frame. No mix has a gap.
- In rest, at most 17 of about 25,000 rays reach the inside of the skirt hem or the hair. The worst crouch mix has 22.
  The rest hits on the default figure match the approved model exactly. The walk and crouch hits were not compared with it.
- The skirt stretches up to 4.27 times at the hem in Running, as in the approved model.

## Commands

Run these from this folder.

- Rebuild the GLB and Blender file: `bash build.sh`
- Rebuild, then prove the changes, contract, dye mask, ranges and joins: `bash build.sh --check`
- Count clips through armor, test visibility, and measure room: `bash build.sh --keep --fit`
- Render the sheets: `bash build.sh --keep --sheets`

`--keep` skips the rebuild. The first build must run without it.
The sheets can take over ten minutes. `shots.py` and `sheets.py` accept set names, such as `face` or `dye`, to render one sheet at a time.

`build.sh` runs `calibrate.py` twice to match each face plane to the painting. The softer face tones come after that, through `export.py --final`.
