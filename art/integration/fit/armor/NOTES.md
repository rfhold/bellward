# Armor fit, stage 2F part A

37 items on six humans: 222 rows in `fit.json`. Skinned copies in `items/`: K06, K07, K08, K10, L06, L07.
Load `items/ID.glb` for those six and `models/ID/ID.glb` for the rest. K09 already has its skin.
The eight newer pieces reuse the tuning of their neighbours in `rows.NEIGHBOR`. The contact counts below cover the original 29.

## Rerun

    bash bl.sh mkitems.py  # regenerate the six skins from the source models
    bash rerun.sh          # fit.json, formula proof, fault counts: about 80 seconds
    bash rerun.sh --draw   # also redraws all eight sheets: about 10 more minutes

Edit numbers in `tune.json`, never in `fit.json`. `rerun.sh` rebuilds `fit.json` from it.
`run.sh HUMAN` repeats the search for one human. It overwrites hand edits in `tune.json`.

## Format and formula

`fit.json`: human, then item, then `parts`. glTF axes, metres.

- `nodes`: GLB node names, or "all". One node can appear in several parts, once per joint.
- `bone`: joint name. `matrix`: 16 numbers, column major. Call it M.
- `flex`: boots only. `mix` and `toward`: pauldrons only. `toward` is an addition to the brief's format.

For a vertex v as stored in the GLB:

    p = sum over the parts that cover its node of  w * D(bone) * M * v

- D(bone) is the human's skin matrix: the joint's posed world matrix times its inverse bind matrix. It is identity at rest.
- w is the vertex's weight for `bone` if the item has a skin, else 1.
- Ignore the item's own node transforms and inverse bind matrices. Boots and gloves carry a side offset in their nodes that must not be applied.
- `flex`: y is the height of M * v; t = clamp((y - from) / (to - from), 0, 1); f = t * t * (3 - 2 * t).
  The part then contributes w * ((1 - f) * D(bone) + f * D(other)) * M * v.
- `mix` m: D(bone) keeps its joint's posed position, and its rotation is slerped by m toward that of `toward`.
  Every pauldron has m = 1. The shoulder joint does not move against the Chest in any clip, so this equals D(Chest).

`verify.py` writes this formula a second time from `fit.json` and the GLBs only, without Blender or `lib.py`.

## Worn states and hair

| Worn | Human regions |
|---|---|
| J01, J06 | hair loose |
| J02, J03, J04, J05, J07 | hair fitted |
| any K | torso fitted; skirt fitted unless an L is worn |
| any L | skirt tucked, legs fitted |
| any M | feet and legs fitted |
| any N | hands fitted |

Hide a K item's `under_gloves` triangles when gloves are worn, and an L item's `under_boots` triangles when boots are worn.
J07 shows only the face, so its hair is fitted. On J07 the hood follows Head; mantle, tongue and clasp follow Chest.

## Choices

- **Pauldrons:** best `mix` is 1. Triangles crossing the head or neck, summed over six humans and six arm poses:

  | mix | K01 | K02 | K03 | K04 | K05 |
  |---|---|---|---|---|---|
  | 0 | 60 | 108 | 151 | 492 | 128 |
  | 0.5 | 69 | 185 | 121 | 368 | 57 |
  | 0.75 | 114 | 136 | 141 | 5 | 35 |
  | 1 | 24 | 192 | 0 | 0 | 0 |

  The K01 and K02 counts at mix 1 are all on the Reed Cutter and the same in every pose. The cost is that the raised sleeve cuts the plate more.
- **L06, L07:** the waistband hangs on Spine with its own narrower matrix, which closes the waist ring. The shins have a wider matrix, so boot tops stay inside the trouser cuffs.
- **Gloves:** the cuffs have their own matrix, separate from the hand.
- **Potter, J03 and J05:** 12 percent deeper and 2 cm further back, which clears the tunic collar.

## Measured (`check.json`)

`through` is the most body points in any one frame that lie over 3 mm outside the plate meant to hide them and can be seen. `worst` is the deepest in mm.

Rest, idle and walk, item worn alone, as points / mm. Items not listed have 0.

