# Bellward

Run the native Bevy playtest from `game/`:

```sh
cargo run --release --locked -j 3 --bin range
```

Play starts at once. A line at the top names the main keys; click it to dismiss it, or press **H** for the full list. You begin with empty hands and a bag of 100 runes of each element. You stand on the road through the village. All 124 items lie about the world, in the buildings they belong to: walk up to one and press **F** to take it. Two wait beside you: the Herbal with four spell pages, and the Amethyst signet that lets you blink.

Press **1** to queue Arcane, aim at the knight up the road, then hold **left click**. Press **J** once to have them fire a beam back. Aim into their beam to see the two meet.

To fight bots, name the sides at the start. You are always on the first side. `1v2` puts two bots against you, and `2v2` puts one on your side. Every second character on a side is a healer.

```sh
cargo run --release --locked -j 3 --bin range -- --bots 1v2
```

You begin this fight with a sword, light armor, a Herbal with three pages and 100 runes of each element. **R** starts it over. **J** still sets the practice attack, which then takes the place of the first bot.

Press the same number again to stack up to three runes. More runes make the cast stronger and larger. A different number starts over with one rune.

Left click, right click and **Space** cast the three spells of the queued element. The Elements and Help tabs list them. Each cast uses the queued element at its level. Hold the button or key to sustain the cast and release to stop. Press another number while casting to queue your next spell.

| Control | Action |
| --- | --- |
| WASD | Move relative to the camera. Of two opposite keys, the last one pressed counts. |
| Shift | Hold to sprint. Tap to dash in the walking direction, or toward the cursor when standing. |
| 1–5 / Backspace | Queue an element, or add a rune to it / clear the queue |
| Left click / right click / Space | Cast the first / second / third spell of the queued element. With none queued, the clicks use the main hand / off hand item and Space does nothing. |
| Middle click | Cast the queued element on yourself |
| X / C | Use the ring in the first / second ring slot |
| Ctrl | Roll in the movement direction, or toward the cursor when standing |
| F / G | Take the nearest item, log or stone / drop the main hand item |
| Q | Drink a potion |
| I / Tab / H | Open or close the Pack, Elements or Help tab. Click the shirt for the Worn tab. |
| Z and E, or left and right arrows / wheel | Rotate the camera / zoom at a fixed pitch. Over the map, the wheel zooms the map. |
| P | With the mouse on a character: invite them into your party, or accept their invitation. Hold for a second with the mouse on nobody to leave the party. |
| B | With the mouse on a character: make them your friend, or take it back |
| J / K | Cycle the practice partner’s attack / switch among six humans |
| R | Start again |
| Enter or Esc / F1 | Pause and resume; Esc closes an open list or tab first / hide the display |

You wear two rings. Only the Amethyst signet has a power so far: it blinks you toward the cursor, then rests for five seconds. Two of them rest separately. It lies a few steps from the start. A new ring goes in the first empty slot, or replaces the ring in the X slot when both are full.

The bar at the bottom shows health, stamina, your five elements with the runes you have, both rings, the next potion and your arrows. The queued element has a brass frame. The tag above it shows the level, its cost, and the uses left of the page that Space would take, or **No page**. It turns red when you press Space without one. A stone that is dim and struck through cannot be cast now: you have too few runes, or you are frozen or knocked down. The stamina bar gets a red frame and says **Winded** or **Guard broken** until it passes the pale mark. It says **Release Shift** for as long as you hold Shift after a sprint emptied it. A ring counts down its seconds. A thin line above health fills while a spell is cast or gathers, and stays full while you hold one. Rest the mouse on anything for details.

The side panel opens at the bottom right, and you can keep moving and casting while it is open. The mouse does not cast while it is over the bar, the map or the panel. A cast you already hold goes on until you let go.

