---
name: bellward-renderer
description: Shaders, render passes, screen filters and graphics card work in Bellward's Bevy 0.20 renderer - color grading, tone mapping, bloom, depth, soft particles, heat shimmer, ambient occlusion, fog, water, GPU particles and compute. Use for any change to .wgsl or .wesl files or to game/src/range, for "filters", "post processing", "lighting" or "use the GPU more", and when frame time or upload size matters.
---

# Renderer, shaders and filters

## What is there today

Read the code before relying on this; line numbers and facts drift.

- Bevy 0.20.1. `setup` in `game/src/range/main.rs` makes the camera: 4x multisampling, `Tonemapping::None`,
  additive bloom at 0.16 with a threshold of 0.72.
- The view is a hand-made projection. Vertex shaders multiply by `scene.row[0..2]`; Bevy's own camera matrix
  does not match it. Bevy features that rebuild positions from depth or place their own meshes (ambient
  occlusion, fog, particle crates) give wrong results until the real camera carries the same projection.
- `ink.wgsl` draws lines, ground paint and much of the world, and picks a branch by a kind number. `kept.wgsl` draws
  pieces that stay on the card and bends plants with a wind map. `figure.wesl` draws people and items, `house.wesl`
  buildings.
- `sky.wgsl` is the light they share: moon shadow, lamps, lit windows, lava, contact shade. `nearby.rs` with
  `nearby.wgsl` boils the shadow map down in a compute step, so places with nothing near skip the soft shadow.
- `plumes.rs` with `plume.wgsl` is the effects pass: after the world, before bloom. Hot air and wind bend the picture
  first, then the pieces of `src/plume.rs` go over it from back to front. Both read the depth of the world.
- `strokes.rs` keeps one lasting buffer for each layer of lines and spells and writes only the used part.
- Spell shapes are still worked out on the processor for every picture.
- No tone mapping, no grading, no depth haze. Haze was tried and dropped by the user; window glow and lava light stayed.

## What is left of the overhaul

Each step stands alone. Compare pictures before and after; step 1 should change nothing visible.

1. **One camera.** Give Bevy's camera the projection the shaders use. Prove it with matching pictures.
2. **Final picture.** Tone mapping, grading, bloom without a hard threshold. This shifts every color in the
   game, and all art is tuned to today's picture, so it needs a sheet of the whole game and the user's yes first.
3. **Spell shapes on the card.** Upload one small record for each burst or sheet; the vertex shader or a compute step
   works out the pieces from seed and age. The processor limits the frame time, not the card.

## Tone mapping and grading

- The curve decides how fire turns from orange to white. Choose it with a sheet of the same pictures: fire,
  arcane, healing, a face by lamp, the meadow by day.
- From Bevy's own notes: AgX is neutral and somewhat pale; TonyMcMapface is neutral, keeps hues and lets
  bright things go to white; ACES raises contrast and shifts hues, bright blue toward magenta. AgX and Tony need
  the feature `tonemapping_luts`. Compare Tony and AgX first, since shifted hues would confuse our elements.
- With `Tonemapping::None` Bevy skips grading as well.
- Grade gently and by place: cool shadows and warm lights in the meadow, green mist in the swamp. A grade joins
  assets that already agree; it cannot rescue assets that do not.
- Bloom: a wide, weak blur mixed in at a few percent, no cutoff, over a picture with real brightness.

## Filters worth having

| Filter | For | Care |
| --- | --- | --- |
| Bend the picture | Heat, shock fronts, shields, wind | Shift in metres, never in shares of the picture, or it grows with the zoom. Wind bends open ground and water only, never a body |
| Contact shade | Tie objects to ground | Small and soft; dirty halos look cheap |
| Height haze | Depth in a flat view, mood for each area | Never over the play area so much that enemies fade |
| Painterly blur | Distant or unimportant ground | Keeps noise down; never on people, items or text |
| Vignette, color fringe | Rare moments | Off by default |

Interface and text stay outside all of them.

## Clouds and thick smoke the cheap way

Draw clouds as solid shapes with simple light, shrink and blur that picture, then put it back with depth fog and
a noise that ruffles the edges. No ray marching. With our camera above, this suits smoke columns, mist below a
floating island and dust fronts.

## Bevy 0.20 facts

- `FullscreenMaterial` in `bevy_core_pipeline` runs one shader over the whole picture, before tone mapping
  unless told otherwise. Use it before writing a pass by hand.
- `DepthPrepass` and `NormalPrepass` exist, but our materials switch them off with `enable_prepass`, and need
  their own prepass vertex shader for the hand-made projection.
- `OrderIndependentTransparencySettings` sorts see-through pieces per pixel. Materials must opt in and call
  `oit_draw`. It costs memory; try plain sorting first.
- The source is in `~/.cargo/registry/src/*/bevy_*-0.20.1`. Check there, since examples online are often older.
- A particle crate is a dependency to justify, not a default. Closed formulas in our own vertex shader keep
  pictures repeatable.

## Working rules

- Measure with `RANGE_BENCH` at the same place before and after, on the card the game uses. The log names it.
  Use a quiet machine, several rounds in turns, the same stretch of the same scene, and at least five cores: with three,
  Bevy has one worker and waiting looks like work.
- Watch bytes uploaded for each picture, not only time. Data that did not change should not travel again.
- After a shader change, the first capture lacks pieces while it compiles. Capture twice and keep the second.
- Smooth edges with `fwidth`. No hard cutoffs that crawl when the camera moves.
- Keep an eye on the integrated card as well: big blurs and overdraw hurt there first.
