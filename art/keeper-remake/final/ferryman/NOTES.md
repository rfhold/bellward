# Ferryman, final

`ferryman.glb` holds the final Ferryman, his fitted clothes and an explicit dye mask.
Each body region switches on its own.

**The game needs a loader change first.** The loader before stage 2R draws the whole index buffer and guesses dye from color.

## Changes from the approved model

- Eyes: a lower upper lid, squared irises, a softer pupil and no glint.
- Face: a stronger cheek plane and eye bag, and one unbroken shadow under the jaw.
- Bell and buckle: true brass.
- Fitted sleeves: slightly slimmer at the armpit.
- Texture: alpha now holds the dye amount.

`same.py` proves that nothing else changed. Proportions, weights and clips match the approved model exactly.

## Regions

The mesh extras record these ranges as `regions`. Each pair is the first index and the index count.

| Region | Loose | Fitted | Third state | Contents |
|---|---|---|---|---|
| base | 0, 4380 | none, always drawn | | head, arms, hidden wrist caps |
| torso | 4380, 3588 | 14736, 2496 | | tunic body, sleeves, belt, bell |
| skirt | 7968, 1440 | 17232, 576 | `tucked` 20088, 360 | tunic below the belt |
| hands | 9408, 2208 | empty | | hands and wrists |
| legs | 11616, 1152 | 17808, 2280 | | trousers and shins |
| feet | 12768, 1344 | empty | | own boots |
| hair | 14112, 624 | empty | | hair |

- The file has 6,816 triangles. The default draw uses indices 0 to 14735, which is 4,912 triangles.
- `hair_index_start` is 14112 and `hair_index_count` is 624. Hair ends the loose block, not the file.
- The texture is 2048 x 3072 RGBA.

## Dye mask

Texture alpha is the dye amount: 255 on tunic cloth and 0 on everything else. Alpha is not opacity, and the material stays OPAQUE.
The dye follows the material of each facet, not its color.

1. Give every facet a material name in `head.py`, `body.py` and `fitted.py`. Use separate names for cloth and for trim.
2. List each dyed material in `DYE` in `paint.py`, with an amount from 0 to 255. A material that is not listed gets 0.
3. Use 255 for tunic cloth and its lining, loose and fitted. Use a partial value only for trim that takes some dye.
4. Leave `atlas()` as it is. It keeps dyed and undyed facets in separate cells, so alpha cannot bleed between them.
5. Set `DYED` in `verify.py` to the parts that contain full-dye cloth.
6. In `sheets.py` and `shots.py`, change the file names, the concept path and the face crop.
7. Choose the true color for brass. The old color limits no longer apply.

`export.py` writes RGBA with `alphaMode` OPAQUE. Every later tool must treat the image as channel packed.
A tool that multiplies color by alpha turns skin black. `stage.packed()` prevents this in Blender.

Preview formula, in linear color, as `stage.dye()` applies it:

`mix(texture, dye * brightness(texture) / reference, alpha)`

`reference` is the median brightness of the full-dye cloth. The Ferryman's value is 0.2746.
The division keeps folds and shade, and it makes the median cloth equal to the dye color.
The game shader can use another formula, but it must use alpha as the mix amount.

If the game makes mipmaps, limit them to one or two levels. Facet cells have about 2.5 texels of padding.

### Proof that only cloth tints

- `bash build.sh --check` runs `verify.py`. It reads every texel that bilinear filtering can reach, for each material.
  It fails if skin, hair, belt, brass, trousers or boots have any alpha above 0, or if color under alpha 0 is lost.
- The same command runs `check.py`. It imports the GLB into a clean scene and compares alpha and color with the source atlas.
- `bash build.sh --keep --sheets` renders six dyes, front and back, loose and fitted. It fails if an undyed pixel changes by more than 1 of 255.
  The measured change is 0. This test turns off bounced light, because light from dyed cloth tints nearby skin in a real scene.

## Which state each item needs

| Item worn | States |
|---|---|
| Helmet | hair fitted |
| Cuirass | torso fitted, skirt fitted |
| Greaves L01-L05, full leg | skirt `tucked`, legs fitted |
| Cloth trousers L06, L07 | skirt `tucked`, legs fitted |
| Cuirass with greaves or trousers | torso fitted, skirt `tucked`, legs fitted |
| Boots | feet fitted, legs fitted |
| Gloves | hands fitted |

