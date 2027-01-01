---
name: bellward-look
description: The one visual style of Bellward and how models, buildings, terrain, characters and items stay in it. Use for any work on how something in the game looks - a new or changed model, texture, material, color, terrain, building, character, item or light - even if the request only says "make it nicer", "it looks off", "stylized" or "it doesn't fit". Load it together with bellward-effects, bellward-renderer or bellward-places when the work touches spells, shaders or areas.
---

# The look of Bellward

Bellward has its own style: solid, hand-shaped, stylized forms in warm light, with spell effects that behave
like the real thing. The world is calm and simple so that magic can be loud.

A few rules applied to everything make a style. Ten good assets with ten ideas do not. When a rule here
and a pretty result disagree, show both to the user and let them choose; then change the rule or the asset.

These rules are ours and they grow. Test them, and rewrite one when a picture proves it wrong. Work the user
has approved is the reference for new work. Describe a goal by what we want to see, never by naming another
game. Take outside advice only if it works without its author's product.

## What the camera sees

- The camera looks down at about 48 degrees, without perspective. Zoom 1 shows about 18.9 x 11.3 m.
  At 2560 pixels wide that is about 135 pixels for a metre, so a 2 cm detail is under 3 pixels: noise.
- Tops of things fill the picture: roofs, hats, shoulders, tree crowns, wall tops. Spend shape there first.
- Judge in the game at play zoom. A model viewer lies about size, light and neighbors.

## Shape

- The outline alone must tell what a thing is and which way it faces. Check it filled with one color.
- Exaggerate what makes the thing itself: thick beams, fat stones, a heavy hammer head, a wide hat brim.
- One big form, a few medium ones, small ones only near the point of interest. Leave large quiet areas;
  they make the detailed part count. Detail everywhere reads as boring.
- Nothing is quite straight or quite even: lean, sag, taper, chipped corners. Keep it to a level where the
  building still looks safe to enter. Too much crookedness is noise too.
- Bevel edges wide enough to catch light at play zoom, about 3 to 6 cm on furniture and 8 to 15 cm on stone.
- Suggest repetition with a few pieces. Do not model every plank, brick or railing.

## Value first, then color

Value means light against dark. It decides whether a scene reads, so settle it in grey before any color.

- Characters: darker and duller at the feet, lighter and richer at the chest and head. Strongest contrast
  near the face and weapon.
- The ground stays in a narrow middle range, so people, items and spells stand off from it.
- No pure black and no pure white on a surface, and no fully saturated color. Light needs room to work.
- Muted color covers most of the picture; strong color sits in small places that matter.
- Pick one main color per place, then a second and third by a plain scheme, and mix every further color
  from those. That is what makes a set look like a set.
- The brightest and most saturated things on screen are spells, then lamps. Scenery never competes.

## Light

- Shadows turn cool, never black. The band where light turns to shadow is a bit warmer and richer.
- Light edges on top-facing surfaces separate a figure from the ground. No dark outlines.
- Every surface goes through the same light: ground, houses, trees, figures, items. If two shaders light the
  same grey ball differently, fix that before touching any asset. It is the commonest reason things do not
  look like one world.
- A few larger lights look better than many tiny ones, and cost less.

## Surface

- Paint broad strokes and soft color changes, not photo grain. Painted detail also survives zooming in.
- Let the shape carry the form and the paint carry the age: moss, soot, worn steps, sun-bleached tops.
- Same pixel density and same stroke size on neighbors. A sharp barrel on a soft floor looks pasted in.
- Things meet the ground: dirt or grass creeps up walls, stones sink in, soft dark contact under everything.

## Make or change something

1. Take a picture of the place as it is, in the game (see `bellward-review`).
2. Write three lines: what it is, what one feature a player will remember, what it stands beside.
3. Block it out in plain grey. Check outline and values at play zoom, beside a person and a house.
4. Shape, then color, then age. Compare with neighbors after each step.
5. Hand the pictures to an independent reviewer with `bellward-review`.

Models are Blender scripts at `art/models/<ID>/build.py`, brought in with
`game/tools/bring_in_models.py --only ID`. Building walls come from `game/src/build/material.rs`; a new
material is one row there and serves every building, so prefer that to a single special wall.
