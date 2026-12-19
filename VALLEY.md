# The valley

> Original map study. See the [player guide](README.md) for the current valley and rules.

Design proposal for [Bellward](CONCEPT.md). The images show art direction. Distances, prices and timings below are initial playtest values.

## A map worth learning

![Valley overview](concept/valley/valley.png)

Start with a 320 × 320 metre valley. A typical view covers 40 × 23 metres. At 7 metres per second, a straight run from the castle to the ward takes 23 seconds. A runner at 3.5 metres per second takes twice as long. That difference gives the keeper time to recover from a bad intercept.

Keep the same valley throughout a run. Let players retry the seed or roll a new one after defeat. The shop stays beside the castle bell. Other landmarks change position.

| Example layout | Short route | Long route | Tactical choice |
|---|---|---|---|
| Split River | Shallow ford | Dry mill bridge | Risk a shock or let archers reach the bridge? |
| High Orchard | Exposed stone stairs | Orchard ramp behind a wall | Take the high ground or flank the archers? |
| Cinder Wood | Narrow pine path | Open quarry road | Burn the path now or save the trees for a later wave? |

### Procedural generation

1. Pick the central castle site and four outer breach sites. Reserve clear space for the gate and shop.
2. Use the seed to shape three broad elevation bands at 0, 4 and 8 metres. Carve a river downhill. Place at least one ford and one dry bridge.
3. Connect each breach to the gate. Add a loop between adjacent roads so the keeper can change fronts without a trip through town.
4. Fit village plots beside roads. Choose a footprint, rotate the door towards the road, then attach walls, roof, porch and chimney. Leave the door clear.
5. Place a landmark at each major junction. Put chests on optional detours, pots near doorways and tree clusters beside escape routes.
6. Check paths with the widest ground enemy. Verify that the keeper can reach every chest, shrine and shop entrance. Reject seeds with isolated paths or mandatory hazards. After bounded retries, use a known good layout.

Use separate random sequences for terrain, structures, decoration and loot. A new pot variant must leave the river and roads intact. Test 100 seeds for connectivity and repeatability before art polish.

![Modular village and terrain pieces](concept/valley/kit.png)

## Navigation and elevation

![Ridge encounter](concept/valley/ridge.png)

The camera follows the keeper. The minimap keeps north up and shows roads, water, cliff edges, ramps and bridges. A white arrow marks the keeper. A gold tower marks the castle. A scale marks the shop. Hollow chest icons mean empty. A filled icon means fresh loot.

Before a wave, a cracked ring marks each imminent breach. During combat, edge arrows point to off-screen threats near the gate. Keep gate health visible at all times. Press **M** for a full map with a waypoint. Use distinct shapes so colour never carries a warning alone.

Stairs and ramps connect heights. Cliffs block movement. Aim at the first visible surface under the cursor. Show a blocked target marker if a cliff intercepts a shot. A bridge has its own dry surface above the water. Hide roofs above the keeper inside houses.

## The terrain fights back

![Lightning at the ford](concept/valley/ford.png)

**Water conducts shock.** A lightning hit sends a white ripple through connected shallows up to eight metres away. After half a second, the marked water shocks everyone in it for two seconds, including the keeper. Dry banks, islands and bridge decks stay safe. A separate pond stays safe even if it lies within range.

![Fire at the forest edge](concept/valley/fire.png)

**Trees carry fire.** A flask ignites a tree for six seconds. Every two seconds, flames reach a nearby tree within three metres. Roads, bare rock and water break the chain. Fire hurts both sides. A black trunk marks spent fuel for the rest of the run.

**Combo:** set fire to the pine path to divert spiders into the ford. Cross the bridge, turn and cast lightning. If the spiders reach dry ground first, the flask still bought time.

## Loot and the shop

![Chest, pot and tree states](concept/valley/props.png)

Each chest grants one roll per wave. The ward pulse refills empty chests. Full chests keep their contents. Pots break on a hit and drop coins or a flask. Broken pots stay broken until the next run. Neither a shop visit nor a map transition refreshes loot.

![Castle market](concept/valley/market.png)

Press **F** at the striped stall between waves. Buy supplies, sell salvage or pay for a gate repair. Keep staples in stock and rotate two specialist items after each wave. See [Bell & Brass](SHOP.md) for equipment, special abilities and the shop layout.

| Example stock | Gold | Use |
|---|---:|---|
| Health draught | 6 | Restore 30 health |
| Fire oil | 8 | Ignite a patch of ground or a tree |
| Storm flask | 10 | Shock a ford without an Arcane skill point |
| Mason's labour | 15 | Restore 20 gate health, up to maximum |
| Insulated boots | 22 | Halve shock duration |
| Forked staff | 35 | Unlock chained lightning at Arcane rank 3 |

Example: with 23 gold and a damaged gate, buy repairs plus fire oil or spend 22 on boots for the next river fight.

## Five waves on Split River

![Keeper gear and enemy silhouettes](concept/valley/roster.png)

1. **The mill road.** Goblins rush the gate. Follow the breach marker, intercept them and open the mill chest. Watch its icon refill after the last kill.
2. **The ford.** Skeleton archers cover zombies in the shallows. Shock the water from the bridge. A pot beside the mill holds a spare storm flask for this tutorial.
3. **The orchard.** Spiders spread through the trees. A fire cuts off one route. A second pack takes the stairs.
4. **Two bells.** Goblins leave the west breach first. A troll enters the north road twelve seconds later. Use the ridge shortcut to switch fronts.
5. **The drowned reeve.** A giant armoured troll tears stones from the riverbank. Its club sends a shock through the shallows. Lure it onto dry land or risk the ford for a faster kill.

After each wave, the bell restores the ward. The gate, broken pots and charred trees preserve the consequences of the fight.