- `tucked` always wins over the fitted skirt.
- Greaves and trousers keep the own boots unless boots are worn.
- Use empty feet only with boots, empty hands only with gloves, and `tucked` only with greaves or trousers.
- Boots need fitted legs because the loose trousers pass through the boot cuffs.

## Room for full-leg greaves

`room.json` has every number. It covers the fitted torso, `tucked` and fitted legs in rest, idle and walk.
The current L01-L05 files took no part in this test.

| Height | Waist band must clear: half width, front, back | Least space under K03 | Least space under K05 |
|---|---|---|---|
| 92-93 cm | 19.4, 12.9, 14.1 | 6.7 | 6.2 |
| 95-96 cm | 17.7, 13.5, 14.1 | 5.2 | 5.6 |
| 98-99 cm | 17.6, 15.9, 14.2 | 3.1 | 4.8 |
| 101-102 cm | 19.8, 16.2, 15.1 | 1.9 | 2.0 |

All values are centimetres, measured from the body centre line or outward from the clothes.

- `tucked` with fitted legs is slim enough for a hard waist band and hard thigh plates.
- With a cuirass, keep the band at 90 to 99 cm. Keep belt and padding together under 3 cm thick.
- The tunic tail widens to 19.8 cm above 100 cm and hangs over the band. Do not raise the band into it.
- Rigid thigh and shin plates fit well. From 50 to 83 cm the fitted thigh shifts by at most 0.7 cm in idle and walk.
- Between the thighs, plates and padding have about 3.7 cm per leg at 83 cm and 4.4 cm at 74 cm.
- K03 and K05 over L07 show no body in rest, idle and walk. The L07 belt is about 4 cm proud in front, so its rim cuts the cuirass edge.

## Join method

Regions overlap as closed shells. They share no border loops.

- The fitted torso has a tail that covers the top edge of every skirt state.
- The fitted legs continue down inside the own boots and end about 13 cm above the ground.
- The forearm splits about 91 cm above the ground. A cap closes it inside the glove cuff.

## Armor placement

`armor-fit.json` holds the change for each item, on top of a plain bone-to-bone carry from Reed Cutter.
Scale is across, up, and front to back, in the item's own axes. Offsets are in centimetres: outward for paired items, up, forward.

| Item | Scale | Offset | Other |
|---|---|---|---|
| J03 | 1.2 | 0, -3.5, -3.1 | |
| J05 | 1.2 | 0, -5, -3.5 | |
| K03 | 1.2 | 0, 0, -3.5 | pauldrons 1.2, offset -2, 0, 0 |
| K05 | 1.2, 1.2, 1.24 | 0, 0, -3.2 | pauldrons 1.32, offset -2, 1.5, -1.5 |
| L03, L05 | pending | pending | wait for the full-leg files |
| M04 | 1.15, 1, 1.12 | 0, 0, 0.6 | yaw 17 degrees |
| M03 | 1.15, 1, 1.1 | 0, 0, 1 | yaw 23 degrees |
| M01 | 1.12, 1, 1.08 | 0, 0, 1 | yaw 23 degrees |
| N01, N02 | 1.48, 1.05, 2.1 | -0.6, 0, 0 | |
| K07 | 1.3, 1.2, 1.2 | 0, 0, -3 | sleeves 1.7, 1.1, 1.55, offset -3, 0, 3.6 |
| L07 | 1.06, 1, 1.06 | 0, 0, -2 | |

Tall boots flex at the ankle. The blend runs from Foot to Shin, 7 to 17 cm above the ground, as `wear.py` shows.

## Fit results

Each cell shows loose clothes, then fitted clothes.
The count is the most body triangles outside the armor in any sampled frame. The test samples every fourth frame.
Boots flex in every test. `fit.json` has every count, including armor against armor.