* **Pack**: 28 places. Left click wears an item, drinks a potion, puts a page in a book, or opens a book or the rune bag above the pack. Right click lists everything you can do. Drag an item to the shirt tab to wear it, or onto the ground to drop it, also a page out of a book. Runes drop 25 at a time that way.
* **Books**: the book you hold shows above the pack. Drag pages between it, the pack and an open book. A page goes from book to book even when the pack is full. The Quill book holds 4 pages, the Herbal 6 and the Clasped book 8. The Travel book stores 24, but you cannot hold it.
* **Worn**: left click puts an item in the pack. The tooltip compares it with the one at your feet.
* **Elements**: click one of the five keys, then an element. An element that already has a key trades places. **Defaults** restores the first set.

A small circle on the ground marks the members of your party in pale blue and your friends in ochre. Whoever is both has the blue one. Only you see your circles, and they are all that friends and party do: spells and weapons hurt and heal everybody alike. A friend is not told. An invitation shows beside the one who sent it and lapses after a minute.

The round map keeps north up. Click the **N**, or choose **Turn with camera** at the top of the Help tab, to let it turn with the view. It shows the river and the sea, cliffs, fields, roads, bridges, docks and every building with its outer walls. Green trees, grey boulders and orange lanterns stand upright on it, and pale dots are items within 3 m. The slim triangles are people and point where they look; yours is ivory. People out of reach show on the rim. The + and - buttons change how much you see, up to 44 m around you.

Choose five different elements from seven. Queue one with a number, then choose its cast:

| Element | Default key | Left | Right | Space |
| --- | --- | --- | --- | --- |
| Arcane | 1 | Beam | Orb | Nova |
| Fire | 2 | Fire | Bolt | Inferno |
| Ice | 3 | Ice | Frost | Lance |
| Life | 4 | Heal | Mend | Revive |
| Wind | 5 | Push | Gust | Vortex |
| Ward | — | Guard | Wall | Dome |
| Storm | — | Chain | Burst | Strike |

The game saves your five slots and the map setting to `target/grounds-bases.json`. Older files with only the slots still load. Leaving the window pauses play. Press **Enter** after returning.

* Levels one, two and three cost 1, 3 and 7 runes of the element. A stream pays this every second. A held area spell or shield pays it every two seconds, and one more rune for a hit, at most one each quarter second. A cast that is cut short before it goes off costs nothing.
* Inferno, Strike, Dome, Revive, Vortex and Lance need their page in the book you hold. Each cast wears it. A fresh page lasts for 5, 8, 6, 3, 8 and 12 casts in that order, then crumbles. The most worn page goes first.
* Middle click with Fire queued dries, warms and thaws you. Wind only dries you. Life heals 8, 13 or 20 health by level. The other elements do nothing on yourself and cost nothing.
* Aim Ice, Fire and Beam directly at your target. Sweep across a character to break contact. Opposing Beam and Heal stop where they meet. Fire and Ice make steam.
* Fire a Lance to strike one target. It freezes a wet character and reflects off Guard. Frost spreads around you.
* Push gathers wind while you hold it and goes off on release. A longer hold sends it farther. Gust gathers, bursts, then blows a weaker steady wind for as long as you hold it.
* A held Nova, Burst, Frost, Mend or Revive stays as a calmer field that shows its reach. A held shield shows weak spots where it was hit, and they close in about a second.
* Vortex pulls nearby characters and loose materials around the point you choose. The first burst of Gust knocks back anyone its edge reaches.
* When you let go of a beam, fire or ice stream, the part in the air flies on and still hits. It costs no runes.
* Guard and a carried shield lose stamina by the damage they stop. At zero they drop and you stagger. You can raise one again at 25 points. Wall and Dome cost no stamina.
* Hold Inferno to brace and charge for up to 0.85 seconds, then release to fire. Guard plants your feet and locks your shield direction.
* A sprint costs 12 stamina a second, a dash 15 and a roll 30. An empty bar ends the sprint until you let go of Shift and have 25 points again. Stamina returns after 0.7 seconds without use.
* A dash is shorter than a roll and does not protect you. Both cut a cast short.
* Press Ctrl up to 0.2 seconds early and the roll starts as soon as it can. Press an action during a roll or dash and it starts at the end.
* With free hands you turn toward your running direction. Any action turns you back.
* Roll under beams, small orbs and swords, and through a Strike that lands meanwhile. Knives and wind can still hit you. A blink cancels a charge.
* Aim Heal at a wounded character and hold. It locks onto the first character it reaches and follows them while either of you moves. It lets go when you release, get interrupted, or lose reach or a clear line for a third of a second. Mend restores nearby living characters over time. Revive raises fallen characters within 4.1 metres at half health after a short delay.
* Walk into the shallows and swim toward the center. Lightning conducts through the water.
* Wet clothes darken and drip. Ice locks a wet character in their current pose until the ice breaks or fire thaws it. Fire, wind or crossing a shield dries them. Returning to the water puts out burning clothes once they get wet again.
* Take the axe, clear the queue and hold **left click** near a pine. It falls after six swings, and logs break free shortly after landing. Arcane spells also cut trees, but wards leave them standing. Fire ignites them, and Ice puts them out.
* Take the pickaxe and hold **left click** near a boulder to mine it, also with six swings. At level one, Beam cuts through a boulder in about eight seconds and a pine in four. Fire only heats stone. Take logs and stones with **F**; each fills one place in the pack. Weapons and tools stay stowed while swimming.
* Take a bow and arrows, then hold **left click** to draw and release to shoot. A longer draw shoots faster and hits harder. Arrows drop with distance and stick in wood, stone and ground. Rolling, getting knocked down or swapping items cancels the shot.
* Knives alternate a thrust and a slash, in either hand. Hold **right click** with a shield to stop weapons and arrows from the front and halve spell damage.
* Taking an item drops whatever it replaces. Better metals hit harder, and armor softens weapon hits. Health potions restore 45 health. Stamina potions fill your stamina and double its return for 15 seconds. Tablets and materials have no use yet.
* Wind and blasts knock characters over. A living one gets up again. A killed one stays down until Revive or a reset, and so do you. Use R to restart.

