# Bellward

Run the native Bevy playtest from `game/`:

```sh
cargo run --release --locked -j 3 --bin range
```

To play with other people, [join a world server](#join-a-world-server).

Play starts at once. A line at the top names the main keys; click it to dismiss it, or press **H** for the full list. You begin with empty hands and a bag of 100 runes of each element. You stand on the road through the village. Walk up to an item and press **F** to take it. Two wait beside you: the Herbal with four spell pages and the Amethyst signet that lets you blink. Look in the village buildings for supplies and in the woods and fields for things to gather.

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
| V, or the back button of the mouse | Tap to walk to the cursor, round walls and trees, through doors and over stairs and bridges. Hold to follow the cursor until you let go. |
| Shift | Hold to sprint. Tap to dash in the walking direction, or toward the cursor when standing. |
| 1–5 / Backspace | Queue an element, or add a rune to it / clear the queue |
| Left click / right click / Space | Cast the first / second / third spell of the queued element. With none queued, the clicks use the main hand / off hand item and Space does nothing. |
| Middle click | Cast the queued element on yourself |
| X / C | Use the ring in the first / second ring slot |
| Ctrl | Roll in the movement direction, or toward the cursor when standing |
| F / G | Take the nearest item, log or stone. Hold it at a tree, a rock or a plant to work there / drop the main hand item |
| Q | Drink an Antidote for poison, then Health for wounds, Stamina below half or Endurance for a long run. One potion per press. |
| Hold N | Throw a lasso at the wild mount under the cursor and hold against its pull |
| M | Ride, care, feed, unload, revive or whistle. Press again in the saddle to get off |
| I / Tab / H | Open or close the Pack, Elements or Help tab. Click the shirt for the Worn tab, the bars for the Skills tab and the key caps for the Keys tab. |
| Z and E, or left and right arrows / wheel | Rotate the camera / zoom at a fixed pitch. Over the map, the wheel zooms the map. |
| P | With the mouse on a character: invite them into your party, or accept their invitation. Hold for a second with the mouse on nobody to leave the party. |
| B | With the mouse on a character: make them your friend, or take it back |
| O / U | With the mark of the world: lead the character under the cursor / fly as a wisp. Press the same key to return. |
| J / K | Cycle the practice partner’s attack / switch among six humans |
| R | Start again |
| F5 | Read `assets/balance.txt` again |
| Enter | Talk. Tab switches between near and party, Enter sends, Esc closes. After a pause it goes on |
| T | Open [Trade](../docs/bellward/world.md#trade-shops-and-old-world-coins). A chest has its own window: see [Chests](#chests). |
| Esc / F1 | Pause and resume; it closes an open list or tab first / hide the display |

These are the keys at the start. The Keys tab changes the configurable bindings and their names on screen.

To trade, stand within four metres where you can see each other. Enter commands in the Trade panel. Check both offers and confirm the same revision. Esc hides the panel; `cancel` ends the deal. A dropped item is still free for anyone to take.

A tapped walk goes on while you sprint, dash, talk, drink or look through the tabs. A direction key, a roll, a cast, a ring or work ends it, and so does a fall. If something stands under the cursor, you stop beside it. While you hold the key, you take a way round only if it is short, and otherwise slide along the wall. You can roll and cast meanwhile.

You wear two rings. Only the Amethyst signet has a power so far: it blinks you toward the cursor, then rests for five seconds. Two of them rest separately. It lies a few steps from the start. A new ring goes in the first empty slot, or replaces the ring in the X slot when both are full.

The bar at the bottom shows health, stamina, your five elements with the runes you have, both rings, the next potion and your arrows. The queued element has a brass frame. The tag above it shows the level, its cost, and the uses left of the page that Space would take, or **No page**. It turns red when you press Space without one. A stone that is dim and struck through cannot be cast now: you have too few runes, or you are frozen or knocked down. The stamina bar gets a red frame and says **Winded** or **Guard broken** until it passes the pale mark. It says **Release Shift** for as long as you hold Shift after a sprint emptied it. A ring counts down its seconds. A thin line above health fills while a spell is cast or gathers, and stays full while you hold one. Rest the mouse on anything for details.

The side panel opens at the bottom right, and you can keep moving and casting while it is open. The mouse does not cast while it is over the bar, the map or the panel. A cast you already hold goes on until you let go.

* **Pack**: 28 places. Left click wears an item, hangs a tool on the belt, drinks a potion, puts a page in a book, or opens a book or the rune bag above the pack. Right click lists everything you can do. Drag an item to the shirt tab to wear it, or onto the ground to drop it, also a page out of a book. Runes drop 25 at a time that way.
* **Books**: the book you hold shows above the pack. Drag pages between it, the pack and an open book. A page goes from book to book even when the pack is full. The Quill book holds 4 pages, the Herbal 6 and the Clasped book 8. The Travel book stores 24, but you cannot hold it.
* **Worn**: left click puts an item in the pack. The tooltip compares it with the one at your feet. The row below is the tool belt, with one place for each kind of tool.
* **Skills**: the level of all eighteen skills. The line under a skill shows the way to its next level. In a world with a race, each team has a line with its points above them.
* **Elements**: click one of the five keys, then an element. An element that already has a key trades places. **Defaults** restores the first set.
* **Keys**: two places for each action. Click one, then press a key or a mouse button; Esc keeps the old one. A right click empties a place. A key that another action has trades places with it. **Defaults** restores the first set. Esc and the wheel are fixed, and the mouse always works on the panels.

A small circle on the ground marks the members of your party in pale blue and your friends in ochre. Whoever is both has the blue one. Only you see your circles. You can still hurt each other. A Packfang knife hits harder within 6 m of a party member. The spiderlings of a Brood staff spare your party. A friend receives no notice. A party also hears what its members say to it, and it can [teleport together](#teleport-circles). An invitation shows beside the one who sent it and lapses after a minute.

A small sand-coloured ring marks where a tapped walk ends, and a red cross flashes at a place without a way. Only you see them.

**Enter** opens a line at the bottom left. While it is open, every key writes and none plays. **Near** is heard by whoever can see you or whom you can see, so also in and out of a house, **Party** by your party wherever they are, dead or alive, and by nobody else. The newest lines you heard stand above it, those of the party in pale blue. They fade after 12 seconds and show again while the line is open. A text holds 200 letters, and nobody says more than four in eight seconds. Put in the name of the character you mean; without one, whoever you talked with in the last minute answers, else the nearest who hears you. Whoever is spoken to stops, turns to you and stays until 20 seconds after the last word; a blow, a cast or a new script ends that.

What lies on the ground belongs to whoever takes it first, also what somebody has just given to a friend.

The round map keeps north up. Click the **N**, or choose **Turn with camera** at the top of the Help tab, to let it turn with the view. It shows the river and the sea, cliffs, fields, roads, bridges, docks and every building with its outer walls. Green trees, grey boulders and orange lanterns stand upright on it, and pale dots are items within 3 m. The slim triangles are people and point where they look; yours is ivory. People out of reach show on the rim. The + and - buttons change how much you see, up to 44 m around you.

Choose five different elements from seven. Queue one with a number, then choose its cast:

| Element | Default key | Left | Right | Space |
| --- | --- | --- | --- | --- |
| Arcane | 1 | Beam | Orb | Nova |
| Fire | 2 | Fire | Bolt | Inferno or Breath |
| Ice | 3 | Ice | Frost | Lance |
| Life | 4 | Heal | Mend | Revive |
| Wind | 5 | Push | Gust | Vortex |
| Ward | — | Guard | Wall | Dome |
| Storm | — | Chain | Burst | Strike |

The game saves your five slots, the choices at the top of the Help tab and the keys you changed to `~/.config/bellward/settings.json`, or to `bellward/settings.json` under `$XDG_CONFIG_HOME`. Without that file it reads the older `target/grounds-bases.json` once and leaves it as it is. The game goes on while you are in another window. Your character lets go of everything and stands still, and can be hurt. **Escape** pauses.

* Levels one, two and three cost 1, 3 and 7 runes of the element. A stream pays this every second. A held area spell or shield pays it every two seconds, and one more rune for a hit, at most one each quarter second. A cast that is cut short before it goes off costs nothing.
* Inferno, Strike, Dome, Revive, Vortex and Lance need their page in the book you hold. Each cast wears it. A fresh page lasts for 5, 8, 6, 3, 8 and 12 casts in that order, then crumbles. The most worn page goes first.
* The Dragon book comes with a Breath page. With that page in the book you hold, queue Fire and press **Space** for Breath. Its flames spread on impact. After five casts the page crumbles and **Space** selects Inferno again.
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
* A Strike marks its place for 0.4 seconds before it falls. The mark follows nobody: run or roll out of it.
* Roll under beams, small orbs and swords, and through a Strike that lands meanwhile. Knives and wind can still hit you. A blink cancels a charge.
* Aim Heal at a wounded character and hold. It locks onto the first character it reaches and follows them while either of you moves. It lets go when you release, get interrupted, or lose reach or a clear line for a third of a second. Mend restores nearby living characters over time. Revive raises fallen characters within 4.1 metres at half health after a short delay.
* Walk into the shallows and swim toward the center. Lightning conducts through the water.
* Wet clothes darken and drip. Ice locks a wet character in their current pose until the ice breaks or fire thaws it. Fire, wind or crossing a shield dries them. Returning to the water puts out burning clothes once they get wet again.
* Hang the bronze axe on your belt and hold **F** at a pine. It falls after six swings, and the logs go in your pack. With the axe in your hand, **left click** does the same. Arcane spells also cut trees and leave three logs on the ground, but wards leave them standing. Fire ignites them, and Ice puts them out.
* Do the same with a pickaxe at a boulder. See [Gathering](#gathering). At level one, Beam cuts through a boulder in about eight seconds and a pine in four. Fire only heats stone. Take loose logs and stones with **F**; each fills one place in the pack. Weapons and tools stay stowed while swimming.
* Take a bow and arrows, then hold **left click** to draw and release to shoot. A longer draw shoots faster and hits harder. Arrows drop with distance and stick in wood, stone and ground. Rolling, getting knocked down or swapping items cancels the shot.
* Knives alternate a thrust and a slash, in either hand. Hold **right click** with a shield to stop weapons and arrows from the front and halve spell damage.
* If you take an item, you drop whatever it replaces. Better metals hit harder, and armor softens weapon hits. The pack describes each of the 27 rare powers. You cannot craft these items.
* An Antidote stops poison at once. Health potions restore 45 health. Stamina potions fill your stamina and double its return for 15 seconds. Endurance potions halve the cost of a sprint, a roll and a dash for 3 minutes.
* A teleport tablet takes you to its [circle](#teleport-circles). The sickle, hammer, needle and chisel hit no harder than a fist. Runes, potions, arrows, feathers and arrowheads of one sort share a place in the pack.
* Wind and blasts knock characters over. A living one gets up again. A killed one stays down until Revive or a reset, and so do you. Use R to restart.

The native playtest uses six humans in `assets/humans/` and item models in `assets/items/`. `src/character/stance.rs` poses the characters each tick and `src/character/models.rs` maps the pose to their joints. `src/character/dress.rs` chooses which body regions show and where worn, held and slung items sit. `src/character/loose.rs` lays items on the ground. `src/range/figures.rs` uploads every mesh once and moves only matrices after that. Rapier simulates the falls. Loose wood and rock use a simpler model. Every body has a height: `src/sim/solid.rs` knows the walls, floors, stairs, bridges and docks, and `src/terrain.rs` the river, the sea and the cliffs. `src/sim/beasts.rs` holds the animals.

## The world

The island has over 420,000 square metres of dry land. You start on River road in the south-east. The old village, its roads and the surrounding farms have kept their coordinates. One screen shows about 20 by 15 m, and 50 by 38 m zoomed all the way out.

| Area | What to look for |
| --- | --- |
| South beach | Tide pools, coconut palms, a wreck and Smugglers' cave |
| Flower meadows | Beehives, the orchard, a flower ring, Unicorn hollow and the Old Bell in the east |
| Hill woods | Pine and birch, rapids, Goblin burrow and the ogre camp |
| Desert | [Sandgate](#sandgate), the [Oath Ring](#the-oath-ring), the oasis and the tomb. The tracks give firmer footing than the sand. Camels keep their speed on both. |
| Swamp | Huts on stilts, the sinkhole and bridges over black water. Stay on the tracks to avoid the mud. |
| Snowy tundra | A hot spring, holes in the ice, the trappers' hut, Bear den and the Troll cave. Footprints fade in the snow. |
| Haunted forest | The graveyard, the crypt and the chapel ruin |
| Volcanic wasteland | [The dragon pit](#the-dragon-pit), an old smelter, smoking vents and a stream of lava |

An island hangs in the sky in the north-east corner of the map, where no land and no sea reaches. `assets/land/isle.txt` has its pieces, ways, brooks and loose rocks; `src/terrain/isle.rs` reads them, `src/sim/isle.rs` has the fall and `src/world/isle.rs` draws sky, clouds, fall and the land far below. Whoever steps over the edge falls and lands unharmed by the village. New characters [wake up there](#the-island-in-the-sky).

The mine, Troll cave, crypt, sinkhole, tomb, volcanic shaft and the Sunken Fort open into one cave. Walk down the steps for the underground map. 1.3 kilometres of passages with five loops lead round the hall of the Spider Queen, so nobody has to cross it. Each part has its own rock, floor, main light and landmark: timber and rails in the mine, pillars of basalt below the wasteland, webs, ice, snow, dripstone at the pool, giant mushrooms, camps of goblins behind stakes, a tree in the sinkhole, a dry river, the yard and the quarry where the masons of Deepgate cut their kings, and the painted halls of the desert kings. The other four caves each have one entrance. Things dropped underground stay below. A grave needs clear ground under the sky.

**The hall of the Spider Queen** has three mouths. Silk that grows thicker, prey wrapped at the walls and the skins that she shed announce her at each. On the way from the volcanic shaft the skins grow, and the last one stands over the passage like a gate. A funnel of silk full of glowing eggs marks the back wall.

**Deepgate** lies on the way from the pool to the quarry below the crypt. A stone bridge crosses a gorge with a lake and a waterfall. Two flights of steps south of the bridge lead down to the bottom, and one can walk under the bridge to the water. A low edge keeps everybody from falling in. `src/terrain/cave/shape.rs` holds the outlines of ways and rooms, rock that was left standing, raised floors and looks, and `src/terrain/cave.rs` cuts the cells from them. `src/world/cavern/rock.rs` turns the edge of these cells into closed blocks, low before the eye and tall behind, and has the table of main lights. `src/world/cavern/crag.rs` has one `Crag` row for each `Look`: which form its rock has, how high it stands and how much lies at its foot. `form.rs` and `stone.rs` draw the forms: slabs with overhangs, ice, snow, sawn courses, the dressed wall of Deepgate, earth with roots, hewn rock behind boards, slag, pillars of basalt, stone worn round by water, beds of an old river, brackets of fungus, vines, the stakes of goblins, and the painted walls of the desert kings. `src/world/cavern/ground.rs` says which floor lies where and what is strewn on it, and `slabs.rs` draws the floors that are laid or cracked, calm in the middle and rough at the walls. `paint` in `cavern.rs` has the two tones of each look, and `WORK` the lamps of the quarry, away from which it is dark. `spring` draws the water in the unicorn hollow. A new part of the caves needs a `Look`, points in `LOOKS`, two tones, a `Crag` row, a floor, one light and one landmark. `silk.rs` draws the silk of the queen, bones and leg marks, and `weave.rs` the curtains, ropes, wrapped prey and eggs along the walls. `WOVEN` in it says how much silk hangs where. `tests/cave.rs` looks for places from which one could shoot at the queen or the troll without an answer, and `tests/queen.rs` lets six scripts fight her. Floor and rock are built once for each tile. Floors may rise by 0.7 m in steps that one walks up, and animals live only on the common floor. `assets/land/deep.txt` places what stands in the caves with `buried` rows, and its `lamps` rows are warm lights.

**Areas run into each other.** Trees and plants of one area grow up to 20 m into the next, and heather, brambles, rushes, foxglove and bracken grow along the border. The wasteland, the desert and the beach keep their own rim. Broad trees, birches and pines have several shapes, willows grow in the swamp and bare trees in the haunted forest. `src/terrain/area.rs` decides what grows where, `src/world/verge.rs` draws the border and `src/world/trees.rs` the trees.

**The river has three fords** in the hills. Stones and white water mark them. The water there reaches only to the knees, so you can fight in it; in the rest of the river you cannot. In the tundra, ice grows from the banks. A `ford x,z reach` row in `assets/land/hills.txt` makes a ford.

**Keep near the shore.** Mist and a roar warn of the waterfall. Beyond 25 m the current pulls you out to sea and grows stronger. At 50 m you fall. Nobody can revive you there. Your grave washes ashore. The native window uses PipeWire's `pw-cat` for the roar. Set `BELL_SILENT=1` to turn it off.

### The Volcanic wasteland

Mithril and Adamant now lie only in the wasteland. Dotted circles on the map divide it into five rings. Look for red edges in the pack, on your clothes and on your belt. At zero health you drop those things at once. Anybody can take them, even if a friend revives you.

| Distance to the crater | What you drop |
| --- | --- |
| From the border to 100 m | The best 3 stacks in your pack |
| 100 to 78 m | The best 6 stacks |
| 78 to 56 m | The best 10 stacks |
| 56 to 30 m | The best 15 stacks and your best worn piece |
| Inside 30 m | Everything except the admin relics, the Watch seal and the Threefold pendant |

The game ranks things by the level they need. Plain stones rank last. No teleport takes you out, even with a party. The caves below the wasteland follow the usual rules. Scripts see the ring in `me.wasteland` and the item ids in `me.stakes`.

#### The dragon pit

The way leads down through the ribs of a dead dragon into the burning bowl where the living one guards its gold. Outside the ash is cold and quiet. Only the floor of the pit is hot, and it grows hotter toward the walls. The edge of the rim lies close to the ring of 30 m: whoever goes over it loses everything at death.

- From the southern adit a trail climbs past claw marks to a look-out on the rim. It passes a half-melted shield and a broken lance, meets the trail from Ember Fort at the skull, and goes down a ramp under the ribs, above the hoard. The skull points the way, and the outer half of the broken rib lies on the ramp.
- In the east the lava breaks through the rim. A path beside it leads level to the floor.
- A pair of tusks marks each way out: the foot of the ramp and the gap in the east.
- One can drop from the rim except where tall columns stand on it. Nobody climbs back up the walls.
- Two blocks of molten basalt on the floor give cover from the breath.

The `pit` row in `assets/land/waste.txt` holds the shape, with six numbers for each direction, and `claw` rows are the marks. `src/terrain/pit.rs` makes the ground and the walls that stop people, `src/world/pit.rs` draws them as two closed rows of columns, each with its own width and height. `CROWNS` in the first are the tall groups of columns; the south has none, for there the wall stands before the eye. What an old save kept inside a wall comes to the nearest open place (`settled` in `src/link/moment.rs`). Heights below the ground belong to the caves, so the floor lies level with the land and the rim rises round it. `tests/pit.rs` walks every way in and out.

### River road

| Area | Where | What stands there |
| --- | --- | --- |
| Village | middle | Inn, square, market, smithy, watchtower, houses, barn, pond |
| Castle | east | The castle on its terrace, at the end of the village street |
| Mine | north-west, across the bridge | Headframe, smelter, miners' row, cliffs |
| Abbey | north, between mine and village | A ruin with its graves |
| Timber camp | south-west | Sawmill, lodge, huts, tree houses |
| Farms | south, across the river | Two mills, farmhouse, long barn, granary, fields, orchard |
| Harbor | south-east, across the stone bridge | Guildhall, warehouse, town houses, boathouse, docks |
| Lighthouse | on the eastern headland | A wizard lives in it, from the hall up to the lamp |

`assets/world.txt` describes River road. `assets/land/` holds the coast, areas, tracks, gathering spots, herds and landmarks. `src/terrain.rs` reads the land once for the rules, the drawing and the map. `src/terrain/cave.rs` defines the cave floors, walls and stairs. Buildings, roads and yards are in `assets/buildings/town.txt`. `src/sim/start.rs` says who stands where, in which building each kind of item lies, and where trees and boulders grow. `tests/layout.rs` checks that buildings keep clear of each other, the water, the cliffs, the fields and the roads.

The old field with its rows of items is still there for the rule tests and the capture scenes of spells (`Server::grounds`).

### Mounts

Make a Lasso from Hemp rope at a workbench. Carry it or put it in your main hand. Aim at a donkey within 9 m on River road and hold **N** until it settles. Most animals break loose and stay wary for a minute. Every try teaches Taming.

| Mount | Taming | Found in | Sprint | Pack |
|---|---:|---|---|---:|
| Donkey | 1 | River road | 5.5 m/s, keeps calm in a fight | 12 |
| Camel | 10 | Desert | 6.5 m/s even on dunes | 16 |
| Horse | 20 | Flower meadows | 10.5 m/s on turf and roads | 4 |
| Ibex | 30 | Snowy tundra | 7 m/s, aim at a ledge and press Ctrl to climb | 0 |

Press **M** beside your mount to ride. Move as usual and hold Shift to sprint. You both learn as you ride. Every 300 m up to level 20 your mount gets faster and gains stamina. Pack animals gain a slot at levels 5, 10, 15 and 20. Get off to fight, cast or handle items. Right-click a stack in your pack and choose **Pack** to put it on your nearest mount. Choose **Unload** from **M** to take it back.

Make a Whistle from a Log and choose **Whistle** from **M** to call your mounts within 60 m. **Care** and **Feed** heal wounds and teach Taming. Feed uses Wheat. At zero health you have five minutes to cast Revive or use **M** and a Health potion. After that you lose the mount and its pack falls to the ground.

### Chests

A chest with two glowing stones stands in the village, south-west of the square, and one stands near every teleport circle. Every chest opens on your own 28 slots, wherever you left the things. Nobody else sees them. Step up to one and press **F**. A left click moves a whole stack to the other side, a right click one piece. F, Esc or a step away closes it.

### Shops and the watch

`world plant NAME` puts six shopkeepers and five guards into the village of a saved world. It also brings the teachers of the [island in the sky](#the-island-in-the-sky), the people of [Sandgate](#sandgate), [Millbrook](#millbrook), [Stilltown](#stilltown), the [Trappers' Post](#the-trappers-post), [Lantern Watch](#lantern-watch), [North Watch](#north-watch), the [Smugglers' Cove](#the-smugglers-cove), the [Oath Ring](#the-oath-ring), the [Toll Fort](#the-toll-fort), the [Frost Keep](#the-frost-keep), [Ember Fort](#ember-fort) and the [Sunken Fort](#the-sunken-fort). Planted people get their health back by themselves, 20 seconds after the last wound. Run it again after an update: it adds only who is missing. It works while the world is stopped.

Step up to a shopkeeper and press **F**. The number in the corner of an item is its price in Old World Coins. Click goods to ask for them, and click things in your pack to give them. Things that the shop does not buy are dim. The button says the next step: pay, then agree. F, Esc or a step away closes the window and cancels the trade.

| Who | Where | Sells |
| --- | --- | --- |
| Odette | Red stall in the square | Potions and simple food |
| Isolde | Gold stall in the square | Runes, a wand, a book |
| Wenna | Blue stall in the square | Bows, arrows, tools |
| Corwin | Beside the market hall | Leather clothes, rune bags, rope |
| Garrick | South of the smithy | Bronze and iron arms |
| Maud | In front of the inn | Hot meals |

A new shop has no coins. It pays with goods until customers bring some.

Guards step in when they see somebody strike first. They warn once. A second blow, a kill, or a blow against a shopkeeper or guard starts the fight. A red mark alone does not. Whoever only hits back is safe. A guard never strikes through somebody who did nothing, so a bystander close by can make it hold back.

Every guard carries a Watch seal (`Z51`). With it a guard never loses reputation. It cannot be dropped, traded, stolen or given, and players cannot get one.

Honest shops trade with nobody who has two or three red marks. Only the [smugglers](#the-smugglers-cove) do. In `folk.txt` the row `anybody` opens a shop to all.

### The island in the sky

New characters of a saved world wake on an island above the clouds and learn nine things there. The present step stands at the upper left. A longer hint follows when nothing happens for 20 seconds.

| Place | Teacher | What to do |
| --- | --- | --- |
| Garden | Fenna | Gather something. Bake bread at the oven. |
| Works | Joris | Make a rope at the workbench. |
| Works | Marit | Trade the rope for a buckler. Put something into the chest. |
| Ring | Roderic | Block a blow, roll, and beat a skeleton. |
| Bowls | Elowen | Light both bowls with a spell. |

Then step up to the bell and press **F**. Its light carries you down to the village. A player's first character also gets eight Soul runes (`Z50`). There is no way back up.

Whoever steps, rolls or is pushed over the edge falls and lands by the village, unhurt. Lessons are kept. A pupil who left early has an Island teleport tablet. It needs no runes and is not used up. It takes 30 seconds of standing still and leads back up. The next jump ends where the tablet was used. The tablet cannot be dropped, traded, staked, stored or lost, and it is gone once the bell has rung. What a lesson needs lies ready at its place, also for whoever comes back with nothing. It is lent until the lesson is done: it cannot be dropped, stored or given away, and it stays on the island when its pupil leaves.

On the island nobody can hurt another person, and nobody dies. Whoever is no pupil cannot come up. `src/sim/bell.rs` has the lessons, `src/sim/isle.rs` the jump. `assets/land/isle.txt` places the island.

A Soul rune has no use yet. It can be traded like any other thing.

### The Old Bell

The walled headland east of the meadows was the school before the island. Its gate stands open, and Ansgar and Ysolde sit by it. Saved worlds of that time move their teachers and pupils up to the island once.

The road to the village has a lookout, a shrine with herbs, a wrecked wagon with two goblins near it, and a signpost. `assets/land/road.txt` places them. On the other roads, camps, tower stumps, graves, springs, old statues, arches, giant ribs and wish trees stand beside the way, so that something new comes into sight every 40 m. `assets/land/finds.txt` places those.

### Sandgate

Sandgate is a walled market around the old caravan camp in the desert. The gate faces the road from the forest. The west side is open to the desert road and the teleport circle.

| Who | Where | Sells |
| --- | --- | --- |
| Samira | Spice stall by the gate | Food and a potion |
| Farid | Rug stall in the south | Clothes, a cape, bandages and rope |
| Yusra | Jar stall in the south | Potions |

Four guards keep the same rules as the watch of the village. `assets/land/sandgate.txt` places the town.

### Millbrook

Millbrook is a farm village on the road through the meadows, before the Toll Fort. It has a cobbled green with a well, a windmill, a stable and two houses.

| Who | Where | Sells |
| --- | --- | --- |
| Perrin | Stall beside the well | Bread, pies, soup and flour |
| Hollis | In front of the stable | Lassos, whistles, rope and wheat |

Perrin buys wheat. Wild horses graze to the west. Two guards keep the same rules as the watch of the village. The chest stands on the east side of the green.

The houses stand in `assets/buildings/town.txt`, everything else in `assets/land/millbrook.txt`.

### Stilltown

Stilltown stands on posts in the swamp. Short trails lead onto its boards from the west and the east. The chest stands near the bell tower.

| Who | Where | Sells |
| --- | --- | --- |
| Nerys | In front of the herb house | Potions, antidotes and herb broth |
| Bastian | By the jetty | Teleport tablets and rope |

Nerys buys swamp herbs. The ferry does not run. Two guards keep the same rules as the watch of the village.

The decks and houses stand in `assets/buildings/town.txt`, everything else in `assets/land/stilltown.txt`.

### The Trappers' Post

A low palisade protects the old hut in the tundra from wolves. The gate looks south to the road. The ways to the hot spring and to the ice holes are open. A chest stands in the yard.

Solveig sells capes, boots and gloves at the stall. Bring hides, pelts, antlers and fleece: they count as payment. Two hunters with bows keep the same rules as the watch of the village.

`assets/land/trappers.txt` places the post.

### Lantern Watch

Lantern Watch is a ring of lamps around the Forest-edge circle. It has the last chest before the Haunted forest. The south gate leads to the swamp, the west gate into the forest. Lamps mark the first part of the trail on both sides.

Anselm the chaplain sells potions, antidotes, bread and one Revive page, and buys bones, skulls, pale cloth and nightshade. Three guards keep the same rules as the watch of the village.

`assets/land/lantern.txt` places the ring.

### North Watch

North Watch is the first shelter on the road into the hills north of the village. The road leads through its gate, and the gate is always open. Behind the wall are a fire, a shelter with bunks and a chest. Three guards keep the same rules as the watch of the village.

`assets/land/north.txt` places it.

### The Smugglers' Cove

The Smugglers' Cove lies on the beach behind three rock stacks, with a dock and a cutter. Vesna has a counter beside the mouth of the cave, which leads down into the caves of the island, and Dario sells from a stall made of half a boat. Both trade with murderers too. Three guards protect them.

`assets/land/cove.txt` places it.

### The Oath Ring

The Oath Ring is an arena between the forest and the desert, south-east of Sandgate. Two people can fight there for what lies in a trade. The winner gets both sides.

1. Stand at the steward's table with the other person, outside the gate, and press **F**. The button always shows the next step.
2. Click things in your pack to stake them. A right click takes one back. The stake can be empty.
3. Click the rules to change them: weapons, magic, food and the time limit.
4. Press **Duel for it** and then **Agree to fight**. The other person must agree too.

Every change clears both agreements and locks the button for three seconds. The window shows what the other person wears. Nobody can change that during the duel.

Both begin with full health after a count of three. Whoever takes a blow that would kill, walks over the line or leaves the world loses. The loser loses only the stake. Nobody dies, and reputation stays as it is. When the time is up it is a draw, and both get their stake back. A stop of the server also returns both stakes.

Without a duel nobody can hurt anybody in the arena, and nobody outside can touch the two who fight. If your pack is full, the steward keeps your things until there is room. `src/sim/duel.rs` has the rules.

### The Toll Fort

Six outlaws hold a wooden fort on the road from the meadows to the tundra. The road runs through both gates. There are three ways past it:

- **Pay.** Trade with Gorm at the north-east gate or Vigdis at the south-west gate. The toll is two Old World Coins, or goods that they take instead. It is good for 30 minutes.
- **Fight.** Outlaws always carry a red mark, so a fight with them costs no reputation. All they carry falls when they die. They come back after seven minutes.
- **Walk around.** They leave people outside the walls alone.

Whoever goes in without paying gets a short warning. Whoever runs for the other gate gets almost none. The six call each other to help, and two of them have bows. The west wall has a gap.

`assets/land/toll.txt` places the fort. `src/link/folk/outlaw.luau` has the behavior of the outlaws.

### The Frost Keep

Eight raiders hold a round stone ruin in the tundra, west of the road's end. They take no toll. Whoever comes near hears one warning, and whoever goes inside has a second and a half to leave. There are two ways in: the gate in the south and a breach in the east wall. All eight come to a fight, so bring friends.

Like the outlaws of the Toll Fort, the raiders carry a red mark, drop all they hold, and come back after seven minutes. `assets/land/keep.txt` places the keep.

### Ember Fort

Six goblin smiths forge steel, Mithril and Adamant in the wasteland, on the road to the dragon. The road goes in at the south gate and out at the north-east gate. Ember Fort works like the Frost Keep: one warning, then a fight. The rules of the [Volcanic wasteland](#the-volcanic-wasteland) hold here, so whoever dies also drops their best things.

The smiths are people with a goblin's body. It is the seventh body, and players cannot choose it. In `folk.txt` it has the number 7. `assets/land/ember.txt` places the fort.

### The Sunken Fort

Six raiders hold an old sandstone fort in the desert, west of the tomb. The dunes have covered half of it. There are two ways in: the gate in the south and a gap in the west wall. In the yard, stairs lead down to a hall of the desert kings and on to the caves below the tomb. The raiders fight like those of the Frost Keep.

`assets/land/sunken.txt` places the fort. The stairs are `SUNKEN` in `src/terrain/cave.rs`.

### Teleport circles

Seven rune stones stand in a ring round a flat stone with the sigil of the place. The tablet and the map show the same sigil in the same color.

| Circle | Sigil | Where |
| --- | --- | --- |
| Castle | Tower, gold | South of the castle, beside the way |
| Bridge | Arch, teal | West of the north end of the stone bridge |
| Lighthouse | Lamp, white | Between the path and the lighthouse |
| Mine | Pickaxe, copper | Between the smelter and the slate rocks |
| Abbey | Bell, violet | Where the abbey path meets the cart road |
| Meadows | Flower, pink | At (150, -205) |
| Beach | Shell, coral | At (-34, 148) |
| Desert | Sun, yellow | At (-235, 60) |
| Swamp | Reeds, moss green | At (-385, 30) |
| Tundra | Crystal, ice blue | At (-20, -345) |
| Forest edge | Bare tree, leaf green | At (-420, -122) |

Stand in a circle once and you know it. From then on its tablet takes you there: click the tablet in your pack and choose **Teleport**. In a party the list also has **Take**, which brings the party along. You stand still for 3 seconds and hold the tablet, while a ring of light grows round you that everybody sees. A bar over your head shows how far the cast is and who would come along.

* Alone you pay 1 Arcane and 1 Wind rune. **Mounts** takes your mounts within 2 m for 3 of each. **Take** brings your mounts and party within 4 m for 7 of each. Mounts left behind walk to you.
* The living members of your party who stand in the light at the end come along, but not through a wall or from another floor. They need no tablet, no runes and no knowledge of the circle.
* A hit, a push, a fall, a step or another action breaks the cast. You pay on arrival, so a broken cast costs nothing. The tablet stays with you.
* The cast does not begin in water, or while you are frozen or knocked down.
* The spells, links and work that you held end when you arrive.

The map shows a circle as a grey ring until you know it. A saved world keeps the names of the circles that a character knows.

Each row in `assets/circles.txt` gives a circle’s name, tablet, color and sigil. `assets/world.txt` or a file in `assets/land/` gives its place. Use hyphens for spaces in the land file, as in `circle Forest-edge -420,-122 0`. No tree or boulder stands within 4.6 m of its middle. `src/sim/teleport.rs` has the rule. `src/world/teleport.rs` cuts the sigils into the stones of `assets/world/circle.glb`, and `src/world/teleport/light.rs` draws the light. The models of the tablets read the same row: build them again when a sigil changes.

## Gathering

Hold **F** at a tree, a rock or a plant until it is empty. A label names it, the tool you would use, and what you lack. The tool comes from your hand or your belt; your weapon waits on your back. Letting go, a step, a spell or a blow stops the work. The pieces you already have stay yours, and the rest waits for you.

| What | Skill | Tool |
| --- | --- | --- |
| Trees, ancient trees | Forestry | Axe |
| Boulders, sandstone, slate, quartz, greenstone, basalt | Mining | Pickaxe |
| Hemp, flax, reeds, bushes, mossy stones | Foraging | Sickle |
| Heartleaf, quickroot, berry bushes, mussels | Foraging | Bare hands |
| Shells | Foraging 1 | Bare hands |
| Sea mussels | Foraging 3 | Bare hands |
| Coconut palms | Foraging 5 | Bare hands |
| Wheat | Foraging 5 | Sickle |
| Hives | Foraging 10 | Bare hands |
| Mushrooms | Foraging 12 | Bare hands |
| Date palms | Foraging 15 | Bare hands |
| Cactus | Foraging 18 | Sickle |
| Swamp herbs | Foraging 20 | Sickle |
| Lichen | Foraging 22 | Sickle |
| Nightshade | Foraging 25 | Sickle |

The mussels on River road (`mussels`) give a pearl at Foraging 15. The beds on South beach (`sea-mussels`) give mussels.

A tree or a plant always gives the same. A rock breaks into pieces, and luck decides what is in each; practice helps. What the kinds of rock hold is for everybody to find out: no label, tooltip or chapter tells it, and a test reads them all. Finds go in the pack, and what has no room lies on the ground. Everything grows back after some minutes. Better metal works faster, and harder spots need a higher level.

`assets/world.txt` and `assets/land/*.txt` place the special spots with lines such as `spots slate -119.8,21.6 -121.3,24.7`. Use `below` in place of `spots` for the cave floor. Common trees and boulders grow by themselves. `src/sim/spots.rs` knows the kinds and how they come back, `src/sim/work.rs` has the work, and `src/world/spots.rs` draws the models in `assets/world/`.

## Food and fishing

Make a Fishing rod with a Log, Hemp rope and a knife at a workbench. Equip the rod and hold **F** by ripples. Try the river south of the village at (0, 42). The river has perch and trout, the sea has bass, and the swamp has eels. Look for ice fish in ice holes, blind cave fish in the cave pool and lava eels along the lava stream. Fishing levels shorten the wait. Hold **F** beside a cow for Milk.

Press **F** by the windmill stones to grind Wheat into Flour. Cook at a hearth or a campfire. The fire uses one Log per attempt. A stove burns fewer dishes. A burnt dish costs one ingredient and leaves a Burnt meal. Start with Bread, a Skewer or Fried perch.

Choose **Eat** in the pack. A dish adds 10 to 50 health and raises your maximum by the same amount. The maximum falls back over four minutes. All healing gives half as much during that time. Only a stronger dish replaces the first and adds the difference. Raw meat, fish and mussels cost 4 health.

## Making things

Press **F** at a station. Its panel opens over the pack: pick a thing, then 1, 5 or All, then the button. The work goes on by itself, piece by piece, with a dot for each. Moving, a spell, a blow or closing the panel stops it and loses nothing.

| Station | Makes | Tool | Where |
| --- | --- | --- | --- |
| Furnace | Bars, jewelry | Fire | Smithy, smelter |
| Anvil | Tools, arrowheads, weapons and armor of metal | Hammer | Smithy, smelter |
| Workbench | Bows, staffs and arrows; leather, clothes and books; stones | Knife, needle, chisel | Smithy, lodge |
| Rune table | Runes, tablets, pages | Chisel | Abbey, lighthouse |
| Cauldron | Potions | None | Inn, lighthouse |
| Millstones | Flour | None | Windmill, watermill |
| Stove | Meals | None | Inn and other hearths |
| Log fire | Meals | Log | Campfires |

* The tool works from your hand or your belt. Better metal works faster.
* One log heats a furnace for five pieces, and so does a Fire spell. The heat belongs to the furnace and stays until somebody uses it.
* Material goes when a piece is done. A full pack puts the piece on the ground.
* A dish can burn, metal can spill, a brew can boil over, a stone can shatter and a bow can snap. The panel says so and names what you would lose. Only a burnt dish leaves anything. You learn nothing and lose one piece of material. Practice helps. The game never shows how likely it is; `[failing]` in the balance decides.

A station is a line in a building file, such as `furnace 5.2,2.86 180`. Move the line and the place to stand, the reach and the light move along. `src/sim/stations.rs` finds them, `src/sim/craft.rs` has the work, `src/range/ui/station.rs` the panel, `src/world/stations.rs` what glows, runs and spills, and `src/character/crafting.rs` the movements. A test names every station that nobody can reach. The recipes are in the balance.

Nobody gets runes or goods for free. A new character starts with a hundred runes of each element and a belt of bronze tools. `[goods]` in the balance lists the few things that lie in the buildings, how many, and the minutes until the next one lies there. One line is enough for any item; `HOMES` in `src/sim/start.rs` gives it a house, and everything else goes to the warehouse. What somebody drops is gone after 5 minutes, a log or a stone after 2. The world keeps up to 4,000 dropped items and 4,000 logs and stones combined (`src/link/goods.rs`).

## Animals

The island starts with 602 mobs of 33 kinds. Stags live in the woods, sheep on the pastures by the farms, and hens in the farm yard. Every mob is a character with its own skeleton. Its own brain, a script or a player uses the same controls.

`src/sim/beasts.rs` has one table with a row for each kind: speeds, senses and manners. `assets/balance.txt` holds health, damage, drops and the minutes until another one comes. An animal that a person controls has the same health and damage as a wild one.

| | Health | Another comes after | Drops |
| --- | --- | --- | --- |
| Stag | 40 | 8 min | 2 stag hides, sometimes an antler |
| Sheep | 25 | 8 min | 2 fleeces |
| Chicken | 8 | 4 min | 5 feathers |

* On River road an animal watches whoever comes near. It runs from hits, from spells and arrows close by, from anybody who comes too close, and with a neighbor that runs. Walking gets you closer than running.
* In the Desert a camel answers a blow with a kick or a spit that slows you. A scorpion waits under loose sand, comes up, seizes and then stings.
* A stag that you corner or hit from close by may turn and butt. A sheep seldom does, and a hen never.
* A dead animal lies for 7 seconds. Then it fades and its drops lie on the ground. Stags, sheep and chickens return when nobody is near. You can watch all 30 other kinds return. A cow walks out of a barn, an owl flies from a hollow tree, and the surf leaves a crab on the beach.
* Break a spider's egg sac, block a goblin burrow with a rock or burn a zombie's grave to delay the next one. You can also take a skeleton's skull, drop a Ward rune on a vampire's coffin or freeze an imp's vent. Each delay adds half the usual wait, once per death.
* In `world.json`, `herds` keeps the place, time and delay of each return. `lives` keeps the loot roll for later lives and records whether a zombie or skeleton can still rise. Reopening the world during a first collapse lets the animal finish getting up. It leaves nothing until its final death.

A line in `assets/world.txt` or `assets/land/herds.txt` places a herd: `herd sheep 5 -46,62 11` puts five sheep within 11 m of that point. Each kind starts on suitable ground. The window draws you and the nearest 100 other characters and animals. Each ghost shares a place with its body.

A new animal with four legs, or with two legs and wings, needs four things: its model in `assets/animals/`, a row in the table, its rows in `balance.txt` and a line in `world.txt`. The game reads skeleton, clips, size and weight from the model. `../art/animals/README.md` tells how to build one.

Play an animal for a trial. This does not work together with `--world`, because your saved character would lose its things.

```sh
cargo run --release --locked -j 3 --bin range -- --as stag
cargo run --release --locked -j 3 --bin range -- --as chicken --bots 1v1
```

The first starts in the world, the second on the small field. Move and sprint as usual. The moves of the kind lie on **left click**, **right click**, **Space**, **1**, **2** and **3**, and **F** lets it eat. Point at the health bar to read them. Some moves go on for as long as you hold the key. Its moves take the place of spells and items, so those bars stay away.

Wolves come in from the side and attack in turns. Spiders hang from branches and catch people in webs. A wolf also grabs hold and tears twice: pull free with the roll key, or hit it hard. Crocodiles hide underwater and lunge. Skeletons with a sword and shield run down whoever backs away, strike overhead and push with the shield up close. Others shoot with a bow, and step aside if a trunk stands in the way. The bones of a skeleton gather once, after less than two seconds, and it stands again with a quarter of its health. Nothing hurts them while they do, but a push scatters dead bones for good. An ogre throws boulders at a distance and rushes with its shoulder from up to 8 m. Ravens steal unattended items. Donkeys turn to kick an attacker.

The other common mobs have an answer to distance as well:

| Mob | What it does | Your chance |
| --- | --- | --- |
| Spider | Throws a web first and leaps up to 5 m at whoever is caught | Tear free or roll before the leap lands |
| Goblin | One goes in, stabs and hops back while the others throw knives. One alone keeps away until you hurt it, and it still steals. | Fight them one at a time |
| Imp | Blinks to where you will be and bursts, then blinks away | Roll as it appears |
| Bear | Stands up, then charges up to 10 m. It roars only up close and turns to you first, but the roar hits everybody within 5 m, also behind it. No hit staggers it, and it gives no pause to whoever sprints from its blow. | Two seconds to read the charge |
| Crocodile | Surges up to 11 m out of the water, then hurries back. On the way it snaps once at whoever stands in its path. | Hit it on land, but not from the front |
| Zombie | Falls at your legs, or digs its way to you from up to 12 m. Both hold you for 1.2 s. It rises once, with a quarter of its health. | It is slow to get up after either, and slower than a sprint |
| Scorpion | Its pincers hold you, and the sting follows 0.4 s later. Over sand it runs up to 14 m under the surface. | A hard hit opens the pincers. The moving sand shows where it comes up. |
| Ghost | Goes through walls and people and comes out up to 12 m away, mostly behind you. Its wail slows for 5 s. | It shows itself 0.7 s before it strikes |
| Vampire | Circles and waits. It turns to mist when you cast, and swoops up to 14 m as a bat. It drinks only from whoever stands still or is held. | Keep moving. Any fair hit stops the drinking. |
| Werewolf | One drives you while the others wait in your way and leap when you come toward them. The first one howls. | The leap takes 1.1 s. The change into a wolf is a moment to strike. |
| Crab | Leaves you alone until you hurt it. Then it comes sideways, fast, and rushes the last 6 m. After a pinch it shuts its pincers against the next spell from the front. | It turns slowly behind its pincers, so go round it |
| Bull | Leaves you alone until you hurt it. Then it paws the ground for 1.5 s and charges up to 16 m, a little past you. No hit stops it. | Stand before a tree, a rock or a wall: it stands dazed for 2 s if it runs into one |
| Unicorn | Keeps 7.5 m away, blinds you with a flash and runs at you with its horn. Its kick is for whoever stands behind it. | One fair hit ends its healing |

Bears, crocodiles and vampires that went home heal there, but they stand up at once to whoever goes on hurting them.

Fierce mobs follow the same rules, except for the four bosses:

* A blow turns with you and aims at the place where you will be when it lands. Walking aside or round a mob is no way out. A roll, a sprint begun in time, a wall or a trunk is.
* It keeps its direction only for the last 0.07 to 0.2 s: longer for a heavy blow, shorter for a quick one. The game works this out from the clip, so a new move needs no numbers for it.
* Shots and leaps aim ahead by the time that they fly. Whoever changes direction late is not hit.
* One hit that takes at least 8% of the health, and at least 12 points, breaks a blow that is still being wound up, except that of a bear or the charge of a bull. After that the mob is safe from it for 4.5 s.
* At most one or two of a kind attack you hand to hand at the same time. Archers shoot without waiting for a turn.
* A mob that is hurt follows you up to 18 m past its limit, but never more than twice as far as the limit. If it cannot reach you, it takes cover. When it gives up, it runs home and heals 20% of its health each second.

The four bosses aim in the same way. What they notice by themselves has not changed, but one that is hurt goes for whoever hurt it up to 44 m away, within the bounds of its home. If it cannot get there it takes cover. After the third time without an attack in between it goes home and heals. The spider queen stays on her thread for 6 s at most, and for 2.5 s if she is hurt there. Then she comes down and goes on fighting. Ordinary spiders wait on theirs as long as they like.

The four bosses start with two attacks. They add two moves at two thirds of their health and two more at one third. They fight on their feet: they go round you with their eyes on you, come in for one to three blows, and get out again or stand for a moment. That moment is yours. They go for whoever misses a blow, heals, casts or runs out of breath, but only 0.2 to 0.45 s after it can be seen.

| Boss | How it fights | Blows in a row | Chance to hit back |
| --- | --- | --- | --- |
| Troll | Patient. Stands his ground, turns slowly with you and whirls round at whoever stays behind him. Roars and slams when two or more are near. Blasts do not throw him over | Mostly one or two | Long, after the club |
| Dracula | Waits for a mistake, then claws with both hands. Steps aside and feints more than anybody | One or two. Three only if you made a mistake | About a second, longer after more claws. Once thrown over, he stands firm for some seconds |
| Spider Queen | Never stands. Comes in from the side for a stab, goes up her thread when pressed | Mostly one | Short, longer after a web that caught somebody. Whoever gets free of a web is safe from the next one for 6 s. Blasts do not throw her over |
| Black dragon | Comes on and never dodges. Dives, or lands on somebody | Mostly one or two | The longest, after a blow or a landing |

`src/sim/beasts/duel.rs` decides when they go where, and has one `Style` row with the distance, the waits and the habits of each. Their scripts decide which move comes. To change that, edit `assets/bosses/NAME.luau` during play. A script presses a key, or nothing if it wants to come closer first. Besides `me.phase` and `me.available` it sees:

* `me.foe`: whom it fights. `far` is the distance in metres. `behind`, `casting`, `healing`, `blocking`, `rolling`, `swung`, `tired` and `standing` are true or false, and so is `above`: the dragon has to take off to reach them.
* `me.close`: how many foes stand close to it.
* `me.around`: how many foes are within 5 m.
* `me.string`: how many blows of this string it has struck.

Scripts that do not use these still work. If a script fails, the boss goes on with a random move that fits.

Their homes show who lives there: the troll has a larder, the Spider Queen her eggs, the dragon a hoard in its [pit](#the-dragon-pit) below the bones of a larger one, and Dracula a mansion in the west of the forest.

| Boss | Sign before the return | Wait | Script |
| --- | --- | --- | --- |
| Troll | The ground shakes and stones roll through the cave | 45 min | `troll.luau` |
| Dracula | Bats circle above the forest | 60 min | `dracula.luau` |
| Spider Queen | Webs spread through the passages | 60 min | `spiderqueen.luau` |
| Black dragon | A shadow crosses the crater | 90 min | `dragon.luau` |

`src/sim/beasts/mind.rs` is the brain. `fight.rs` chooses a move and `moves.rs` plays it on the same controls as yours. `herds.rs` handles places, drops and the return, `ground.rs` knows where an animal may walk, `pose.rs` and `model.rs` play the clips, and `rig.rs` lists the parts of a falling body. `src/character/beast.rs` draws them, and `src/character/beast/carriage.rs` fits each body to the slope, leans it into turns and shows hits. That part is only for the eye: the server neither runs nor sends it. `cargo test --release --lib tick_cost -- --ignored --nocapture` prints what they add to a tick.

### The mark of the world

`world admin NAME` lists the characters with the mark. While the world is closed, use `world admin NAME CHARACTER` to give it and `world admin NAME CHARACTER off` to take it away. Two items come with the mark when you enter the world. If the pack is full, they come as soon as it has room. You cannot drop them or give them away.

* **Possession tablet:** point at a living character and press **O**. You see and hear from that body and use its own moves. Your body stands in a trance. The other character's script or mind rests. On return, an author learns only that time has passed. You can speak through a human. An animal has no words. Press **O** again to return. You also return if the other body dies or yours comes to harm.
* **Wisp lantern:** press **U** to fly through walls and over water at 25 m/s. Right-click the lantern and choose **Hide** before you fly to hide the light from others. Nothing can hit you. You can lead another body and speak to your party, but you cannot strike. Press **U** again to stand on the nearest free ground with the health you had. A save keeps that standing body.

## Skills

You learn by doing, and nobody chooses a class. Damage teaches Strength, Archery or Arcana, and healing others teaches Devotion. What your shield and armor stop teaches Defense. All of it teaches Health a third as much. Gathering teaches Mining, Forestry, Foraging and Fishing. Making things teaches the crafting skills, including Cooking. Fists and practice fights teach nothing.

Two runes in one cast need level 10 of Arcana or Devotion, and three need level 30. Below that the cast goes out with fewer runes and costs only those. The training grounds have no such limit. `src/sim/skills.rs` has the rules. A world saves the experience, not the level, so a new curve changes levels but takes no experience away.

## Balance

`assets/balance.txt` holds damage, costs, times, levels, gathering, animals, recipes, goods, teleports and what a necklace does. This page repeats some of its numbers, but the file decides. The game reads it at the start and again on **F5**. A wrong line changes nothing, and the message names it. `BELLWARD_BALANCE` names another file.

`python3 -I tools/balance.py` checks the file without the game and writes tables of recipes and learning times to `target/balance`. `--against OLD.txt` lists what changed, and `--list` prints level, seconds and experience of every recipe. `src/sim/balance.rs` reads the file for the game. The tests of the rules use the fixed numbers in `tests/data/balance.txt`, so a new balance breaks none of them.

Authors get the new numbers of the rules at once. The handbook chapters on gathering and crafting change only when the world starts again.

## Buildings

Walk into a building, or behind one that hides you, and it opens up at the floor you stand on. **Roofs** at the top of the Help tab can keep all buildings open. Behind a tree you show as a plain silhouette. Walls, furniture and rails are solid, doors let you through, and stairs lead to every floor. Spells and arrows stop at walls and act only on their own floor.

A building is a text file in `assets/buildings/`: rooms, walls, openings, stairs, roof and furniture on a 2 m grid, with straight and 45 degree walls. The commands are listed at the top of `src/build/plan.rs`. `town.txt` says what stands where, turned by any angle; add a new plan's name to `PLANS` in `src/build/town.rs`.

Animals stay out of houses, and whoever is under a roof is safe from them. A line `lair dracula` in a plan makes that one house the home of the kinds named there: they walk and hunt in all its rooms at the ground, and nobody is sheltered from them inside. Other animals still stay out. Upper floors do not belong to a lair. Neither do the stairs up to them: whoever lives there and is thrown onto the stairs or a wall gets up beside them, on its own floor.

Everything else follows from the plan: corners, sill beams and stone ledges between materials, gables, valleys, chimneys, rails, posts, battlements and door stones. A wall material is one row of `MATERIALS` in `src/build/material.rs` with a family (hard, framed or loose), a rank and a way to lay it. The joins look only at family and rank, so a new row works with every other material at once. `tests/buildings.rs` checks every pair. A row with `paint` gets doors and half open shutters in that color; a shutter without room is left out.

`basalt` is dark dressed stone; a wall of it that ends in the open gets a cornice. `tall` is a high pointed window with lead bars, `lancet` a small one. The crafts `railing`, `irongate`, `pier`, `buttress` and `buttress-dark` go with them. What only the mansion has is in `src/build/manor.rs` for the great hall and the drive, and in `src/build/chambers.rs` with one large thing for each other room. `tests/lair.rs` lets a party of five fight its master there.

Roofs are one row of `COVERS` each. `cut` gives the parts their shape, `cap` says how much lighter or darker the ridge is than the slope, `high` limits how tall the roof gets, and `hand` says how rough the hand was that cut the parts, from 0 for metal sheets to 1 for split wood.

| Cover | Parts |
| --- | --- |
| `russet` | small clay tiles with a curved back and round ends |
| `shake`, `moss` | narrow split wood with straight, uneven ends and a few cuts of grain; `moss` is old and green |
| `slate` | even flat slabs with straight ends |
| `violet` | thick pointed tiles with a crease down the middle |
| `raven` | small dark scales on a steep roof |
| `copper` | long sheets with raised seams |
| `board` | planks from ridge to eave with battens |
| `straw` | one deep soft coat with ragged straps at the eaves, a short second coat under a tied roll on the ridge, and a collar round each chimney |

`src/build/roof.rs` lets the ridge sag and the eaves sweep out, and paints sun, weather and moss over the whole slope in broad strokes. The parts of a large roof stand out only at eaves, ridges and worn patches. Under the parts lies a dark layer, so that a gap never shows the wall. `cover straw 6,1` gives the wing over that cell another covering, and `brow 2.5,4` lets the eave swing up over a door. Where two wings of one covering meet, a strip of it fills the valley. A chimney steps aside from ridges and hips and stands in a foot of lead. `roof russet`, a wall of `frame` and the great mug `tankard` at the corner make the inn. `lean 1.4` keeps a wing that leans on a taller wall below that many metres, ends it in front of the wall and lays a weather board over the joint, as at the inn's kitchen.

The wall below decides what a chimney looks like: `field`, `pots`, `brick`, `plain`, `forge` or `noble`, or say it with `flue pots`. The place of a window decides whether it is bright, dim, dark or shut, so that no wall shines all over; `window-lit`, `-dim`, `-dark`, `-shut` and `-cold` choose it, also for `lancet` and `tall`.

Furniture and goods are kinds in `src/build/props.rs`, larger or rarer things crafts in `src/build/crafts.rs`. Both take their legs, planks, vessels, cloth and wheels from `src/build/joinery.rs`, with worn edges and the tones of the walls around them. A lantern keeps a small dark hat, so that its glass is the brightest thing on a street from above. The solids of furniture come from its mesh. `src/build/outlines.rs` holds the exact outline and height of each kind, and the mesh is drawn into it, so a new shape never moves anyone who stands beside it.

`src/build/marks.rs` holds what a building is known by from afar: clock tower, vanes, trade signs, antlers, pennants, the abbey window. They stand on the roof and go with it. `src/build/rooms.rs` holds the one large thing that tells what a room is for, such as the tun, the chandelier or the sea map, and the rugs. A rug takes a dye and a weave, as in `rug-red-star`: `diamonds`, `stripes`, `checks`, `braid`, `star`, `frames`, `zigzag` or `hide`.

`wear snowy` changes a whole building: `mossy`, `snowy`, `sandy`, `burnt` or `ruined`. The last two put out its lights and open holes in the roof that show the rafters.

`ruin field 6 2 0,0 5,0` makes a broken wall that goes from six courses down to two. `roof violet skirt` lays a ledge of roof round a narrower storey. `ground water` lets a building stand in the river or the sea. `hang` leaves out the posts under a storey. On a flat roof `rail 0,4 6,4` puts a low rail in place of battlements, and `gap` leaves out one edge of either. Battlements also leave room where a flight of stairs arrives. `roof flat slab` names its floor. `fill rough 0,0 1,0 1,5 0,5` is a wall of solid stone: it carries a roof or a walk, but it is no room.

Stairs of `slab` fill their cells from side to side, so several beside each other are one broad flight; put `cheek-1` to `cheek-4` along its open sides. Stairs of `oak` have closed steps and a rail on both sides.

A building opens as a whole, so a large place is better made of several. The castle is five plans on one grid: `castle` with hall and great tower, `castle-gate`, `castle-north`, `castle-south` and `castle-yard`. What only the castle has is in `src/build/ward.rs`. `tests/castle.rs` checks that the plans meet, that no roof, board or chimney goes into a wall, a rail, a walk or a room of another building, that no floor ends in the open, and that the yard can be seen from the usual view. `tests/ways.rs` walks into every part and all the way round on the walls.

Props for one trade, such as a miner's cart or a wizard's globe, are in `src/build/crafts.rs`. `tests/buildings.rs` walks through every plan and names each door, bed or stair that nobody can reach.

The ground follows too. Every outer wall gets a bank of soil with stones and weeds, open at the doors. Without a word in the plan the wall material decides how it looks; `ground gravel` changes it for the whole building and `ground flags 0,4 4,4` for one side. `bed`, `yard` and `path` lines add the rest:

| Line | Choices |
| --- | --- |
| `ground SOIL`, `yard SOIL`, `path SOIL WIDTH` | `dirt`, `grass`, `gravel`, `mulch`, `tilled`, `flags`, `cobbles`; a yard of `cobbles fitted` shows no soil in its joints; paths also `steps` and `planks`; `ground` also `water` |
| `bed PLANTS EDGING` | `flowers`, `herbs`, `shrubs`, `greens`, `mixed`, `bare`; held by `stones`, `logs`, `boards` or `open` |
| Single plants, placed like furniture | `bush`, `grass`, `flowers-gold`, `lavender`, `cabbage`, `leek`, `ivy` |

Paths between buildings are lines in `town.txt`, such as `path cobbles 2.4 inn square@3.5,0.2`: from a door to a place in another plan. `src/build/land.rs` bakes all of it into one map that the ground shader, the planting and the minimap read. The plan `paths` shows every kind once.

Paths and yards wander off the lines you give them: the rim strays, the width changes and an end that leads nowhere gets narrow. Stones of all plans lie on one pattern, so a path runs into a yard without a seam, and they are cut to fit round walls, floors and beds. Beds held by logs or boards stay straight. A room with the floor `bare` has the ground as its floor, so a yard can run on under a roof.

Each part is a recipe plus a place. Equal recipes share one mesh across all buildings, and an edit replaces only the parts it changes.

Capture scenes: `town/inn` shows a building, `town/inn/1` its upper floor, `town/inn//3/8` moves the player 3 m right and 8 m down from its middle. `town/inn/over` shows it closed from outside; use `GROUNDS_SIZE=3200x2600` with zoom 0.5 and cut out `1600x1000+800+1557` for the size it has in play. `GROUNDS_GUEST=noble` puts a plan that stands nowhere on empty land for one run, `noble+snowy` with wear, and `town/guest/over` shows it. `samples` has every wall and floor, `covers` every roof, `noble` the parts of a dark, rich house.

## Where things are

| Path | Contents |
| --- | --- |
| `src/sim.rs`, `src/sim/` | Rules: movement, spells, weapons, items, falls, damage |
| `src/link.rs`, `src/link/`, `src/bin/world.rs` | Saved worlds, characters with scripts, and the MCP server |
| `src/bots.rs`, `src/bots/` | Bots: what they see, what they can want, the brains, and fights without a window |
| `src/spells/` | One file per spell family, plus shared strokes and the extras for stacked runes |
| `src/build/` | Buildings: plans, materials, joins, roofs, furniture and the village |
| `src/world/` | Ground, water, cliffs, bridges, docks, boats, fields, trees, boulders, lanterns and teleport circles |
| `src/character/` | Poses, worn and held gear, model loading, items on the ground |
| `src/range/` | The native game: window, input, shaders, capture scenes and `ui/` |
| `src/sim/beasts.rs`, `src/sim/beasts/` | Animals: speeds and senses of each kind, clips, brain and herds |
| `assets/humans/`, `assets/items/` | Six humans and 190 items, listed in `assets/items/CATALOG.md` |
| `assets/animals/` | One model for each kind of animal |
| `assets/circles.txt` | Tablet, color and sigil of each teleport circle |
| `tools/` | Scripts that bring in changed models |

## Capture the native game

Scenes and benchmarks can replace the characters on screen. To protect saved worlds, the game refuses `--world` when `GROUNDS_SEQUENCE`, `GROUNDS_POSE` or `RANGE_BENCH` is set.

Set `RANGE_CAPTURE` to a file prefix and `GROUNDS_SEQUENCE` to scenes in the form `name,frames,zoom,yaw,overlay`, separated by semicolons. Each frame saves as a numbered PNG without opening a window. Use a spell or weapon label as the name and add `*2` or `*3` for more runes. The overlay is `hits`, `hud` or empty. `src/range/lineup.rs` and `src/range/casts.rs` list scenes for streams, shots and gathered or held casts, `src/range/rules_demo.rs` and `src/range/ui/demo.rs` for rules and the interface, such as `swing/Ice*3` and `cast/Push*3%full`. `fires` and `arcanes` show many casters at once. `novas/3/1` and `world/nova/-20/-345` hold a Nova at a place, beside somebody under a Dome. `ward/Wall/Orb` raises a shield (`Guard`, `Wall` or `Dome`) and lets an attack strike it; `/x/y/power` may follow, and `none` or `break` can stand in place of the attack. `wards` shows four Domes and six Guards at once. `bolt/stand/0/0` and `bolt/roll/0/0` let a Strike fall on the player there, who stands or rolls out of its mark; `world/bolt/stand/-40/-330/3` does it in the snow with three runes. It starts anew every 90 pictures. `cure/Link/0/0`, `cure/Mend/0/0` and `cure/Revive/0/0` heal people who need it, `world/cure/Mend/-40/-330/3` does it in the snow with three runes. `cures/4` shows four healers close together, `cures/beam` a Heal against a Beam and `cures/free` a Heal that has nobody. In `chains/6` six people hold Chain on each other, and in `chains/mixed` each of the six casts another spell. `meet/blink` breaks off an Orb by a blink, `meet/shock` sends lightning through water and `meet/frost` through a frozen body. `shot/Orb%stop` interrupts an Orb.

```sh
RANGE_CAPTURE=/tmp/beam GROUNDS_SEQUENCE="Beam*3,40,1,0,hud" cargo run --release --locked -j 3 --bin range
```

`RANGE_BENCH="9,-1,0.395;0,2,0.79,7.15"` plays without a window at each place `x,z,zoom` and prints frame times. A fourth number moves the player east at that pace. A scene can stand in place of `x,z`, such as `station/anvil/make:Iron sword/count:9,0.8`. Use `RANGE_BENCH=company/hundred,0.395` for a view of 100 equipped visitors around you. `again:90/Fire,0.8` starts a scene anew every 90 frames, and people in `chains/` cast for as long as it runs. The last line includes the number of bodies and meshes drawn. `RANGE_SHOTS=/tmp/live` also saves pictures of live play, which blends between ticks as captures do not. `RANGE_PLAIN=1` sends the whole world with every frame instead of keeping it on the graphics card. `RANGE_PASSES=1` adds the time of each pass on the graphics card. The scene `bots-6v6/7` is a fight with many spells.

`RANGE_LOOK` turns parts of the light off to compare pictures and times. It names what stays on: `contact` for the shade where things touch the ground, `soft` for shadows that soften with distance, `rim` for the sky on the upper edges of bodies. `RANGE_LOOK=none` turns all three off; without it all are on.

The scene `work/slate/belt:I07/hold:4` works at the first slate with a pickaxe from the belt. `src/range/gather.rs` lists its other words, such as `gone`, `level:20` and `tab:skills`.

`station/anvil/make:Iron sword/count:2/at:0.3` works at the first anvil, `lost:1` shows a piece that went wrong a second ago, and `open` shows the panel. `src/range/crafts.rs` lists the rest. Give such a scene two frames: a building opens one frame after a jump into it.

The scene `goal/37.4:-5.6/26:-15:0.1/run/25.3:-18.2:2.8` starts at the first place, `x:z` or `x:z:height`, and taps the key for a walk on each of the others. After `run` it sprints, and `hold:90:33:-9` holds the key for 90 ticks. A place has to be in the picture. `ui-keys` shows the Keys tab and `ui-keys-wait` a place that waits for its key.

The scene `line/K03+L03/A01+J02@Sword.7%run` lines up the six humans in chosen gear, holding a tick of an action. `lay/I11+Y03` lays items on the ground and `ui-holds/I11+Y03/1` shows them in the pack. `ui-list/S01/0` opens the list of a thing there. `src/range/lineup.rs` lists the variants. A lineup stands still, and a picture is drawn anew only if the tick, zoom or yaw changes: give each lineup in a sequence a slightly different zoom.

The scene `beast/stag/run` shows one animal beside a human on the small field. In place of `run` it takes `stand`, `eat`, `walk`, `trot`, `leap`, `strike`, `hurt`, `fall`, `rise`, `dead`, `drops`, `frozen` or `burn`. `left`, `right`, `space`, `1`, `2` and `3` hold that key of the mob, `scatter` pushes its dead bones apart, and `beast/skeleton/left/C01+D01` puts a bow and arrows into its hands. `herd/-46/64` puts you among the animals of the world. `herd/-46/64/run` runs east there, and `herd/-46/64/hit` throws fire at the nearest one. `herd/-268/-196/to:-278:-207:-291:-208` walks along these points without meeting small animals, and `herd/-312/-195/duel:3` fights the nearest boss from its third stage on. `slope/wolf/up/162/-49` lets a mob walk up the hill there; `down`, `along`, `round`, `turn` and `stand` do the rest. `duel/goblin/roll/162/-49/3` lets a player roll away from three goblins there; `circle` walks round them, `back` only backs away, `close` walks up to them and stands still, and `maul` swings the ogre's maul at them. `boss/troll/right/6/18/8` lets a boss use that key against somebody 8 m before it. One more number at the end puts the same boss at rest beside it.

`fight/wolf/circle/-455/-325` is a real fight at that place against a player at the level of the kind who walks round it. `roll` in place of `circle` rolls away from each blow, `near` comes close and stands.

`cargo test --release --test mob_duels -- --ignored --nocapture table` lets scripted players fight a wolf, a skeleton and an ogre: three who back away, one who dodges, one who circles and two who step or sprint aside. `SEEDS=100` sets the number of fights and `KINDS=bear,zombie` other mobs. `COUNT=3` sets how many of them there are. `--test mob_aim` counts for each move how many of the blows that begin in reach hit somebody who stands, circles, casts, steps aside, sprints or rolls.

`beast/bear/clip/Dash` plays a clip by its name. `band/goblin/3/32/-127` lets three hunt one person there, with `/below` in the cave. `beast/wolf/pack` lets twenty of a kind come, for `RANGE_BENCH`. `beast/wolf/kin` shows the three looks of a kind side by side, `beast/skeleton/kin/C01+D01` those of the archers. `beast/ogre/hurt`, `behind` and `aside` show a hit from the front, from behind and from the side.

`world/circle/Castle/to:Abbey/party/cast:2` stands in the Castle circle with five others, two seconds into a teleport to the Abbey circle. `src/range/lineup.rs` lists its other words, such as `broke:0.2` and `knows:Castle+Mine`.

## Bring in changed models

`tools/bring_in_models.py` rebuilds `assets/humans/`, `assets/items/` and `assets/placements.json` from the models that `../art/build.sh` builds. Run it without an argument after a build. It changes nothing if a built model is missing.

`tools/bring_in_models.py --only I11 Y03` brings in just these items and leaves everything else as it is. Build their models first, and for held items also their fits, with `place.py I11` in `../art/integration/fit/carried/`. A new item also needs its entry in `src/sim/items.rs`, `src/character/models.rs` and `src/range/ui/atlas.rs`, and a picture in `assets/ui/items/`.

Animals are not part of that script. Build one with `../art/animals/build.sh` and copy its `.glb` to `assets/animals/`.

If a placement changed, also run `tools/sample_placements.py`. It writes the points that `tests/models.rs` compares with the game's own placement.

## Choose a fight

```sh
cargo run --release --locked -j 3 --bin range -- --launcher
```

The start screen offers five kinds of fight: **Solo** (against one to three, or free practice), **Teams** (up to six on each side), **Free for all** (three to eight people), **Mobs** (16 kinds of creature and 4 mixed groups) and **Bosses** (troll, Dracula, spider queen, dragon). Behind it stand the chosen people and creatures in the chosen place.

Two clicks begin a fight: a kind, then Start. With keys: `1` to `5` choose the kind, the arrows a row and a cell, and Enter starts. The roles of companions and opponents change with a click or Space. All kinds have a place, your gear, a level, the strength of the bots and the number of runes. Only the player can take a bow, since no brain shoots with one.

Creatures wait in their own area or in the arena, which is the Oath Ring. The dragon and the spider queen are too large for the ring, and crocodiles need water, so they have the training field instead. In such a fight people can hurt each other inside the ring without an oath. Saved and joined worlds keep the rule of the ring.

When a fight is over, the panel tells who won and after how long, and offers it again, a change, or the way back. The pause offers the same. `R` always begins again. If you fall while a companion still stands, the fight goes on, except in a free for all. Dead creatures do not come back.

The last choice of each kind is in `launcher.json` beside the settings. No fight writes into a saved world. With `--island NAME` the screen has one more button, Whole island, which opens that saved world as `--world NAME` does and plays on in it.

`src/bots/fights.rs` holds the fights and finds the places, `src/range/launcher.rs` the input and the end of a fight, `src/range/ui/launcher.rs` the picture. To take pictures, name the cells in the scene: `launcher/Bosses/Against=Dragon/Place=Training field` shows the screen, and `launcher-fight/Teams/Place=Castle yard` plays the fight with a bot in your seat.

## Bots

A bot plays one character through the same `Pad` a player fills. The simulation cannot tell them apart. `src/bots/view.rs` holds what a bot sees: only what is inside a player's picture, and late by its reaction time. `src/bots/orders.rs` holds what it can want, such as keeping a distance or casting at somebody, and turns that into buttons with a limited turning speed and an error of the aim. `src/bots/way/` finds the way on a map of all places that feet can reach, over doors, stairs and bridges, and `src/bots/sight.rs` knows what roofs and floors hide. `src/bots/brains.rs` holds the brains `fighter`, `quiet_fighter`, `healer`, `guard`, `grazer`, `beam_holder` and `careful`.

`src/bots/arena.rs` tells a brain at the start who is on its side and whom to fight. The world itself knows no sides.

`View`, `Orders` and `Temper` can be written as JSON. Places have `x` and `y`, times are in seconds, spells have the names from the table above, and items have their catalog ID. A `Change` holds only the orders that are new. Whatever it leaves out stays as it was.

A brain that returns an error stops alone. `careful` plays on in its place, and `Bots::reports` keeps the message, the line, the view and the last orders.

Let two sides fight without a window, here 200 times:

```sh
cargo run --release --locked -j 3 --bin arena -- fighter,healer quiet_fighter,quiet_fighter 200
```

For a long fight, set the runes of **each element per character** with `RUNES`. The arena gives 40 by default. A new character in a saved world has 100. A party that casts throughout a boss fight can run out well before the end. Take extra runes for the healers as well as the fighters.

```sh
RUNES=1000 cargo run --release --locked -j 3 --bin arena -- swordsman@45,fighter@45,fighter@45,healer@45 troll 16 701 720
```

This gives each character level 45 and matching equipment. It runs 16 fights from seed 701 and stops each after 720 seconds. To compare the bosses with enough supplies, use these parties:

| Opponent | Swordsmen | Fighters | Healers | Time to aim for |
| --- | ---: | ---: | ---: | --- |
| `troll` | 1 | 2 | 1 | 3 to 5 min |
| `dracula` | 0 | 3 | 2 | 4 to 6 min |
| `spiderqueen` | 1 | 2 | 2 | 4 to 6 min |
| `dragon` | 1 | 3 | 2 | 6 to 10 min |

`bots::arena::fight` runs one fight and returns the winner, the length, the damage and healing of each character, the falls with their cause, and the casts by kind. The capture scenes `bots-1v1` and `bots-2v2/7` show fights without a player. The number after the slash is the seed.

## Saved worlds

A saved world holds up to 1,000 characters. Players and scripts use the same controls. Scripts see the same kind of character in either case.

### Join a world server

One `world` process runs the island. Each player joins with a separate native `range` window. The example below puts both players on one computer. Run these commands from `game/`:

```sh
cargo build --release --locked -j 3 --bin world --bin range
target/release/world add-player lagoon Elm --human 1
target/release/world add-player lagoon Fir --human 2 --at 40.4,-5.6
target/release/world run lagoon --listen 127.0.0.1:4433 --port 0
```

Each `add-player` command prints the path to a private token file. The server prints its UDP address and the path to `world.der`. Keep the server open. Run this command in a second terminal:

```sh
dir="${XDG_DATA_HOME:-$HOME/.local/share}/bellward/worlds/lagoon"
target/release/range --connect 127.0.0.1:4433 --cert "$dir/world.der" --token "$dir/Elm.token"
```

For the second player, repeat the last two lines in another terminal with `Fir.token`. Only one window at a time can use a character. The server rejects a script token. A window token grants no access to MCP.

Connected windows support parties, friends and combat. Text and voice chat are unavailable in these windows.

For another computer, use the server's reachable IP address in both commands. Allow the UDP port on the server. Give each player a trusted copy of `world.der` and their own token file in private. Use the local paths to those copies in the window command. Keep `world.pk8` on the server. The window checks the server certificate and protocol version before it sends the token.

`--listen` enables QUIC for players. `--port` sets the separate local MCP port for script authors. Zero lets the system choose a free port. Without `--listen`, the server accepts no windows.

Close a window to leave. Run its command again to return. The world continues while a window shows a menu. After a disconnect in combat or the wasteland, the character stays in the world for 15 seconds. Poison and heat also keep the character there. The character can still take damage. A return within those 15 seconds resumes control of the same body.

Press Ctrl+C in the server terminal to save the world and stop the server. The next run uses the same certificate and character files.

### Characters with scripts

`world add` creates a character with a Luau script. Its author reads and changes the script over MCP while the game runs.

`assets/land/folk.txt` lists the people of the game: name, place, clothes, prices, gifts and what they say. Their scripts are in `src/link/folk/`. They call no model and have no token. Only they may speak from a script, and their words wake no author who did not ask. `cargo test --release --test village` lets them sell, fetch goods and stop a bully. `--test first_bell` sends a pupil through the whole school.

`world run NAME --facts PATH` records a trial in a new private file. Every line is a JSON object with a sequence number, a tick at 60 ticks per second and an event. Hits name the attacker and cause, including a spell carried by water. The file also contains names, places, skills, work and possessions. It leaves out conversation, scripts, tokens and who sits at a window. Keep the file private. Ctrl+C saves the world and ends the log with a count of unexplained health losses. A complete trial should have zero. See [Test A](../gate/README.md) for rosters, reports and the costs of paid sessions.

For an offline check, run `cargo test --release --test trial -- --ignored --nocapture` here. The game runs saved Luau scripts for four minutes each with 25, 50 and 100 characters. Python 3 prepares the rosters and reports. Set `TRIAL_OUTPUT` to a new empty directory to keep the rosters, logs and reports. These runs test the recorder and the reports. Only the owner starts paid sessions.

```sh
cargo run --release --locked -j 3 --bin world -- add yard Ash
cargo run --release --locked -j 3 --bin world -- run yard
```

`add` and `add-player` take `--human 1` to `6`, `--kit fighter`, `healer` or `guard`, and `--at X,Z` for the first position. Without `--at`, the character begins as a pupil on the [island in the sky](#the-island-in-the-sky), if `world plant` brought the teachers before. Otherwise it begins in the village. `--soul later` is for a player's second and later characters: they learn the same but get no Soul runes. With `--at` nobody goes to school. Both commands write the token to a file that only you can read.

### One local window

For a local game with the world's scripts, close the server first. The window itself runs the world:

```sh
cargo run --release --locked -j 3 --bin range -- --world yard
```

This window uses the name from `world player yard`. A window that joins a server uses the name from `add-player`.

### Manage a world

While the world is closed, `party yard Ash Birk Cole` makes a party of characters who are in none. `race yard Red Ash Birk` adds a team. `race yard` prints the last saved scores at any time. Each of the original fifteen skills contributes the highest level that any team member has in it. The first team with all points wins, and the world goes on. Teams and parties are independent. You can be in a team too. `src/link/race.rs` has the rules.

A world holds 1,000 characters, including you when you play in the window. Scripts choose friends with `befriend` and form parties with `invite` and `join`. `src/bots/bonds.rs` keeps both by name. Teleports, the Packfang knife and the Brood staff use the party list. No rule of the game reads who is a friend.

`give yard Ash Threefold pendant` puts one item on a character, or into the pack if something occupies that slot. It takes the ID or the name of an item. The world has to be closed, and the character must have been in it once. The Threefold pendant triples the damage of its wearer and comes into a world in no other way; `src/sim/necklace.rs` has the rule.

You have a name in the world like everybody else, and nothing tells the characters who sits at the window. In a new world it is Bram. `player yard` prints it. While the world is closed, `player yard Edda` changes it, also in the notes, scripts and memories of the characters. Older worlds used `player` as the name.

`list` and `remove` do what they say. `run` has no window and ends with Ctrl+C. `range --world` puts you among the characters. K and J do nothing there, and R only lets go of the keys. Both listen on `127.0.0.1:46250`, or on the port after `--port`. Only one process can hold a world.

A saved world includes the whole island. One from before form 4 of the files was a small field: its characters come over alive with all they own, and each is told so.

A world lies in `$XDG_DATA_HOME/bellward/worlds/NAME`, usually `~/.local/share/bellward/worlds/NAME`. Form 5 keeps each character in three files:

* `NAME.character.json` holds the name, appearance, friends, first kit and token hash.
* `NAME.script.json` holds script versions and script state.
* `NAME.diary.json` holds the diary, notes, lessons, attention, practice fights and people the character met.

The first game or command that takes the lock on an older world copies its files into `before-form-5/` before it changes them. The copy includes tokens. Keep it private. A retry leaves earlier copies alone and adds a number to the new folder. `list`, `player` without a new name and `race` without a team only read the files.

The game queues scripts and notes at once and the rest every 10 s. A separate thread writes only files whose text changed. The previous file stays as `.old`. If a file breaks, the game puts it aside with `.broken` in its name and restores `.old`. If it cannot recover a file or finds a newer form, it stops. `remove` keeps the character and its memories together in `removed/`, without the token hash.

If `add` or `remove` stops halfway, a script, diary or token can remain without either copy of the character file. The next command that locks the world moves those loose files into a private `orphaned/` folder. Each recovery uses a fresh folder. A new character with the same name starts with fresh files. When you change your name, `player` counts each affected character once, even if both the script and diary change.

`src/link/world.rs` answers the authors between two ticks. `src/link/script.rs` lets a script play as a bot. `src/link/spar.rs` runs practice fights on threads of their own. `src/link/sheet.rs` keeps the files, `src/link/shelves.rs` holds what an author can look up, and `src/link/places.rs` the places with a name. The handbook for scripts is in `../mind/guide`, and `src/link/lore.rs` and `src/link/recipes.rs` add the chapters on gathering and crafting from the balance. `src/link/moment.rs` keeps the trees, rocks and plants that somebody touched, the things and everybody's body as one moment in `world.json`, and `src/link/goods.rs` brings back the goods of the balance and clears away what was dropped.

At zero health a human becomes a ghost. It stays within 3 m of its body, where anybody can revive it. Hold **F** for 2 s to give up. A grave appears on the nearest open ground that one can walk to, and the ghost begins at the start place. Ghosts pass walls, trees, people and water, but no cliffs. Hold **F** for 2 s at your own grave to rise with 40 health. You recover everything except what you lost in the [Volcanic wasteland](#the-volcanic-wasteland). A character with a script does both by itself after a minute unless the script decides otherwise. `src/sim/ghost.rs` has the rules and `src/world/grave.rs` the picture.

`cargo test --release --test scripts -- --ignored --nocapture` prints how the handbook's fighter does and what scripts cost.

## Scope

`src/sim.rs` resolves commands at 60 ticks per second. In a local game, `src/range/grounds.rs` supplies input to `Server::play_step` in `src/sim/play.rs`. In a shared game, `world run` calls the same rules. The server decides movement, charge time, projectile paths, collisions, damage and recovery. Each window draws smoke, sparks and light locally.

### Multiple clients

`src/net/transport.rs` carries controls in order on one QUIC stream per window. Each sample has a sequence number, a direction and buttons. The window also sends the last three samples in a QUIC datagram. If a packet drops, the next datagram can fill the gap before the stream catches up. The server takes each sample once, in order. After a pause it skips held samples until at most six wait, and keeps every tap and change of action. Whatever you held during the pause can come out shorter, such as the draw of a bow, and two quick clicks can become one swing. While a thrown lasso is out, nothing is skipped. The client cannot set its position or speed. `Host::before` applies at most one step per character per tick. A change of body invalidates old controls.

`Host::after` sends 20 pictures per second on separate streams. Each picture includes the window's character, up to 100 nearest visible bodies and the last input number that the server processed. The window predicts its own movement straight away. On each new picture it replays unacknowledged steps from the server's position. It draws the other bodies about 0.1 seconds behind the latest state. `src/sim/replay.rs` works out spells, arrows and damage numbers for every tick between two pictures. What belongs to another body keeps to the time of that body. Your own arm, spells and numbers run about 0.05 seconds behind. The server repeats notices until the window acknowledges them.

People come and go while a world runs. `Server::open_to` in `src/sim/start.rs` begins it with more places than people, and `world run` gives it 1,000. `Server::join` in `src/sim/stay.rs` puts somebody into a free place. `Server::leave` takes them out, with all that they cast or shot. A place rests for two seconds before the next one gets it, and `Fighter::life` tells its owners apart. `World::join` and `World::leave` in `src/link/world.rs` do the same for a saved world and keep what the character owns, in a grave too.

`cargo test --release --locked --lib net::` checks two QUIC clients against a temporary world on this computer. `tests/combat.rs` compares two views at 20 and 30 frames per second with a server without a renderer. It also compares Free cast at 30 and 120 frames per second.

### Renderer

The world is lit as lantern dusk. `src/world/ground.rs` holds the palette, turf, path, planting, haze and shadows. `src/world/pond.rs` builds the pond bed, bank, plants and surface. `src/world/wild.rs` shapes the pines and boulders. `src/world/spots.rs` gives every rock with ore its own width, height, slant, shade and small stones from one model of its kind, while `src/world/landscape.rs` handles their damage. Trees, rocks, plants and loose items are built once and redrawn until their state changes. The shading is the "Lantern dusk" block of `src/range/ink.wgsl`, and `src/range/figure.wesl` gives characters and items the same light.

`src/spells/magic.rs` builds world-space surfaces and camera-facing strokes. `src/spells/weft.rs` holds what all arcane spells are made of: threads that wind and return, the beam body, the orb, and sparks that fall upward. `src/spells/beam.rs` handles the arcane beam and shared impact effects. `src/spells/orb.rs` draws the bolt, its trail and its hit. `src/spells/stream.rs` draws the beam and the ice stream of the training grounds along the path they flew, which `src/sim/flow.rs` records. `src/spells/blaze.rs` draws fire there, and `src/spells/air.rs` draws wind. `src/spells/lance.rs` and `src/spells/frost.rs` draw the ice spells. `src/spells/held.rs` draws Nova, Burst, Frost, Mend and Revive while you hold them, `src/spells/casting.rs` grows the Orb and the Lance in the hand, and `src/spells/own.rs` draws an element cast on yourself. `src/sim/memory.rs` records what these pictures need. No rule reads it. `src/spells/nova.rs` draws the front of the blast at its true radius and the arms behind it. `src/spells/healing.rs` draws Heal, Mend and Revive in the training grounds. Bevy adds the bloom.

Run `cargo test --locked -j 3 --no-default-features` for the shared simulation and geometry tests. `cargo test --release --test long -- --ignored` plays two hours of random input and checks the rules after every tick.

`WORLD_AREA=caves WORLD_SEEDS=240 cargo test --release --test world_play -- --ignored --nocapture` runs three minutes per seed in the caves. The other choices are `world` for River road and the coast, `beach`, `meadows`, `hills`, `desert`, `swamp`, `tundra`, `haunted` and `waste`. Set `WORLD_FIRST` to start from a particular seed.

`cargo test --release --no-default-features --features minds --test scale -- --ignored --nocapture` measures the ticks of 1,000 people and 600 animals on a land as large as the island. It fails if one in a hundred takes 14 ms or more. `SCALE=12,250` chooses other numbers of people, and `MODES=wide,dense,crowd` how close they stand. A second test there runs a whole saved world with as many people, 100 of them led by scripts.
