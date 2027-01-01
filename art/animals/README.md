# Animals

Each animal is one script, `KIND/build.py`, that writes `KIND/KIND.glb`: shape, skeleton, anchors and clips. All but bat, egg and skeleton have the same ten, and mobs with more moves have a clip for each. `./build.sh` builds all, `./build.sh sheep` one. The same script gives the same bytes. The GLB files are not in Git.

## Shared kit, `_kit`

Metres and axes as in glTF: +X the animal's left, +Y up, +Z forward.

| File | Holds |
| --- | --- |
| `shape.py` | rings, tubes and closed shells with a color per facet and weights per ring. `Model.tones` sets how much the facets differ in brightness; the ogre uses calmer ones |
| `rig.py` | skeleton, poses, legs that reach a point on the ground. `steady` keeps a leg from turning over when its foot is level with the shoulder; off unless a kind asks for it |
| `motion.py` | curves and the path of a foot |
| `four.py` | legs, hooves and the clips of animals on four hooves: `clips` for deer, sheep, goats and cattle, `equids` for donkeys and horses |
| `horned.py` | skull, horns, ears and legs of horned animals, and their clips: `clips` with a butt (`ramming` up on the hind legs, `shoving` for cattle), `bounding`, `charging`, `starting`, `stomping` |
| `mount.py` | manes that fall to one side, the clips of `horses` (Kick, Rear), `camels` (Kick, Spit, kneels to lie down) and `unicorns` (Flash, Heal, Kick) |
| `paw.py` | legs, paws, fur and the clips of hunters: `clips` for every hunter, `wolves` with Pounce and Howl, `flat=True` for a bear |
| `ursine.py` | the clips of a bear on top of `paw.py`: swipe, Bite, Roar, a walk on whole hind feet |
| `bird.py` | legs, wings, neck and the clips of birds: `clips` for a bird on the ground, `flyers` for one that flies |
| `perch.py` | more clips for birds on top of `bird.py`: `pigeons` (pecks, runs), `parrots` (Talk), `owls` (Turn, Dive) |
| `skinwing.py` | wings of skin on finger bones, the clips of a bat, a build for a mob without the ten |
| `long.py` | legs that stand out to the side, plates, crest and the clips of long low bodies: `clips` for lizards, `crocodiles`, and `lay` for eels |
| `many.py` | legs that stand out to the side with their own solver, hairy shells, the clips of a spider |
| `claws.py` | legs of two joints with their own solver, arms with pincers, a tail, clips that travel sideways or end below the ground: `scorpions`, `crabs` |
| `upright.py` | the joints of a human as a table for any height, bones and cloth, test poses, a build without clips |
| `two.py` | legs, arms and the clips of bodies on two legs: `Style` and `Gait` for the carriage, `clips` for the ten, blocks for blows, throws and holds, `Hang` for ears, sacks and cloaks |
| `prowl.py` | clips from key poses for animals on paws, used by the wolf, the bear and the kinds of `herd.py`: `gait` for uneven steps, keys that name only the rows they set |
| `herd.py` | what the hoofed kinds with clips of their own share, on top of `prowl.py`: manes and bellies that come after the trunk, dying into the lying pose of the kit, getting up from it, a hit at an exact place |
| `masses.py` | large shapes that read from high above: `muscle` on a flank, `locks`, `stream` and `drape` for manes, `pelt` for a shaggy coat that hangs, `apart` for patches that keep their color |
| `flock.py` | clips from key poses for birds: `gait` with a head that rests in the world while the body walks under it, `flying`, `gliding`, `leaving`, `arriving`, `dying`, and `sure` for a bill that has to be at an exact place |
| `blades.py` | wings and tails of a few wide blunt blades, used by owl, raven, parrot and pigeon |
| `heavy.py` | large bodies on top of `two.py`: hands, feet and slabs of stone of any size, a long club in both hands, a rock thrown from over the head, fists on the ground, the anchor `Hands` between the palms, arms that stay above the ground, the seams of `Charge` |
| `cloak.py` | bodies of the grave on top of `two.py`: head, hair, hands, boots, skirts, cloaks, `drink`, `mist`, and `Rig` and `deep` for a body in the ground |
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
- A long flat foot that lands with its toes up drags its heel. `ursine.walking` keeps the sole level and lifts it fast.
- A crouch deeper than the legs can fold pushes the toes into the ground. `slide_mm` shows it, `REACH` does not. `perch.shallow` limits it.
- Layers of `paw.fur` end in an edge across the spine, which reads as a plate on a broad back. The bear has one trunk shell and few broad locks where its outline turns. `MASS=1` builds it without fur, to judge the outline first.
- The clips of the wolf's bite and pounce are in `wolf/build.py`, not in `paw.py`, so that the other hunters keep theirs. So are its grab (`Lunge`) and the tearing after it (`Roll`), a loop. A heavy blow draws back, holds, lands within a few frames and then swings past.
- Judge colors in the game's light, not in `stage.py`: a grey fur turns lilac there and sinks into the ground. The ogre's mantle is brown for that reason, and leaves the arm with the club bare.
- The skeleton's shield has its own anchor, `Boss`, for the blow with it. Its overhead blow is the clip `Stomp`: `Slam` raises a ring of dust in the game.
- `src/character/beast/kin.rs` in the game makes three looks of each kind that is met in groups from one model, by size, color and parts left out. A renamed part needs a change there. The goblin's `Knife` is left out once it is thrown. The zombie's file also holds the things of the dead soldier (`Mail`, `Plate`, `Helm`) and of the drowned one (`Weed`), which `GRAVES` in `beast.rs` leaves out of the usual one.
- The clips of the goblin, the skeleton, the ogre, the wolf, the spider, the bear, the crocodile, the zombie, the scorpion and the imp that are their own lie in their `build.py`. They change those of `two.py`, `many.py`, `ursine.py`, `long.py` and `claws.py`, and leave these files as they are for the other kinds.
- Horse, donkey, camel, ibex, unicorn, bull and cow have their clips in their `build.py`. `HOME` is the carriage in which `Standing` and all blows begin and end. No two share a walk.
- Stag, sheep, goat, chicken, owl, raven, parrot, pigeon and crab have their clips in their `build.py` as well. Raven, owl, parrot and pigeon differ from above by wing and tail alone, so change `blades` with all four side by side.
- Lay a dead bird so that body, head, tail and the open wing touch the ground: small bodies that float a hand above it are seen at once.
- The crab stands low at rest (`HOME`). `turn` turns the body and its feet together. In `Pounce` the clip stays on the spot, and the game moves the body between the two `air` times.
- The mane of horse and unicorn hangs on the joint `Mane`. They have thirty joints, the most there may be, so a new one costs an old one.
- The horns of the ibex leave the top of the skull up and back at once and end with the tip toward the neck. No part of them lies ahead of the brow, so they point up or back when he rams or stamps. The hands of a rider are 10 cm behind the skull: the arc passes over them and outside of them, and he turns his head only a little in `Standing` and `Hurt`. The horse carries its neck low enough at rest for the same arms, and its mane is flat below the hands.
- A mount keeps size 1 in `kin.rs`: the rider sits where the rules read the model. Its tack is drawn with the pose of the coat, in one upload.
- The white patches of the cow are a part of their own, `Patches`. A color for the coat leaves them.
- The bull's `Dazed` plays after he has run into something. The unicorn's `Dash` is its lance.
- `ride/KIND/ACT` in the capture scenes shows a mount with a rider.
- The spider waits with its forelegs in the air. `poised` starts and ends each clip in that pose, so that no seam shows.
- The bands on the spider (`Bands`) are laid on the abdomen with torn edges. The brightest places are at its front, where the danger comes from.
- Colors turn out paler in the game than in Blender. Judge a dark coat in the game.
- `beast/KIND/clip/NAME` in the capture scenes of the game plays a clip that no move uses yet, with the way that it goes.
- Claws that stand far out of a paw stay clear of the ground. As the lowest corners they would drag over it when the foot rolls over its toes.
- The scorpion's `Sting` begins in the pose that `Striking` holds at 0.87 s, not in `Standing`. The build reports that as a `SEAM`.
- The zombie's `Dash` keeps head and arms above the ground all the way.
- `Falling` has the eye when a goblin, a spider, a bear or a boss is dead: `drop_dead` in `src/character/beast/carriage.rs` lays the clip on the ground. The fallen body of the physics can stay on its feet.

