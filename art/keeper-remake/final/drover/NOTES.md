# Drover, final

`drover.glb` holds the final Drover, her fitted clothes and an explicit dye mask.
Each body region switches on its own. The method is the same as in `../ferryman/NOTES.md`; this file records what is hers.

**The game needs the region loader and alpha dye from stage 2R first.**

## Changes from the approved model

- Eyes: white sclera. The raised pupil disc is gone, so the iris is one dark shape with no edge or glint.
- Lips: the lower lip and the plane under it now sit close to the chin's shading, without the hard block.
- Hairline: one hidden-side forehead point moved 0.49 cm along the painter's sight line. The notch is gone and the painted outline is the same.
- Jaw: the strip under the near jaw is one even shade, without the orange line.
- Bell and strap: true brass, (206, 158, 78).
- Texture: alpha now holds the dye amount.

`same.py` proves that nothing else changed. Weights, normals and colors of all other parts match the approved model, and every animation curve is byte-identical.
The default draw has 3,804 triangles instead of 3,884: the two pupil discs left, and two hidden wrist caps came in.

`tones.npz` freezes the approved, calibrated colors. The build reads it instead of running the calibration again.

## Regions

The mesh extras record these ranges as `regions`. Each pair is the first index and the index count.

| Region | Loose | Fitted | Third state | Contents |
|---|---|---|---|---|
| base | 0, 3072 | none, always drawn | | head, ears, forearms, hidden wrist caps |
| torso | 3072, 2634 | 11412, 2496 | | tunic body, sleeves, belt, bell, neckline cord |
| skirt | 5706, 1368 | 13908, 864 | `tucked` 17052, 576 | tunic below the belt, belt tail |
| hands | 7074, 1248 | empty | | hands and wrists |
| legs | 8322, 1440 | 14772, 2280 | | breeches and shins |
| feet | 9762, 960 | empty | | own boots |
| hair | 10722, 690 | empty | | hair cap and the whole bun |

- The file has 5,876 triangles. The default draw uses indices 0 to 11411, which is 3,804 triangles.
- `hair_index_start` is 10722 and `hair_index_count` is 690. Hair ends the loose block, not the file.
- The texture is 2048 x 3072 RGBA.
- The scalp is complete under the hair, so a closed helmet hides the cap and the bun together.

## Dye mask

Alpha is 255 on the tunic, its lining and the neckline cord, loose and fitted. It is 0 on skin, eyes, hair, belts, brass, breeches and boots.
The material stays OPAQUE. The steps and the preview formula are in the Ferryman notes. Her `reference` brightness is 0.2188.

`verify.py` reads every texel that bilinear filtering can reach. `check.py` compares alpha and color after a clean import.
In `dye.jpg`, six dyes change no undyed pixel, front or back, loose or fitted. That sheet turns off bounced light.

## Arm radius for sleeved chest armor

Centimetres from the bone line, with the fitted torso. The values are the same in rest, idle and walk to within 0.2 cm.
"Outer" is the farthest point and "mean" the average round the arm. The arm is not centred on the bone, so use "outer" for a round sleeve.

| Place | Left outer, mean | Right outer, mean | Surface |
|---|---|---|---|
| Mid upper arm | 5.8, 4.8 | 5.4, 4.7 | fitted sleeve |
| Elbow | 6.0, 4.9 | 5.6, 4.9 | fitted sleeve |
| Elbow, skin only | 4.8, 3.4 | 4.6, 3.4 | bare arm inside the sleeve |
| Mid forearm | 5.0, 3.7 | 4.6, 3.8 | bare arm |
| Wrist | 6.3, 4.5 | 6.6, 4.4 | bare hand at the Hand joint |

- The wrist cut goes through the base of the hand, which makes it wider than the forearm.
- The fitted sleeve ends about 109 cm above the ground, just below the elbow. The forearm below it is bare.
- The fitted cuff was slimmed from 7.3 to 6.0 cm at the elbow for this armor.

## Room at the waist

`room.json` has every number, for the fitted torso, `tucked` and fitted legs in rest, idle and walk.

| Height | Half width | Front | Back |
|---|---|---|---|
| 91-94 cm | 18.4 | 14.2 | 10.2 |
| 94-97 cm | 15.9 | 15.6 | 10.2 |
| 97-100 cm | 15.6 | 16.8 | 10.2 |
| 100-103 cm | 16.8 | 19.3 | 10.6 |

- Values are centimetres from the body centre line. The lowest row's width is the top of the fitted legs, not the tunic.
- Her body sits further forward than the Ferryman's, so a band needs its centre about 2 to 3 cm forward.
- Keep a hard band at 90 to 99 cm. The tunic tail hangs over it from about 100 cm.
- Room under a cuirass is not recorded, because the old K03 and K05 are obsolete.

## Armor placement

`armor-fit.json` holds the change for each item, on top of a plain bone-to-bone carry from Reed Cutter.
Scale is across, up, and front to back. Offsets are in centimetres: outward for paired items, up, forward.

