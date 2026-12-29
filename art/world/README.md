# Things that stand in the world

Five rocks, an ancient tree, seven things to gather from, two stations, a grave and a teleport circle.
Each folder has a `build.py` that writes `NAME.glb` and `NAME.blend`. Shared code is in `_kit`: `shape.py` for solids and export, `rock.py` for breaking rocks.

    ./build.sh             # all
    ./build.sh slate hemp  # some

Metres, Z up in Blender, front toward -Y, origin at the bottom centre. The models reach 0.05 to 0.17 m below the ground.

## Nodes

A node name is `STATE/PART`. Solids that touch are in separate nodes: `full/rock`, `full/rock 2`. Show all nodes of one state.

| Models | States |
| --- | --- |
| `sandstone`, `slate`, `quartz`, `greenstone`, `basalt` | `full`, `piece1` to `piece4`, `rubble` |
| `hemp`, `flax`, `heartleaf`, `quickroot`, `berry-bush`, `mossy-stone`, `mussels` | `full`, `picked` |
| `ancient-tree` | `full`, `stump`, `trunk` |
| `workbench`, `rune-table`, `grave`, `circle` | `full` |

- Take rock pieces away from the highest number down. `piece1` stays longest. In another order, upper pieces would float.
- `trunk` stands where it stood in the tree, with its cut at 0.62 m. Turn it round that point to let it fall.
- The stations have two empties: `Work`, where the piece in work lies, and `Stand`, on the ground where the human stands.
- The grave has `Stand` at its foot, where its owner rises. The slab is at the back, toward +Y.
- The circle has seven stones in a ring with a radius of 3.2 m. Its floor lies in a bed that the game digs 3 cm deep, level with the turf round it.

## Materials

- Names that begin with `leaf` sway in the wind. This includes stalks, flowers and berries that must move with their leaves.
- `glow ring` on the rune table shines during work.
- Names that end in `fresh` are the broken sides of a rock.
- Names that begin with `Rune` are the plain faces of the circle. The game cuts the sigil of the place into them.

## Homes of animals and monsters

The `wild-*` models lie around the homes of herds: tents, totems, bones, webs, graves. The `den-*` models are homes to come out of. `wild-parts/wild.py` has their colors and shared pieces. `den-snag` is `den-root` under snow.

- A den opens toward -Y. Keep a way 3 m wide free from the front to 1 m behind the origin, because its herd returns through there.
- The solids of a model are the `box` and `post` rows below its `model` row in `game/assets/land/`. X stays, and Y changes its sign.

## Towns

The `town-*` models are the chest, three stalls, the notice board, the guard post, the lamp and the great bell. `town-parts/town.py` has their shared pieces. The camera looks down from the front, so goods lie in front of an awning and not under it. `game/assets/land/towns.txt` places the chest, the stalls, the board and the guard post. `bell.txt` places the great bell. The game does not use the lamp yet: it gives no light, so roads use `lantern` rows.

## The Oath Ring and Sandgate

The `ring-*` models are the sides of the arena, its gate, the floor line, the fires, the steward's table and the stake chest. `ring-parts/ring.py` has the sandstone, banners and fires. The ring has twelve sides, 14 m from the middle. The marks and the line of `ring-floor` must match `MARK` and `LINE` in `game/src/sim/duel.rs`. `game/assets/land/ring.txt` places them.

The `sand-*` models are the walls, towers, gate, houses, stalls and well of Sandgate. `sand-parts/sand.py` has their clay and stone. `game/assets/land/sandgate.txt` places them.

## The Toll Fort

The `fort-*` models are the palisade, a broken piece of it, the tower, the gate, the hall and the toll table. `fort-parts/fort.py` has the stakes, rails, torches and banners for other forts. `game/assets/land/toll.txt` places them. A `glow` row gives light to a torch that is part of a model. Lamps on snow and pale sand shine weaker by themselves.

## The Frost Keep

The `keep-*` models are the wall, a low rest of it, the breach, the tower, the gate, the longhouse and the fire. `keep-parts/keep.py` has the stone courses, rubble, snow caps, antlers and braziers for other ruins in the cold. `game/assets/land/keep.txt` places them.

## Ember Fort

The `ember-*` models are the wall of basalt and scrap iron, the gate, the furnace, the casting bed, an anvil, a rack, a hut and the tower. `ember-parts/ember.py` holds the shared pieces. `game/assets/land/ember.txt` places them. The body of the smiths comes from `art/humans/goblin-smith/build.py`, which changes the finished ratcatcher.

## The Sunken Fort

The `sunk-*` models are the wall, a low rest of it, the breach, the gate, the tower, the house over the stairs, the head of a king and a shade of cloth. `sunk-parts/sunk.py` has the broken courses, fallen blocks and heaps of sand. A house over cave stairs needs dark flags in its doorway: its own shadow lies across the open stairs, and lamps would light it. `game/assets/land/sunken.txt` places them.

## Stilltown

The `still-*` models are the bell tower, the ferry and the winch of the jetty. `still-parts/still.py` has their wet wood and rope. The decks and houses come from plans in `game/assets/buildings/`. `game/assets/land/stilltown.txt` places the models.

## The Trappers' Post

The `trap-*` models are the low palisade, the gate, the hide frames, the furrier's stall and the storehouse on legs. `trap-parts/trap.py` has the pelts, frames and rolls of fur. `game/assets/land/trappers.txt` places them.

## Lantern Watch

The `watch-*` models are the low wall, the gate, the tower, the chaplain's niche and the lamp of the trail. `watch-parts/watch.py` has the lanterns, candles and flags. Its stone is darker than the ruins of the forest, because lamps bleach pale stone. `game/assets/land/lantern.txt` places them.

## North Watch and the Smugglers' Cove

The `north-*` models are the gate, the tower, the wall and the shelter with bunks. `north-parts/north.py` builds on `watch-parts`.

The `cove-*` models are the counter, the stall, the caches, the cutter, the rock stack and the shaded lamp. `cove-parts/cove.py` has their shared pieces.

`game/assets/land/north.txt` and `game/assets/land/cove.txt` place them.

## Caves

`cave-parts/cave.py` holds the colours, rocks, lanterns, mushrooms and crystals for all of them. The `deep-*` models are Deepgate: the bridge, the stone king, his seal, columns, a lamp and the rock of the waterfall. `cave-*`, `mine-*` and `tomb-pillar` stand in the other parts. `cave-larder` belongs to the troll and `cave-brood` to the Spider Queen. The deck of the bridge lies at height 0 and its foot at -2.8. The water is drawn by the game. `game/assets/land/deep.txt` places them.

## First Bell and the road

The `bell-*` models are the wall, the gate, the stone Warden and the practice dummy. `bell-parts/bell.py` has their masonry. The line of the wall in `bell.txt` must match `BORDER` in `game/src/sim/bell.rs`; a test compares them.

The `road-*` models are the signpost, the milestone, the shrine, the wrecked wagon and the lookout. `game/assets/land/road.txt` places them. The finds are the camp, the tower stump, the knight, the spring, the graves, the wish tree, the arch and the ribs. `road-parts/road.py` holds their colours, stones and masonry, and `game/assets/land/finds.txt` places them.