| Human | Chest | Legs |
|---|---|---|
| Reed Cutter | K01 2/5.6, K02 1/4.1, K03 1/4.2, K04 1/4.6 | L02 1/3.3, L04 1/3.3 |
| Potter | K01 4/16.4, K02 5/17.5, K03 3/15.9, K04 4/17.6, K05 1/3.4 | L01 2/5.3, L02 1/3.4, L04 1/4.0 |
| Drover | K01 1/3.8, K02 2/6.4, K03 1/3.3, K04 1/5.1 | L01 1/5.4, L02 2/4.5, L03 1/3.1, L04 1/4.4 |
| Ferryman | K01 4/11.2, K02 3/10.2, K03 2/18.1, K04 3/10.3 | none |
| Ratcatcher | none | L01 1/3.3, L02 1/3.3, L03 2/6.5, L04 1/3.3, L05 1/4.2 |
| Hearth Tender | K02 1/3.2, K03 1/3.3 | L03 2/6.2, L05 1/4.1 |

- On the Potter, the Ferryman and the Hearth Tender, the chest hits examined lie mostly at the elbow, wrist and sleeve.
- In sets the Hearth Tender shows more, up to 8 points: with gloves on, the plate ends under the gloves are hidden.
- Run, crouch and jump: up to 13 points on K01 to K05, 8 on K06 and K07, 6 on L items. Arm poses: up to 21, 9 and 2, and up to 6 on gloves.
- Waist: each K with each L on each human, 294 pairs, in rest, idle and walk. The hem always overlaps the trouser top, by 34 mm or more.
- Longest edge growth: see `check.json`; the raised cast is worst.
- The zone counted for K07 now reaches 4 cm above the elbow, so its counts cannot be compared with older ones.

## Cloth repair, stage 4C

- **Holes in L06, L07, K06, K07:** the dark lining came through the cloth. A third of its quads were split along the other diagonal, its weights differed from the outside, and it had only 7 mm of room.
  `cloth.py` pairs each lining point with its outer twin, gives it the same weights and diagonal, and sets it up to 22 mm deep away from the openings. The outside is unchanged.
- **K06 sleeve:** `sleeve.py` solves weights over Chest, UpperArm and Forearm against poses recorded from the game (`poses-game.npz`). Sleeve lining takes the tone of the cloth outside it.
- **K07 under-sleeve:** it now bends at the elbow (Forearm joint) and was refitted round the arm. It used to sit off centre from the arm.
- **K01 to K05, Potter and Ferryman:** arm sizes and offsets refitted.
- `seen.py` measures lining that shows from its back. `bare.py` measures arm seen through a chest item, and can search offsets. `gview.py` draws game poses. `poses-full.npz` holds recorded poses.
- `seen.py` and `gview.py` need a pose dump from a patched game build, which is not kept here.

## Faults left

- K06, all humans: a cuff peak still shows behind the head in the sword windup, and more shirt shows at the elbow in arm poses than before.
- K07, Ferryman: a small patch of shirt shows at the elbow.
- K01 to K05: small sleeve or skin points at the inner elbow and wrist, most on Potter and Ferryman. In arm poses the sleeve passes through the pauldron.
- K03, Potter: small patches of blue sleeve padding show at the back of the armhole.
- J03 and J05, Potter: the tunic collar clears the back rim in rest and walk, but touches it again in run. With K03, a small tip of its neck rim shows through the back of J03 in walk, more in run.
- K02, Reed Cutter: pauldrons touch the head region in every arm pose, probably her long hair.
- J07, Ferryman: the clasp sits just under the moustache and touches it in some views.
- J07, Drover and Hearth Tender: the mantle is wide (1.4 to 1.45) so that it clears K07. Worn without K07 it looks broad.
- L01 to L05, Drover: without boots, the greave ends cut his own shoes. Boots hide it.
- No fault needed a change to an item's own mesh.

## Not tested

- Nothing was loaded in the game. Arm poses copy the solver in `src/stance.rs`; the game's own head turn was not reproduced.
- The count covers body against item. Item against item was measured only at the waist, for trousers under K items, forearm plates in glove cuffs, boot tops in L06 and L07 cuffs, and K07 under the J07 mantle. Helmets against chest armor were only looked at, in sets.
- Mixed sets: one was counted (K03, L07, M04, N03). Capes and carried items belong to part B.
- Motion pictures cover the Reed Cutter, Ferryman and Hearth Tender. The other three have counts only.
- Falling, being down, swimming and any other clip.
