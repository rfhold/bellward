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

## The dragon pit

`waste-hoard` is the heap of coins with a crown, a cup, a chest, two swords and a shield, `waste-melt` basalt that fire has melted. `waste-skull`, `waste-rib` and `waste-rib-low` are the bones of a much larger dragon; the low rib is broken short, so that it does not hide who walks under it, and `waste-rib-tip` is the half that lies on the ramp. The other ribs arch high enough to leave the walker free in the picture. A rib arches 7.4 m toward -Y, so that side goes over the ramp. `waste-tusk` stands in pairs at the ways out. `waste-fallen` is what is left of somebody: shield, lance and helm. `waste-parts/bones.py` has the bone and `waste-parts/cinder.py` the stone. The walls and the claw marks are no models: `game/src/world/pit.rs` draws them. `game/assets/land/finds.txt` places the models.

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

## The island in the sky

`isle-parts/isle.py` holds the pale stone, turf, gold and lanterns. `isle-bell` is the great bell: it hangs 5 m high between four ribs of stone, one of them broken, so that nobody who stands under it is hidden. `isle-cradle` is where one wakes, `isle-crag` rock in steps, `isle-tree` a tree bent by the wind, and `isle-lamp` the lantern at each way. Gold belongs to the bell alone. The rock, turf and bridges of the island itself are drawn by `game/src/world/isle/land.rs`.

## Caves

`cave-parts/cave.py` holds the colours, rocks, lanterns, mushrooms and crystals for all of them. The `deep-*` models are Deepgate: the bridge, the stone king, his seal, columns, a lamp, the rock of the waterfall and the two wardens with bowls of fire beside it. `cave-*`, `mine-*` and `tomb-pillar` stand in the other parts. `cave-larder` belongs to the troll. `cave-brood`, the older nest of the Spider Queen, stands nowhere at present. `cave-husk` is a skin that she shed, `cave-legs` the largest of them, which stands over the way like a gate with eggs in its shell, `cave-funnel` the great funnel of silk at the back wall of her hall, and `cave-wrapped` prey in silk. `cave-cocoon` is a rope of silk between two fangs of rock with a stag, a man and something small hung on it, in her larder, `cave-well` the quiet well before the gate, `cave-giant` is the head of a king of Deepgate that was never finished, with the masons' scaffold, `cave-crane` their crane, `cave-blocks` lie ready for Deepgate, `cave-frozen` is a mammoth in a frozen waterfall in the troll's hall, and `cave-work` a lamp on three legs that the masons carry to their work.

Each part of the caves has one landmark that is known from all four directions:

| Part | Landmark |
|---|---|
| Workings | `mine-chute`, a bin for ore on tall legs with its chute |
| Cinder Fork | `cave-hoist`, the black wheel with a bucket of hot slag |
| Underfire | `ember-crown`, leaning pillars of basalt round a vent |
| Cold Fork | `ice-web`, a frozen web between three fangs of ice |
| Frost Watch | `frost-beacon`, a beacon with a cold blue fire |
| Pool | `pool-organ`, dripstone pillars over four basins |
| Deepgate | `deep-wardens`, two stone wardens beside the fall |
| Masons' Yard | `kings-hand`, the hand of a stone king on its sledge |
| Kings' Quarry | `cave-giant`, the head of the same king |
| Grove | `cave-fallen` and `cave-cap`, a cap on its edge and the great one that still stands |
| Goblin camp, toll camp, goblin burrow | `goblin-totem`, `goblin-toll`, `goblin-pot` |
| Sinkhole | `sink-tree`, a tree in the light that falls in |
| Dry river | `cave-boat`, a stranded boat |
| Tombs of the desert | `tomb-beetle` with the golden sun, `tomb-king` on his throne, `cave-sand` with a broken obelisk, and `tomb-loot` in the robbers' hole |
| Smugglers' cave, bear den, unicorn hollow | `cove-hull`, `bear-log`, and `cave-root` over the spring |

`cave-fall`, an older frozen waterfall, stands nowhere at present. `lit` in `cave.py` colors a face by the way it looks, `curve` lays a soft line through points, and `gnarl` makes a twisted root or trunk along one. Keep the last argument of `lit` small on long round forms, or they look like a chess board. `cloth` in `cave.py` gives an open sheet of silk a thickness, for the kit takes only closed forms. The deck of the bridge lies at height 0 and its foot at -2.8. The water is drawn by the game. `game/assets/land/deep.txt` places them.

## The Old Bell and the road

The `bell-*` models are the wall, the gate, the stone Warden and the practice dummy. `bell-parts/bell.py` has their masonry.

The `road-*` models are the signpost, the milestone, the shrine, the wrecked wagon and the lookout. `game/assets/land/road.txt` places them. The finds are the camp, the tower stump, the knight, the spring, the graves, the wish tree, the arch and the ribs. `road-parts/road.py` holds their colours, stones and masonry, and `game/assets/land/finds.txt` places them.