| Test | Rest | Idle | Walk | Run | Crouch | Jump | Ragdoll |
|---|---|---|---|---|---|---|---|
| J03 | 46, 0 | 46, 0 | 46, 0 | 46, 0 | 46, 0 | 46, 0 | 46, 0 |
| J05 | 3, 0 | 3, 0 | 3, 0 | 3, 0 | 3, 0 | 3, 0 | 3, 0 |
| K03 | 121, 0 | 125, 0 | 120, 0 | 156, 0 | 222, 15 | 184, 1 | 185, 2 |
| K05 | 341, 0 | 342, 0 | 344, 0 | 406, 4 | 468, 22 | 437, 19 | 429, 19 |
| K03 over L07 | 462, 0 | 470, 0 | 490, 0 | 499, 50 | 645, 101 | 505, 20 | 552, 14 |
| K05 over L07 | 682, 0 | 687, 0 | 712, 0 | 741, 50 | 877, 101 | 739, 20 | 782, 24 |
| M04 | 500, 0 | 501, 0 | 501, 0 | 508, 26 | 517, 54 | 501, 13 | 501, 26 |
| M03 | 429, 0 | 427, 1 | 430, 1 | 439, 23 | 451, 32 | 434, 8 | 432, 6 |
| N02 | 579, 0 | 579, 0 | 580, 0 | 585, 4 | 581, 1 | 580, 0 | 580, 0 |
| Steel without greaves | 667, 0 | 672, 0 | 667, 0 | 706, 26 | 784, 68 | 727, 13 | 731, 28 |
| Adamant without greaves | 344, 0 | 345, 0 | 347, 0 | 409, 4 | 471, 22 | 440, 19 | 432, 19 |
| Cloth outfit | 1496, 60 | 1502, 61 | 1541, 63 | 1572, 127 | 1773, 213 | 1603, 108 | 1585, 99 |
| L03, L05 | pending | pending | pending | pending | pending | pending | pending |

### What stays visible in rest, idle and walk

- **M03** shows one trouser triangle at the cuff, in idle and walk.
- **K07** counts 60 to 63 sleeve triangles. One to four of them are visible in the armpit slit in the frames checked.
  The slit is an opening in the K07 mesh. A slimmer sleeve removed only a few hits, so the full fix belongs in K07.

### What stays visible in the other clips

- Boots: trouser cloth passes the cuff when the knee and ankle bend.
- Cuirasses: the fitted skirt passes the lower edge, by at most 22 triangles in crouch. In ragdoll, 11 torso triangles pass K05.
- Cuirasses over L07: up to 50 leg triangles in run, and 70 leg and 31 torso triangles in crouch.
- N02: at most 4 forearm triangles in run.

## Limits of the test

- K07 and L07 are one-piece cloth. The test gives them skin weights from the nearest fitted clothes. Their files have no such weights.
- The flexing boot weights exist only in the test. The game must add them.
- The hole test covers all 48 mixes in rest, and 12 mixes each in one walk frame and one crouch frame.
- In crouch, 2 or 3 of about 31,000 rays reach the inside of the loose skirt. The approved shape does the same.

## Repeat for another Keeper

1. Copy these scripts into a new folder. Keep the approved folder unchanged.
2. Replace `model.py`, `body.py`, `head.py`, `rig.py` and `action.py` with that Keeper's own scripts.
3. List the Keeper's loose parts by region in `export.py`. Keep hair last in the loose block.
4. Find the wrist ring inside the glove cuff. Set the split there in `wrist()`.
5. Measure the plain body inside the clothes. Set the ring sizes in `torso()`, `sleeves()`, `skirt()`, `legs()` and `tucked()`.
6. Solve the clips on the loose body only, so the approved motion stays the same.
7. Start from this `armor-fit.json`, then tune scale before offset.
8. Follow the steps under "Dye mask".
9. In `same.py`, set `SHAPE` and `COLOUR` to the parts that your fixes change.
10. Run `bash build.sh --check --fit --sheets`. Look at every sheet at full size.
11. Inspect the neck base, glove rims and armpits up close. Small faults there do not show on the sheets.

Differences to expect:

- A long dress or apron needs its own `skirt` states. A slit or a long hem also changes the tail that covers the skirt.
- Long hair can hang below a helmet. Split it so that only the part under the helmet hides.
- Bags, tools and scarves need a region decision: keep them, or hide them with the torso.
- A slimmer Keeper needs smaller scales. The Ferryman needs about 1.2 because he is broad.
- When the full-leg greaves are final, fit them as L07 is fitted: origin at Hips, `tucked`, legs fitted.

## Commands

Run these from this folder.

- Rebuild the GLB and Blender file: `bash build.sh`
- Rebuild, then prove the changes, contract, dye mask, ranges and joins: `bash build.sh --check`
- Count clips through armor, test visibility, and measure room for greaves: `bash build.sh --keep --fit`
- Render the sheets: `bash build.sh --keep --sheets`

`--keep` skips the rebuild. The first build must run without it.