The native playtest uses six humans in `assets/humans/` and 124 item models in `assets/items/`. `src/character/stance.rs` poses the characters each tick and `src/character/models.rs` maps the pose to their joints. `src/character/dress.rs` chooses which body regions show and where worn, held and slung items sit. `src/character/loose.rs` lays items on the ground. `src/range/figures.rs` uploads every mesh once and moves only matrices after that. Rapier simulates the falls. Loose wood and rock use a simpler model. Every body has a height: `src/sim/solid.rs` knows the walls, floors, stairs, bridges and docks, and `src/terrain.rs` the river, the sea and the cliffs. There are no mobs.

## The world

260 by 162 m, five times the size of the old training grounds. One screen shows about 20 by 15 m, and 50 by 38 m zoomed all the way out; a walk from end to end takes about a minute.

| Area | Where | What stands there |
| --- | --- | --- |
| Village | middle | Inn, square, market, smithy, watchtower, houses, barn, pond |
| Castle | east | The castle on its rise above the village |
| Mine | north-west, across the bridge | Headframe, smelter, miners' row, cliffs |
| Abbey | north, between mine and village | A ruin with its graves |
| Timber camp | south-west | Sawmill, lodge, huts, tree houses |
| Farms | south, across the river | Two mills, farmhouse, long barn, granary, fields, orchard |
| Harbor | south-east, across the stone bridge | Guildhall, warehouse, town houses, boathouse, docks |
| Lighthouse | on the eastern headland | A wizard lives in it, from the hall up to the lamp |

`assets/world.txt` describes the land: river, sea, cliffs, bridges, docks, boats, woods, fields and the orchard. `src/terrain.rs` reads it once for the rules, the drawing and the map, so they cannot disagree. Buildings, roads and yards are in `assets/buildings/town.txt`. `src/sim/start.rs` says who stands where, which items lie in which building, and where trees and boulders grow. `tests/layout.rs` checks that buildings keep clear of each other, the water, the cliffs, the fields and the roads.

The old field with its rows of items is still there for the rule tests and the capture scenes of spells (`Server::grounds`).

## Buildings

