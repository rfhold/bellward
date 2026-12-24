# Potter, final

`potter.glb` holds the final Potter, his fitted clothes and an explicit dye mask.
Each body region switches on its own.

**The game needs the stage 2R loader.** The earlier loader draws the whole index buffer and guesses dye from color.

## Changes from the approved model

- Eyelids: they meet fully after 15 mm of downward travel.
- Neckline: the dark notch is gone. It was tunic lining that came through the front cloth.
- Nostrils: larger, shallower and softer in color. They are still angular, with a thin lower lip on the near one.
- Bell: true brass.
- Texture: alpha now holds the dye amount.
- Clay stain: it takes no dye, so it stays clay colored on dyed cloth.
- Hidden caps close the forearms at the glove split.

`same.py` proves that the other parts did not change. Proportions, weights and clips match the approved model.

## Regions

The mesh extras record these ranges as `regions`. Each pair is the first index and the index count.

| Region | Loose | Fitted | Third state | Contents |
|---|---|---|---|---|
| base | 0, 4143 | none, always drawn | | head, neck, beard, arms, hidden wrist caps |
| torso | 4143, 3555 | 14274, 2496 | | tunic body, sleeves, belt, cord, bell, skin in the neck slit |
| skirt | 7698, 1872 | 16770, 576 | `tucked` 19626, 360 | tunic below the belt, stain, belt tail |
| hands | 9570, 2208 | empty | | hands and wrists |
| legs | 11778, 1152 | 17346, 2280 | | breeches and shins |
| feet | 12930, 1344 | empty | | own boots |
| hair | 14274, 0 | empty | | none, he is bald |

- The file has 6,662 triangles. The default draw uses indices 0 to 14273, which is 4,758 triangles.
- `hair_index_start` is 14274 and `hair_index_count` is 0. Hiding hair changes nothing.
- The texture is 2048 x 3072 RGBA, and the material is OPAQUE.

## Dye mask

Alpha is the dye amount, not opacity. It is 255 on the tunic, its lining and the neck cord, and 0 on everything else.
Skin, beard, brows, belt, bell, stain, breeches and boots take no dye.

- Preview formula, in linear color: `mix(texture, dye * brightness(texture) / reference, alpha)`.
- `reference` is 0.2862, the median brightness of the full-dye cloth.
- Tools must treat the image as channel packed. A tool that multiplies color by alpha turns skin black.
- Limit mipmaps to one or two levels. Facet cells have about 2.5 texels of padding.

`verify.py` finds no alpha on any undyed material. `sheets.py` compares six dyes, loose and fitted, front and back: no undyed pixel changes.

## Which state each item needs

| Item worn | States |
|---|---|
| Helmet | hair fitted |
| Chest armor K01-K05 | torso fitted, skirt fitted |
| Greaves L01-L05, trousers L06 and L07 | skirt `tucked`, legs fitted |
| Chest armor with greaves or trousers | torso fitted, skirt `tucked`, legs fitted |
| Boots | feet fitted, legs fitted |
| Gloves | hands fitted |

Use empty feet only with boots, empty hands only with gloves, and `tucked` only with greaves or trousers.

## Arm size for armored sleeves

These sizes come from the rest pose with the fitted torso. `arm.json` has every number.
Outer radius is the farthest surface from the bone line, so a sleeve centered on the bone must clear it.
Half width and half depth measure the arm itself. All values are centimetres, left then right.

| Place | Outer radius | Half width | Half depth | Surface |
|---|---|---|---|---|
| Mid upper arm | 7.3, 7.0 | 5.5, 5.5 | 6.6, 6.6 | fitted sleeve |
| Elbow | 8.8, 8.0 | 6.2, 6.7 | 6.8, 6.8 | fitted sleeve hem |
| Mid forearm | 7.6, 7.5 | 6.0, 6.2 | 5.7, 5.3 | bare skin |
| Wrist | 5.5, 5.8 | 4.2, 4.5 | 4.6, 4.5 | bare skin |

- The outer radius is larger than the half sizes because the arm does not sit centered on its bones.
- Mid upper arm, mid forearm and wrist grow by less than 0.1 cm in idle, walk, run and crouch. A bent elbow was not measured.
- The fitted sleeve ends at the elbow, about 111 cm above the ground. The bare forearm is the approved skin and always draws.
- `hands` starts at the glove split, just above the wrist.

## Room for full-leg greaves

`room.json` has every number. It covers the fitted torso, `tucked` and fitted legs in rest, idle and walk.
All values are centimetres from the body center line.

| Height | Half width | Front | Back |
|---|---|---|---|
| 92 | 18.8 | 13.8 | 11.0 |
| 95 | 17.0 | 14.8 | 10.6 |
| 98 | 16.9 | 18.1 | 10.1 |
| 101 | 18.8 | 18.5 | 10.6 |

