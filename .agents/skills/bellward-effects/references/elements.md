# Elements

Starting points for each substance, to be changed when pictures say so. Colors are sRGB.

## Fire

What sells real fire: soot and smoke, a temperature that drops along the way, and light on everything near.

| Layer, back to front | Look | Time |
| --- | --- | --- |
| Heat shimmer | Bends the picture behind, no color | Whole cast and a bit after |
| Smoke | 92,84,78, lit on top, dark below | Starts late, outlives the fire several times |
| Soot body | 38,32,29, normal blending | With the flames, at their cool end |
| Flames | Ramp by temperature, see below | Main part |
| Core | 255,244,214, small, at the source | 1 to 3 pictures for a hit, steady but thin for a stream |
| Sparks and embers | Three sizes, speeds spread by three | Fly ahead of the smoke, slow down, sink or rise |
| Traces | Charred ground, small flames, glowing cracks | Seconds |

Ramp: 255,244,214 to 255,168,72 to 214,84,28 to 120,40,18 to 60,20,10, then soot. Orange starts early; white
stays tiny. No pink or purple.

Shape: many soft round puffs that swell, rise, merge and break up. A stream is overlapping puffs along its
path, narrow and fast at the hand, wide and slow at the end, curling upward where it slows. Never one wedge,
and never the picture of a flame on each piece.

Three ways to get the inner movement, to be compared on the first fire:

1. Puffs with noise: scrolling layers, bent and eroded, colored by temperature. Cheapest and easiest to steer.
2. Puffs with a baked simulation: Blender's own fluid solver gives density and temperature as a sheet of small
   pictures. The best real detail; watch for visible repeats.
3. A live simulation on the graphics card in a flat grid over the ground. It reacts to walls and to other
   spells. Most work, and hardest to keep the same between pictures.

Begin with 2 colored in the shader, with 1 breaking up its edges. Try 3 only if both fall short.

## Arcane

Raw magic energy: burning plasma that somebody barely holds together. It is a close relative of fire and is made
the same way, from simulated gas with real volume, not from drawn lines. Compare every picture with the fire: the
two must look equally rich and equally heavy side by side.

- Body: a thick, churning mass with folds, hot pockets and torn edges. White-hot only in uneven patches inside,
  then hot pink, magenta, deep violet, and a dark indigo vapor at the edge that hides a little of what is behind it.
- What parts it from fire: fire rises and leaves smoke. Plasma is driven, so it shoots, strains outward and is pulled
  back in. Short bright filaments snap across its surface. Its vapor thins out and is gone, without soot.
- Speed: arcane is faster than fire. In a jet, a hotter and denser middle races ahead, and thinner, cooler plasma
  round it is dragged along more slowly. That difference shows the speed. The middle stays lumpy and uneven, never a rod.
- Weight: it lights and disturbs what it passes. Dust and grass move, the ground glows where it bites, vapor stays.
- What fails: a thin even line, smooth curves and loops, strings wound round a core, small triangles as sparks,
  flat petals, an even glow round everything. They look like a toy, however clean they are.

## Shields

A process with a surface. Almost invisible at rest: bright at the rim, faint across the middle, with a slow
pattern. It appears by growing from one point along its surface. A hit shows where it landed: a bright spot, a
ring that runs across the surface, a small dent, then calm. Damage stays visible as cracks or thin places. It
breaks into pieces that fly away from the blow. Where it meets the ground, a soft bright line. Always see the
person inside.

## Healing

Light that flows like silk: broad, soft folds of clear green with gold running through them. Mend is the same silk
over the ground, Revive the same in gold.

- Material: the sheet is made of fine glowing mist. Its folds stay as readable as cloth, its rims dissolve into grains.
  Accepted in this form for Heal, Mend and Revive (`src/spells/cloth.rs`). Keep the folds first, the grains second.
- Revive: the gold flows into the body and a calm light lifts the person. No burst and no flames.
- Body: a few large folds that roll over each other, each with one bright edge and a deep, see-through inside. The
  ground shows between them. The folds are what makes it rich; a stream without them is a smooth, cheap smear.
- Color: clear green, deep in the folds, warm gold as the light that travels. No lime or poison yellow.
- Motion: slow and swelling, one calm beat, gold running from the caster to the hurt.
- The patient keeps their own colors. A light at the chest and a gleam that runs over them, never an even tint.
- Few plants, only near people, really growing. The same small flower strewn evenly looks like stickers.
- What fails: dense, opaque clouds with flecks, thick ropes or noodles, flat fog, thin neon strands, closed loops that
  look drawn, wheels of ribbons, rings, floating plus signs, confetti, dirty smoke.

## Ice

Matter, not light. It arrives fast, stands still, then cracks. Stillness is its strength. Accepted look:

- **Material.** Few large facets with a clear light and a dark side, bright edges, cloudiness deep inside. One
  family of cold blue, white only at rims. Blurry white blotches on the surface look pasted on.
