---
name: bellward-effects
description: How to design, build and polish spell and combat effects in Bellward - fire, arcane, shields, healing, ice, wind, lightning, explosions, impacts, smoke, sparks, trails - plus the game feel around them such as shake, hit stop and light. Use whenever a spell or hit should look better, stronger, more realistic or have more "pop", when adding a new spell, or when an effect looks flat, washed out, cheap, noisy or hard to read. Load bellward-renderer too when shader or render pass work is needed.
---

# Spell effects

The world is stylized. Effects move, glow, light things and leave traces like the real substance. The gap
between the calm world and real behavior is where the pop comes from.

Order of importance: the effect shows the true size and place of what it does, then it reads at a glance,
then it is beautiful.

## Before any code

Write down:

- **Substance and force.** Burning gas under pressure, a sheet of light under tension, frost growing.
  This decides movement, and movement decides whether it feels real.
- **Event or process.** A hit has one moment of contact: fast in, short peak, long uneven end. Healing,
  freezing and shields have a front that travels and no white flash.
- **Footprint.** The shape and size the rules use, from `game/src/sim`. The picture fills it and stops there.
- **Layers and times**, in ticks. The table for each element is in `references/elements.md`.

## What makes it pop

1. **Contrast in time.** Quiet, sudden, slow. If the peak lasts longer than about 5 pictures at 60 a second,
   it stops being a peak.
2. **Contrast in brightness.** A small hot core, a saturated body, a dark or cool edge. When the whole shape
   is bright, nothing is. More bloom makes this worse, not better.
3. **The world answers.** It throws light on ground and faces, pushes grass, raises dust, leaves a mark.
4. **It ends well.** Shapes break up, cool and drift. They do not simply fade or shrink.
5. **Uneven design.** One big part, some medium, many small; no even spacing, no twins.
6. **Something solid leads.** Smoke alone has no weight. Embers or debris in front give it force.

Exaggerate first and tone down later. Being timid is the commonest fault. A spell cast every second stays
short and small; a rare one may fill the screen.

## Color and light

- B is the brightness where bloom begins (today `threshold` in `setup` of `game/src/range/main.rs`).
  Body 0.4 to 0.9 B, hot body up to 1.3 B, core 1.5 to 2.5 B. The body keeps its color by staying below B.
- Fire, smoke, ice and dust cover what is behind them. Draw their body with normal blending and add light only
  for cores, sparks and glints. Added light alone turns white on bright ground.
- Smoke, dust and ice receive light. Flames and arcane light give it. A flame does both: it glows, and its
  soot hides things.
- One or two moving lights per effect, large and soft. Let them flicker with the effect's own brightness.

## Movement

- Noise that moves in one direction as a whole looks like a sliding picture. Multiply two or three layers that
  scroll at different speeds and sizes, `a * b * 2`, with a random offset for each piece.
- Bend noise with noise for folds and curls: `f(p + g(p))`.
- Erode edges with a moving cutoff on that noise. It looks like matter burning away.
- Magic under control keeps its turbulence inside a shape, such as a tube or sphere, and flows back to its
  caster. Wild magic breaks out. Rough smoke needs several sizes of curl; clean energy needs one smooth one.
- Seed each piece once. Random values that change every picture make it boil.

## Game feel

- Shake: hits add to a value from 0 to 1 that falls off quickly; movement is its square, from smooth noise. It
  moves only the drawn camera and ends within 6 to 15 pictures.
- Hit stop is for the picture alone: hold the drawn pose 0.04 to 0.06 s for a solid hit, up to 0.15 s for a
  huge one. The world is shared, so the simulation never waits.
- Players can turn down shake and flashes, and the outcome stays readable without them.
- Several effects at once is the normal case. Test with five players casting before calling it done.

## Build order

1. "Before" pictures with `bellward-review`.
2. Grey shapes with right size and timing from the game camera. If grey does not read, color will not save it.
3. Color, core and body. Then light on the world.
4. Smaller parts, then smoke and traces.
5. Whole sequence, single pictures and a grey version to a reviewer. One clear fix per round, about three
   rounds, then the user looks.

## Where it lives

`game/src/spells/*.rs` build each spell. The first lines of a file say what it holds.

- Fire: `blaze`, `fire`, `stream`. Arcane: `plasma`, `beam`, `orb`, `nova`, `magic`. Shields: `ward`.
- Healing: `healing`, `cloth`, `veil`, `balm`. Ice: `crystal`, `lance`, `spar`, `frost`, `rime`.
- Wind: `gale`, `air`. Lightning: `bolt`, `storm`, `burst`.
- Shared: `own` (an element on oneself), `blow` and `parry` (weapons), `passage` (blinks), `meet`, `casting`, `held`.

`game/src/sim` holds the rules and never reads the picture. Pictures of a tick must come out the same each
time, so motion follows from the tick, the age and the seed.