## The four bosses

- The game allows 32 joints. Troll 30, Dracula, the queen and the dragon 32. New joints only carry what moves late: shoulder blades, belly, mane, ears and beard; the wings of a collar; the rear of an abdomen and its thorns; a throat and the tips of wings. The joints that the rules read keep their names and places.
- `Style(late=dict(..))` in `two.py` moves a channel some hundredths of a second after the body, or before it with a minus. Hits, holds and both ends of a clip stay. `weight` is the `also` of a `Gait` for a heavy walk, `layer` puts more on top of a finished clip, `rest` holds the pose of a hit that lies between two pictures.
- `paces` in `two.py` places the feet of `SideStep`, `BackStep` and `Turning`. Extras: `stride` and `speed` as in `Walking`, `turn` for the degrees of one round.
- `Dodge` and `Feint` begin and end in `Ready`, Dracula's `Claw` in the follow-through of `Striking`, his `Mist` ends low. The build reports these as a `SEAM`.
- The feet of a boss that goes aside, back or round on the spot are placed by the game: `src/character/beast/tread.rs`.
- The dragon bites with his wings shut. Open wings tell of fire and wind.
- The claws of the dragon have dice of their own (`m.rng`). A claw whose lowest corner lies badly seems to slide.

## Things that are not animals

- `_tack/build.py` writes `KIND-tack.glb` for donkey, horse, camel and ibex, fitted to the finished coat in `game/assets/animals`. Build and copy the animal first.
- `art/humans/goblin-smith` is kin of the goblin. Its skin, eyes, ears and nose take their colors from `goblin/build.py`; change both together.
- `egg/build.py` writes the mesh nodes `Egg` and `Broken`, without skin and clips.
- The clips of the Spider Queen are in `spider-queen/moves.py`.