- **Lance.** One heavy piece with a shadow on the ground, so its height can be read. The hit is one moment: the
  shaft stops dead, a short torn burst of ice dust, then about five heavy pieces that fly back, fall and slide.
  It never sinks into the body and never gets shorter bit by bit.
- **Stream.** A dense core of shards that begins at the hand and widens, torn cold mist around it. Shards burst
  at the body and spray back. None flies through the victim, none hangs in the air.
- **Frost.** Thick uneven tongues with thin rime between them, pale crystals in groups, broken edges. The reach
  shows by where the frost ends, not by a line. No even speckles, no branches that look like twigs.
- **Frozen.** Thick clear blocks that change the outline, heavy at feet, hips and shoulders, clothes darker
  through the ice, face free, feet grown into a raised base. Spots of blue and white read as camouflage.
- **Ground.** Torn flat white patches look like paper. Ice on the ground needs thickness.
- Hits by ice show no warm flash. The one struck flinches, in the picture only.

## Wind

Air that nobody sees. Only what it moves shows it: grass, cloth, hair, loose leaves, water, smoke from other spells.
Accepted in this form for Push, Gust and Vortex (`src/spells/gale.rs`, `src/spells/air.rs`).

- Meadow: grass is the main sign. It goes down in one calm wave with the front, lies, and rises once, slowly. A blade bends
  round its root and keeps its length. Neighbors move together. The flattened lane shows the way in a still.
- No grass: thin, torn, low shreds of mist that run with the wind and are gone soon after, plus a few loose leaves. Enough
  that a still shows the way, never a cloud.
- Bending the picture: only open ground and the water over it, never a body, a held thing or anything that stands. The shift is in
  metres and small, so it holds at every zoom.
- Cloth: while a cast gathers, skirts and capes hang and stir a little at the hem. The strong whip belongs to the release.
  Cloth that is held up by a steady force looks like a balloon.
- Nothing is torn from the ground: no clods, no thrown dirt.
- What fails: stretched blades like needles, fast shivering, bodies that warp like a squeezed photo, closed rings, clean edges,
  drawn speed lines, a strong flash on small dark bodies.

## Lightning

Electricity, not burning gas. It is the one element that has no body: a sudden, hard, bright crack in the air that is
there and gone. Its weight comes from contrast, speed and the light it throws on everything round it, never from
thickness or from a cloud.

- Shape: straight short pieces with hard kinks at every scale, large bends broken into smaller ones. Never a smooth curve
  or a wobbling ribbon. One main path, forks that leave at sharp angles in the direction of travel, each fork thinner than
  its parent, down to hairlines.
- Core: thin, crisp, white and far brighter than anything else on screen. The blue sits only in a tight glow that falls
  off fast. The air between the forks stays dark; that contrast is what reads as electric.
- Time: the whole path is there in one or two pictures. Then it jumps: every new stroke is a new path or a clear re-strike,
  never a bolt that drifts, flows, waves or boils. Bright, nearly dark, bright again, gone. What stays is a hairline
  afterimage for a few pictures.
- Contact: it bites at points. Small arcs crawl over the body and along the ground and jump to metal, water and other
  people near by. White-hot sparks spray off and fall.
- World: hard blue-white light from the side of the bolt, with its flicker, on people, ground, trees and water. Smoke and dust
  come only from what was hit, in the color of that thing.
- Richness: clean lines alone look like a drawing laid over the picture. Only the main path of the present stroke is white-hot;
  forks are dimmer, bluer and thinner. The light on the surroundings, the spatter of sparks, the thrown dust and the burnt spots
  carry as much of the effect as the bolt. A strong peak and a real rest between strokes. Another shape at every cast.
- Warning before a hit: show the charge in the world, not a sign on the ground. Grass stands up, dust and grit lift, sparks jump
  upward at irregular places, a feeler steps down from above. No ring, not even a broken one; the reach is where things lift.
- What fails: gas, sheaths, flames or vapor in blue; soft or torn edges; thick white sausages; motion along the bolt; slow
  fades; forks of equal weight; a round glow as contact. If a still could be blue fire, it is wrong.
- Safety: no flash of the whole screen, few clear flashes in a second, later strokes weaker.

## Weapons

A blow shows what was struck, not that something was struck (`src/spells/blow.rs`, `src/spells/parry.rs`).

- Cloth, leather, fur: a short tear along the swing, on the body. Steel, shell: one tight bundle of hard sparks. Bone:
  chips and pale dust. Nothing stays bright after the fourth picture.
- A swing is a torn smear of air behind the blade, not a white arc.
- A broken guard is clearly stronger than a block. The shield itself is not lost, so no large pieces of it fly.
- What fails: gold stars, black bursts, dust that hangs like smoke.

## Rings and blasts

The user refuses drawn circles. Try torn tongues with gaps first, and a ring only if the rules need one.

A ring is born thick, about a tenth of its final radius, thins as it grows, and is broken: half to
two thirds of the circle. Better as dust or as a bend in the picture than as a line of light. Most of the way
is done in the first 6 to 12 pictures.