Walk into a building, or behind one that hides you, and it opens up at the floor you stand on. **Roofs** at the top of the Help tab can keep all buildings open. Behind a tree you show as a plain silhouette. Walls, furniture and rails are solid, doors let you through, and stairs lead to every floor. Spells and arrows stop at walls and act only on their own floor.

A building is a text file in `assets/buildings/`: rooms, walls, openings, stairs, roof and furniture on a 2 m grid, with straight and 45 degree walls. The commands are listed at the top of `src/build/plan.rs`. `town.txt` says what stands where, turned by any angle; add a new plan's name to `PLANS` in `src/build/town.rs`.

Everything else follows from the plan: corners, sill beams and stone ledges between materials, gables, valleys, chimneys, rails, posts, battlements and door stones. A wall material is one row of `MATERIALS` in `src/build/material.rs` with a family (hard, framed or loose), a rank and a way to lay it. The joins look only at family and rank, so a new row works with every other material at once. `tests/buildings.rs` checks every pair.

`ruin field 6 2 0,0 5,0` makes a broken wall that goes from six courses down to two. `roof violet skirt` lays a ledge of roof round a narrower storey. `ground water` lets a building stand in the river or the sea. `hang` leaves out the posts under a storey.

Props for one trade, such as a miner's cart or a wizard's globe, are in `src/build/crafts.rs`. `tests/buildings.rs` walks through every plan and names each door, bed or stair that nobody can reach.

The ground follows too. Every outer wall gets a bank of soil with stones and weeds, open at the doors. Without a word in the plan the wall material decides how it looks; `ground gravel` changes it for the whole building and `ground flags 0,4 4,4` for one side. `bed`, `yard` and `path` lines add the rest:

| Line | Choices |
| --- | --- |
| `ground SOIL`, `yard SOIL`, `path SOIL WIDTH` | `dirt`, `grass`, `gravel`, `mulch`, `tilled`, `flags`, `cobbles`; paths also `steps` and `planks`; `ground` also `water` |
| `bed PLANTS EDGING` | `flowers`, `herbs`, `shrubs`, `greens`, `mixed`, `bare`; held by `stones`, `logs`, `boards` or `open` |
| Single plants, placed like furniture | `bush`, `grass`, `flowers-gold`, `lavender`, `cabbage`, `leek`, `ivy` |

Paths between buildings are lines in `town.txt`, such as `path cobbles 2.4 inn square@3.5,0.2`: from a door to a place in another plan. `src/build/land.rs` bakes all of it into one map that the ground shader, the planting and the minimap read. The plan `paths` shows every kind once.

Paths and yards wander off the lines you give them: the rim strays, the width changes and an end that leads nowhere gets narrow. Stones of all plans lie on one pattern, so a path runs into a yard without a seam, and they are cut to fit round walls, floors and beds. Beds held by logs or boards stay straight. A room with the floor `bare` has the ground as its floor, so a yard can run on under a roof.

Each part is a recipe plus a place. Equal recipes share one mesh across all buildings, and an edit replaces only the parts it changes.

Capture scenes: `town/inn` shows a building, `town/inn/1` its upper floor, `town/inn//3/8` moves the player 3 m right and 8 m down from its middle.

## Where things are

| Path | Contents |
| --- | --- |
| `src/sim.rs`, `src/sim/` | Rules: movement, spells, weapons, items, falls, damage |
| `src/link.rs`, `src/link/`, `src/bin/world.rs` | Saved worlds, characters with scripts, and the MCP server |
| `src/bots.rs`, `src/bots/` | Bots: what they see, what they can want, the brains, and fights without a window |
| `src/spells/` | One file per spell family, plus shared strokes and the extras for stacked runes |
| `src/build/` | Buildings: plans, materials, joins, roofs, furniture and the village |
| `src/world/` | Ground, water, cliffs, bridges, docks, boats, fields, trees, boulders and lanterns |
| `src/character/` | Poses, worn and held gear, model loading, items on the ground |
| `src/range/` | The native game: window, input, capture scenes and `ui/` |
| `web/` | Shaders for both renderers, and the browser spell viewer |
| `assets/humans/`, `assets/items/` | Six humans and 124 items, listed in `assets/items/CATALOG.md` |
| `tools/` | Scripts that bring in changed models |