| Item | Scale | Offset | Other |
|---|---|---|---|
| J03 | 1.2 | 0, -2, -3.1 | |
| J05 | 1.2 | 0, -5, -3.5 | |
| K01-K05 | pending | pending | wait for the files with sleeves, contract 5 |
| K07 | 1.15 | 0, 0, -2 | sleeves 1.55, 1.1, 1.5, offset -3, -0.5, 1 |
| L01-L05 | pending | pending | wait for the full-leg files, contract 4 |
| L07 | 1.06, 1, 1.06 | 0, 0, -1.5 | |
| M01 | 1.12, 1, 1.08 | -1, 0, 3 | yaw 23 degrees |
| M03 | 1.27, 1, 1.1 | 0, 0, 5 | yaw 23 degrees |
| M04 | 1.21, 1, 1.12 | 0, 0, 2.1 | yaw 17 degrees |
| N01 | 1.15, 1, 1.5 | -0.5, 0, 0 | |
| N02 | 1.15, 1, 1.5 | -0.5, -0.5, 0 | |

Region states per item are the same as the Ferryman's. Tall boots flex at the ankle, from Foot to Shin, 7 to 17 cm above the ground.

## Fit results

Each cell shows loose clothes, then fitted clothes: the most body triangles outside the armor in any sampled frame.
The test samples every fourth frame. Boots flex in every test. `fit.json` has every count.
"Cloth outfit" is K07, L07, M01 and N01.

| Test | Rest | Idle | Walk | Run | Crouch | Jump | Ragdoll |
|---|---|---|---|---|---|---|---|
| J03 | 81, 0 | 81, 0 | 81, 0 | 81, 0 | 81, 0 | 81, 0 | 81, 0 |
| J05 | 53, 0 | 53, 0 | 53, 0 | 53, 0 | 53, 0 | 53, 0 | 53, 0 |
| L07 | 340, 0 | 341, 0 | 341, 0 | 352, 47 | 382, 102 | 345, 6 | 349, 6 |
| M04 | 366, 0 | 366, 0 | 367, 0 | 385, 22 | 400, 36 | 382, 7 | 372, 0 |
| M03 | 331, 0 | 331, 0 | 331, 0 | 345, 15 | 348, 12 | 333, 0 | 331, 0 |
| N02 | 166, 0 | 166, 0 | 167, 0 | 169, 2 | 170, 2 | 167, 0 | 167, 0 |
| J03 M04 N02 | 613, 0 | 613, 0 | 615, 0 | 635, 24 | 651, 38 | 629, 7 | 619, 0 |
| J05 over L07 | 393, 0 | 394, 0 | 394, 0 | 405, 47 | 435, 102 | 398, 6 | 402, 6 |
| Cloth outfit, provisional | 876, 78 | 876, 78 | 875, 79 | 911, 158 | 964, 242 | 906, 151 | 909, 147 |
| K01-K05, L01-L05 | pending | pending | pending | pending | pending | pending | pending |

### What stays visible

- Rest and idle: nothing. The 78 sleeve triangles that K07 counts are hidden from every tested direction.
- Walk: up to 3 sleeve triangles at the K07 armpit.
- L07 without chest armor or K07: the stiff waistband stands off the tucked tunic, so a dark open ring shows round the waist in every pose. The clipping counts do not catch it.
- Crouch, K07: a strip of forearm shows between sleeve and glove.
- Run and crouch, L07: up to 47 leg triangles in run; 44 leg, 44 torso and 14 skirt triangles in crouch.
- Run, crouch and jump, boots: trouser cloth passes the cuff when knee and ankle bend.
- Run and crouch, N02: 2 forearm triangles.

## Limits of the test

- **The K07 results are provisional.** Stage 1C was still changing K07 during this work. The counts use the K07.glb of 23 Dec 23:22 (SHA-256 730c3f11...), and the sheets were rendered while it changed again (db5f9fa2...). Run `bash build.sh --keep --fit` when K07 is final.
- K07 and L07 are one-piece cloth. The test gives them weights from the nearest fitted clothes. Their files have no such weights.
- The flexing boot weights exist only in the test. The game must add them.
- The hole test covers all 48 mixes in rest, and 12 mixes each in one walk frame and one crouch frame. No mix has a gap.
  It also looks from the side at waist height, because a slot under the belt only shows there.
- A few rays reach the inside of cloth: 1 at the back of the neckline in rest and walk, and up to 27 of about 27,000 in crouch, inside the loose cuffs and hem.
  The mixes with only loose clothes do the same.
- M01 and N01 are only tested inside the cloth outfit. K01, K02, K04, K06, L06, M02, N03 and other items are not tested.
- Nothing has been checked in the game.

## Commands

Run these from this folder.

- Rebuild the GLB and Blender file: `bash build.sh`
- Rebuild, then prove the changes, contract, dye mask, ranges and joins: `bash build.sh --check`
- Count clips through armor, test visibility, and measure waist and arms: `bash build.sh --keep --fit`
- Render the sheets: `bash build.sh --keep --sheets`

`--keep` skips the rebuild. The first build must run without it.
`shots.py` and `sheets.py` also take set names (`fitted dye face armor walk`), to render one sheet at a time.
