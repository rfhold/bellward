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