## Earlier browser spell viewer

The viewer retains the staged effects, mannequins and single-hand controls. Use the native game above for the terrain, character movement and elemental loadout.

Use Python 3, Rust with the `wasm32-unknown-unknown` target, and a browser with WebGPU or WebGL 2.

```sh
python3 preview.py
```

Open [the range](http://127.0.0.1:46240/). The range automatically uses WebGL 2 when WebGPU is unavailable, including in LibreWolf. Both renderers use the same simulation and shaders. Browsers without floating-point color targets use a narrower brightness range.

The local server builds the WebAssembly client and translates the WGSL shaders to GLSL with Naga at startup. It keeps the browser files together in memory so a rebuild cannot mix new geometry with old shaders. Restart `preview.py` after editing the range, then refresh open tabs.

* **Spells** opens each cast on a key pose. Press Space to play, or drag the timeline. The diamond restores that pose.
* **Interactions** pairs spells. Try [beam deflection](http://127.0.0.1:46240/#beam-deflection) or [steam](http://127.0.0.1:46240/#steam-cloud).
* **[Free cast](http://127.0.0.1:46240/#cast/arcane-beam)** lets you move with WASD and aim with the mouse. Left-click to cast. Pick a rival spell to test a counter. The gold practice dome starts above and left of your character and stays up independently of the rival. Walk inside to cast through it.

Hold Shift while moving to sprint. Choose **Sprint drill** in the Rival list to practice leading a moving target.

| Cast | Movement |
| --- | --- |
| Arcane beam, Fire stream, Lightning chain, Arcane orb | Hold to channel at reduced speed. The orb fires every 0.45 seconds. |
| Forward shield | Hold to plant your feet and lock your facing. |
| Large fireball | Stand still while charging. Adjust your aim and release to fire. |
| Other spells | Tap once. You can keep moving. |

Use Q and E to rotate, the wheel to zoom and R to reset the camera. Press F to expand the browser view.

The [Arcane beam study](http://127.0.0.1:46240/#arcane-beam) uses a darker meadow so you can see the reflected light. Restart plays the 3.5-second cast from the windup. The beam hits the stone at 0.35 seconds and cuts off at 2.2 seconds. Free cast skips the windup. The beam travels fastest at launch and reaches full range in seven ticks. Release stops damage immediately. The core fades over four frames, then the cracks cool.

Stone hits throw chips and dust, then settle into a smaller spray of sparks. Shield hits scatter gold sparks along the ward. Pause and press `.` to inspect the impact one frame at a time.

The [Arcane orb](http://127.0.0.1:46240/#arcane-orb) launches at 55 world units per second and slows to 37 over 0.15 seconds. It reaches the boulder in nine ticks. In [Bolt rebound](http://127.0.0.1:46240/#bolt-rebound), the shield redirects the shot and gives it a fresh burst of speed.

[Arcane nova](http://127.0.0.1:46240/#arcane-nova) sends streaks of the orb’s plasma outward from the caster. The blast slows as it reaches its full radius of 4.25 units in 0.26 seconds. All three arcane spells shed small embers that float upward and fade. The embers deal no damage.

### Fire

* Hold [Fire stream](http://127.0.0.1:46240/#fire-stream) near a target to catch it. Sweep past the target to break the lock. New fire follows your hand. Fire already in flight keeps traveling and can hit while you hold the button. Release stops damage immediately.
* In [Free cast](http://127.0.0.1:46240/#cast/fire-stream), sweep across the practice dome or aim at the boulder. Fire splits around stone and rolls back from shields.
* Tap [Quick fireball](http://127.0.0.1:46240/#quick-fireball) for a fast shot. The forward shield reflects both fireballs. Walls and domes absorb them.
* Hold [Large fireball](http://127.0.0.1:46240/#cast/large-fireball) for up to 0.85 seconds. Charge increases speed, recoil, damage and blast radius. The fireball explodes on contact or at the aimed distance, up to 12 units from the hand.
* Compare [Direct and splash](http://127.0.0.1:46240/#direct-and-splash) with [Sprint dodge](http://127.0.0.1:46240/#sprint-dodge). A fully charged direct hit costs 56 health. Splash starts at 70% of direct damage and falls to zero at the edge. The direct target takes one hit.
* [Wind](http://127.0.0.1:46240/#fanned-flame) widens the jet and bends it downwind. [Ice](http://127.0.0.1:46240/#steam-cloud) turns incoming flames to steam where the spells meet.

### Wind, ice and healing

* [Wind push](http://127.0.0.1:46240/#wind-push) sends a gust forward. [Wind burst](http://127.0.0.1:46240/#wind-burst) pushes outward. Watch the grass and leaves to read the direction. Crosswinds bend fireballs in flight.
* [Ice stream](http://127.0.0.1:46240/#ice-stream) and [Cold flash](http://127.0.0.1:46240/#cold-flash) slow movement and acceleration. Fire thaws a chilled target.
* [Heal beam](http://127.0.0.1:46240/#heal-beam) sends mist toward a target. [Heal radius](http://127.0.0.1:46240/#heal-radius) restores nearby health. Both clear heat and frost. [Revive](http://127.0.0.1:46240/#revive) also raises fallen mannequins.

### Lightning

* [Strike](http://127.0.0.1:46240/#lightning-strike) flashes under the cursor and leaves a temporary scorch mark. A faint return stroke deals no extra damage. Aim at the practice dome to intercept the bolt above the ground.
* [Burst](http://127.0.0.1:46240/#lightning-burst) sends forks from both hands. They stay where you cast as you move or turn. The pulse hits exposed targets within 4.1 units once.
* [Chain](http://127.0.0.1:46240/#lightning-chain) jumps to a fresh path when you swing your aim. Old trails fade in place without dealing damage. A chilled target extends the next jump from 4.6 to 6.5 units.

The first shock causes a brief flinch. Targets keep their stance, movement and active spells.

### Shields

The [forward shield](http://127.0.0.1:46240/#forward-shield) forms a partial dome. Aim before you hold the button. Your position and facing lock until you release it. The curved surface reflects beams and orbs. The open back leaves you vulnerable to horizontal attacks. A strike from above cannot hurt the caster while the guard holds.

The [wall](http://127.0.0.1:46240/#shield-wall) and [dome](http://127.0.0.1:46240/#dome-shield) absorb those attacks. A Nova stops wherever it meets cover. The exposed mannequin takes the hit and slides back. A shield raised after the wave passes cannot stop it.

| Interactions | Forward shield | Wall | Dome |
| --- | --- | --- | --- |
| Beam | [Deflect](http://127.0.0.1:46240/#beam-deflection) | [Wall hit](http://127.0.0.1:46240/#beam-on-wall) | [Dome hit](http://127.0.0.1:46240/#beam-on-dome) |
| Orb | [Rebound](http://127.0.0.1:46240/#bolt-rebound) | [Wall hit](http://127.0.0.1:46240/#orb-on-wall) | [Dome hit](http://127.0.0.1:46240/#orb-on-dome) |
| Nova | [Guard](http://127.0.0.1:46240/#nova-guard) | [Wall hit](http://127.0.0.1:46240/#nova-on-wall) | [Dome hit](http://127.0.0.1:46240/#nova-on-dome) |
| Lightning strike | [Overhead hit](http://127.0.0.1:46240/#strike-on-guard) | No roof | [Three roof hits](http://127.0.0.1:46240/#strike-on-dome) |
| Fire stream | [Guard](http://127.0.0.1:46240/#fire-on-guard) | [Wall](http://127.0.0.1:46240/#fire-on-wall) | [Dome](http://127.0.0.1:46240/#fire-on-dome) |

## Capture the native game

Set `RANGE_CAPTURE` to a file prefix and `GROUNDS_SEQUENCE` to scenes in the form `name,frames,zoom,yaw,overlay`, separated by semicolons. Each frame saves as a numbered PNG without opening a window. Use a spell or weapon label as the name and add `*2` or `*3` for more runes. The overlay is `hits`, `hud` or empty. `src/range/lineup.rs` and `src/range/casts.rs` list scenes for streams, shots and gathered or held casts, `src/range/rules_demo.rs` and `src/range/ui/demo.rs` for rules and the interface, such as `swing/Ice*3` and `cast/Push*3%full`.

```sh
RANGE_CAPTURE=/tmp/beam GROUNDS_SEQUENCE="Beam*3,40,1,0,hud" cargo run --release --locked -j 3 --bin range
```

`RANGE_BENCH="9,-1,0.395;0,2,0.79,7.15"` plays without a window at each place `x,z,zoom` and prints frame times. A fourth number moves the player east at that pace. `RANGE_SHOTS=/tmp/live` also saves pictures of live play, which blends between ticks as captures do not. `RANGE_PLAIN=1` sends the whole world with every frame instead of keeping it on the graphics card.

The scene `line/K03+L03/A01+J02@Sword.7%run` lines up the six humans in chosen gear, holding a tick of an action. `src/range/lineup.rs` lists the variants.

## Bring in changed models

`tools/bring_in_models.py` rebuilds `assets/humans/`, `assets/items/` and `assets/placements.json` from the models that `../art/build.sh` builds. Run it without an argument after a build. It changes nothing if a built model is missing. If a placement changed, also run `tools/sample_placements.py`. It writes the points that `tests/models.rs` compares with the game's own placement.

## Bots

A bot plays one character through the same `Pad` a player fills. The simulation cannot tell them apart. `src/bots/view.rs` holds what a bot sees: only what is inside a player's picture, and late by its reaction time. `src/bots/orders.rs` holds what it can want, such as keeping a distance or casting at somebody, and turns that into buttons with a limited turning speed and an error of the aim. `src/bots/brains.rs` holds the brains `fighter`, `quiet_fighter`, `healer`, `guard`, `grazer`, `beam_holder` and `careful`.

`src/bots/arena.rs` tells a brain at the start who is on its side and whom to fight. The world itself knows no sides.

`View`, `Orders` and `Temper` can be written as JSON. Places have `x` and `y`, times are in seconds, spells have the names from the table above, and items have their catalog ID. A `Change` holds only the orders that are new. Whatever it leaves out stays as it was.

A brain that returns an error stops alone. `careful` plays on in its place, and `Bots::reports` keeps the message, the line, the view and the last orders.

Let two sides fight without a window, here 200 times:

```sh
cargo run --release --locked -j 3 --bin arena -- fighter,healer quiet_fighter,quiet_fighter 200
```

`bots::arena::fight` runs one fight and returns the winner, the length, the damage and healing of each character, the falls with their cause, and the casts by kind. The capture scenes `bots-1v1` and `bots-2v2/7` show fights without a player. The number after the slash is the seed.

## Worlds with characters that authors lead

A saved world holds named characters. Each one is moved by a Luau script, and its author reads and changes the script over MCP while the game runs.

```sh
cargo run --release --locked -j 3 --bin world -- add yard Ash
cargo run --release --locked -j 3 --bin world -- run yard
cargo run --release --locked -j 3 --bin range -- --world yard
```

`add` takes `--human 1` to `6` and `--kit fighter`, `healer` or `guard`. Scripts choose friends with `befriend` and form parties with `invite` and `join`. `src/bots/bonds.rs` keeps both by name, and no rule of the game reads them. It writes the token to a file that only you can read and prints the path. `list` and `remove` do what they say. `run` has no window and ends with Ctrl+C. `range --world` puts you among the characters. K and J do nothing there, and R only lets go of the keys. Both listen on `127.0.0.1:46250`, or on the port after `--port`. Only one process can hold a world.

A world lies in `$XDG_DATA_HOME/bellward/worlds/NAME`, usually `~/.local/share/bellward/worlds/NAME`, with one file for each character. Changes are written at once for scripts and notes, and every 10 s for the rest. The file before stays as `.old`. A file that cannot be read is put aside with `.broken` in its name.

`src/link/world.rs` answers the authors between two ticks. `src/link/script.rs` lets a script play as a bot. `src/link/spar.rs` runs practice fights on threads of their own. `src/link/sheet.rs` keeps the files, and `src/link/shelves.rs` holds what an author can look up. The handbook for scripts is in `../mind/guide`. `src/link/moment.rs` keeps the land, the things and everybody's body as one moment in `world.json`, and `src/link/stand_in.rs` brings back runes, trees and items until gathering and crafting do.

Whoever a player or a script leads becomes a ghost at health 0. It stays within 3 m of its body, where anybody can revive it. Hold F for 2 s to give up: the body becomes a grave, and the ghost begins at the start place. Hold F for 2 s at your own grave to rise with 40 health and all your things. A character with a script does both by itself after a minute unless the script decides otherwise. `src/sim/ghost.rs` has the rules and `src/world/grave.rs` the picture.

`cargo test --release --test scripts -- --ignored --nocapture` prints how the handbook's fighter does and what scripts cost.

## Scope

`src/sim.rs` resolves the commands of any number of characters at 60 ticks per second. In the native game, `src/range/grounds.rs` supplies player and drill input to `Server::play_step` in `src/sim/play.rs`. The server owns movement, charge, projectile paths, collisions, damage and recovery. Renderers read snapshots and draw smoke, sparks and light locally. The client and server run in one process. Multiplayer transport is still future work. Only the earlier spell viewer keeps the player at one health point.

### Multiple clients

For a network match, run one `Server` for the match. Send each player's commands with a sequence number and tick. Preserve press and release order so a short tap survives a gap between packets. The server measures charge time and resolves hits.

Send each client the last accepted input number and the authoritative state. Include positions, velocities, active casts, projectile paths and contact events with their ticks. Each client can predict its own movement, replay inputs after a correction and interpolate the others between snapshots. Smoke, dust and sparks stay local.

`tests/combat.rs` checks two views at 20 and 30 frames per second against a server without a renderer. It also compares Free cast at 30 and 120 frames per second. They do not simulate network delay or packet loss.

### Renderer

The world is lit as lantern dusk. `src/world/ground.rs` holds the palette, turf, path, planting, haze and shadows. `src/world/pond.rs` builds the pond bed, bank, plants and surface. `src/world/wild.rs` shapes the pines and boulders, while `src/world/landscape.rs` handles their damage. Trees, rocks, plants and loose items are built once and redrawn until their state changes. The shading is the "Lantern dusk" block of `web/ink.wgsl`, and `src/range/figure.wesl` gives characters and items the same light. The other browser scenes keep their own backdrop.

`src/spells/magic.rs` builds world-space surfaces and camera-facing strokes. `src/spells/beam.rs` handles the arcane beam and shared impact effects. `src/spells/orb.rs` draws the bolt, its trail and the grass moving beneath it. `src/spells/stream.rs` draws the beam and the ice stream of the training grounds along the path they flew, which `src/sim/flow.rs` records. `src/spells/blaze.rs` draws fire there, and `src/spells/air.rs` draws wind. `src/spells/lance.rs` and `src/spells/frost.rs` draw the ice spells. `src/spells/held.rs` draws Nova, Burst, Frost, Mend and Revive while you hold them, `src/spells/casting.rs` grows the Orb and the Lance in the hand, and `src/spells/own.rs` draws an element cast on yourself. `src/sim/memory.rs` records what these pictures need. No rule reads it. `src/spells/nova.rs` shapes the radial blast and its streaks. `src/spells/healing.rs` draws Heal, Mend and Revive in the training grounds. The browser uses `web/bloom.wgsl`; the native client uses Bevy bloom.

Run `cargo test --locked -j 3 --no-default-features` for the shared simulation and geometry tests. `cargo test --release --test long -- --ignored` plays 24 minutes of random input and checks the rules after every tick.