- Keep a hard belt between 90 and 97 cm. Above that, the tunic tail and tie hang in front.
- From 50 to 83 cm the fitted thigh shifts by at most 0.5 cm in idle and walk.
- He stands unevenly. From the center line, the inner thigh is at 4.0 cm left and 2.9 cm right at 83 cm, and 4.7 and 3.6 cm at 74 cm.
- The space between this belt and the new chest armor still needs a test.

## Armor placement

`armor-fit.json` holds the change for each item, on top of a plain bone-to-bone carry from Reed Cutter.
Scale is across, up, and front to back. Offsets are centimetres: outward for paired items, up, forward.

| Item | Scale | Offset | Other |
|---|---|---|---|
| J03 | 1.28, 1.2, 1.2 | 0, -3.5, -2.1 | |
| J05 | 1.28, 1.2, 1.2 | 0, -5, -1.5 | |
| K01-K05 | pending | pending | wait for the armored sleeves, contract 5 |
| L01-L05 | pending | pending | wait for the full-leg files, contract 4 |
| K07 | 1.24, 1.2, 1.2 | 0, 0, -1 | sleeves 1.7, 1.16, 1.675, offset -4.5, 1, 2.1 |
| L07 | 1, 1, 1.06 | 0, 0, 0 | |
| M01 | 1.12, 1, 1.08 | -1, 0, -1 | yaw 23 degrees |
| M03 | 1.15, 1, 1.1 | -1, 0, 0.5 | yaw 23 degrees |
| M04 | 1.15, 1, 1.12 | 0, 0, -2.4 | yaw 17 degrees |
| N01 | 1.48, 1.05, 2.14 | -0.6, -3, -1.5 | |
| N02 | 1.48, 1.05, 2.26 | -1.6, 0, -3.5 | |

Tall boots flex at the ankle, from Foot to Shin, 7 to 17 cm above the ground. `wear.py` shows the weights.

## Fit results

Each cell shows loose clothes, then fitted clothes: the most body triangles outside the armor in any sampled frame.
The test samples every fourth frame. Boots flex in every test. The cloth outfit is K07, L07, M01 and N01.

| Test | Rest | Idle | Walk | Run | Crouch | Jump | Ragdoll |
|---|---|---|---|---|---|---|---|
| J03 | 0, 0 | 0, 0 | 0, 0 | 0, 0 | 0, 0 | 0, 0 | 0, 0 |
| J05 | 0, 0 | 0, 0 | 0, 0 | 0, 0 | 0, 0 | 0, 0 | 0, 0 |
| L07 | 374, 0 | 384, 0 | 489, 0 | 525, 55 | 613, 129 | 470, 15 | 516, 21 |
| M04 | 564, 0 | 563, 0 | 565, 0 | 581, 32 | 591, 64 | 570, 20 | 570, 31 |
| M03 | 509, 0 | 509, 0 | 513, 3 | 528, 28 | 543, 43 | 519, 18 | 516, 5 |
| N02 | 515, 0 | 515, 0 | 515, 0 | 526, 9 | 522, 6 | 516, 1 | 518, 3 |
| Cloth outfit | 1598, 105 | 1599, 105 | 1705, 105 | 1763, 169 | 1943, 268 | 1781, 171 | 1798, 145 |
| K01-K05, L01-L05 | pending | pending | pending | pending | pending | pending | pending |

- **Rest, idle and walk:** `seen.py` finds no counted triangle visible from outside in the 11 poses it checks.
  The 105 sleeve triangles are hidden inside the K07 armhole, and the 3 M03 triangles are hidden too.
- **Run, crouch, jump, ragdoll:** some cloth passes the boot cuffs and L07. In crouch a sleeve also shows through the K07 shoulder.
- **Belt under jerkin:** K07 and L07 were placed together so that the L07 belt stays inside the jerkin in rest and walk.
- **Tunic over helmet:** the tunic collar overlaps the back rim of J03 and J05. The count covers hair only, so it does not include this.

## Limits of the test

- The game itself was not run. Its bone math and dye were only simulated.
- K07 and L07 are one-piece cloth. The test gives them skin weights from the nearest fitted clothes. Their files have none.
- The flexing boot weights exist only in the test. The game must add them.
- The hole test covers 72 region mixes in rest, walk and crouch, and finds no gaps.
  In two rest mixes, 1 of about 24,000 rays meets a back face at the loose sleeve.
  In four crouch mixes, 11 to 21 of about 29,000 rays see inside the loose skirt. The approved shape does the same.

## Commands

Run these from this folder.

- Rebuild the GLB and Blender file: `bash build.sh`
- Rebuild, then prove the changes, contract, dye mask, ranges and joins: `bash build.sh --check`
- Count clips, test visibility, and measure room and arms: `bash build.sh --keep --fit`
- Render the sheets: `bash build.sh --keep --sheets`

`--keep` skips the rebuild. The sheets take about 9 minutes. To split them, pass set names to `shots.py` and `sheets.py`:
`fitted`, `dye`, `face`, `armor`, `walk`.
