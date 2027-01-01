---
name: bellward-places
description: How to lay out and rebuild areas of the Bellward world - castles, mansions, dungeons, lairs, towns, roads, the tutorial island - so that they guide, surprise and look composed from the game camera. Use for any new or changed area, building layout, landmark, path, boss arena, terrain shape, tutorial or level design work, and when a place feels empty, flat, random or confusing.
---

# Places

A place is good when a player knows where to go, wants to look round the corner, and remembers it later.
Dressing comes last. A weak layout stays weak under good art.

## Start with one sentence

"The place where ..." If the sentence would fit three other places, sharpen it. Then name one landmark that
could stand on a postcard, one main color, one kind of light, and the way it changes the player.

## Measure first

Take the real numbers from the code before drawing a plan: walking and sprinting speed, leap, spell ranges,
body size, how far animals notice. Then set widths by use: a path for two, a gate for a group, an arena that a
boss can cross and players can leave. The picture shows about 18.9 x 11.3 m at zoom 1, so a room wider than that
is never seen whole.

## Layout

1. **Main path in plain boxes** at true size. Walk it in the game.
2. **Loops.** Side ways that come back to the main path at a new spot, with something worth finding.
3. **Rhythm.** Tension climbs in steps with rests between them, and one real rest before the climax.
4. **Glimpse before arrival.** Show the goal early, across a gap or behind bars, then lead away from it.
5. **Edges.** Say "no" with water, cliffs, walls and thick trees. Unseen walls feel like a mistake.

## For a camera from above

- Height is hard to see. Show it with cast shadows, haze below, darker foot and lighter top, stairs from the side.
- The player can turn the view. Check four directions. Tall walls on the near side hide people; keep them low,
  broken or able to open, as roofs do.
- Roofs, courtyards and wall tops are the face of a castle here, not its front.
- Lead with light. Eyes go to the brightest and most contrasting spot, so put the way there and nothing else.
- Floors tell where to walk: worn stone, carpet, planks, trodden earth.

## Composition

- Big shape first, seen small. If the place does not read as a thumbnail, change masses, not details.
- One landmark rules; others support. Put it off the middle.
- Group things, then leave gaps. Even scatter looks like a machine did it. Every group needs a reason:
  someone worked here, something fell there, water ran down here.
- Stories in things: a set table with one chair knocked over says more than a sign.

## Teaching

A first area teaches well when it has this structure:

- One teacher, one building, one idea at a time, in a fixed walk through varied places.
- You do the thing at once, and each result feeds the next: the axe gives logs, logs give fire, fire cooks the
  fish you caught.
- If you stall, a hint for the next step appears after a short while.
- Leaving is a moment of its own.

Teach where failing is cheap, then use it once under pressure, then combine it with an earlier lesson.
Let players skip by doing something in the world, not by pressing a button in a menu.

## The first places

These are built, and the user has approved castle, mansion and cave. Keep the intent when changing them.

- **Tutorial island.** Floats in the sky, seen from below as torn rock and roots, with clouds and the real world
  far beneath. Leaving is one-way by nature: you step off. Skipping is the same step, taken early, at any edge,
  with no warning and no question. Whoever skips keeps a teleport tablet that takes 30 seconds to cast and leads
  back. The landing must be safe, and the fall deserves its own moment.
- **Dracula's mansion.** He leaves the cave. A manor with a drive, a dead garden, a great hall, a gallery, a
  library, private rooms and a crypt. Rich and decayed, cold outside and candle-warm inside. Glimpse the master
  early. Windows and curtains matter to a vampire, so let the fight use them.
- **Dragon pit.** Heat, height and hoard. Approach along a burnt rim that shows the size of what lives there
  before the beast itself. Room to dodge breath, cover that burns or melts, a way out.
- **Castles.** Outer wall, gate that can be defended, yard with daily life, keep above. Each layer visible from
  the one before. Different owners show in roofs, banners and repairs, not in a different style.

## In this repository

Places are text plans in `game/assets/land/*.txt` with models, boxes for collision, trails, lanterns, fences
and landmarks. The Bell area is `bell.txt`, the crater is `CRATER` in `game/src/terrain/area.rs`, and the caves
with their halls are in `game/src/terrain/cave.rs`. Boss scripts are `game/assets/bosses/*.luau`.
Tests check who lives where and whether ways are open, so moving a boss means updating them on purpose.
Saved worlds already exist. Work out what happens to a character who stands where a wall will be.

## Done when

Someone who was not told anything finds the way, the thumbnail reads, four view directions work, and
`bellward-review` passes from at least three spots on the main path.
