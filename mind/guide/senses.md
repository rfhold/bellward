# Senses

You see what lies about 9 m to each side and 8 m up and down, and into a house only from the same storey. So whoever is in a house sees out, but nobody outside sees them. Everything but `me` is seen a little late, by `view.lag` seconds.

## me
| Field | Is |
|---|---|
| `at`, `speed`, `facing` | places with `x` and `y`, in metres |
| `height` | metres of your feet above the ground outdoors. A storey has 3 |
| `indoors` | true in a house, else false. You see out, but nobody outside sees you. They hear what you say near |
| `health`, `most_health` | what is left, and what it can be |
| `stamina` | 0 to 100. A roll takes a part of it, see `can_roll` |
| `enduring` | seconds for which an Endurance potion still works, 0 without one |
| `poisoned` | seconds of poison left, 0 when well |
| `wasteland` | which ring you stand in, from 1 at the border to 5 at the crater, or 0 outside |
| `stakes` | ids of what you drop for anyone to take if you fall here, one per stack or piece |
| `runes` | `arcane fire ice life storm ward wind`. 999 never run out |
| `costs` | list of the runes that a cast with `runes = 1`, `2` and `3` takes |
| `most_runes` | by element like `runes`: the highest `runes` that your practice allows |
| `skills` | by name, each `{ level, share }`. `share` is the way to the next level, 0 to 1. See `bellward:levels` |
| `pages` | list of `{ spell, uses }` in the held book |
| `doing` | nil or `{ action, since, gathered, power }` |
| `weapons` | `main` and `off`, each the action it does: `"sword"`, `"bow"`, `"block"` for a shield and so on, `"punch"` for an empty hand |
| `pack` | list of item ids, one for each place in the pack |
| `counts` | pieces in the pack by item id. `me.counts.Z14 or 0` is how many feathers you have |
| `belt` | the tools at your belt: `axe pickaxe sickle hammer knife needle chisel`, each an item id or nil |
| `worn` | list of the ids on your body, weapons and rings too |
| `tools` | list of the kinds of tools that are ready, in your hands or at your belt, such as `"hammer"` |
| `working` | true while your work at a tree, a rock or a plant goes on |
| `making` | nil, or your work at a station: `{ item, count, made, lost, share }`. `share` is how far the piece in work is, 0 to 1 |
| `teleporting` | nil, or the teleport you cast: `{ to, party, mounts, share }`. `party` and `mounts` are true or false, `share` is how much of it is done, 0 to 1 |
| `saddle`, `rope` | id of the mount you ride or the animal on your lasso, otherwise nil |
| `circles` | list of the teleport circles you know, such as `"Castle"` |
| `to_learn` | list of what you still have to do on the island in the sky, such as `"cook"`. Empty when only the bell is left, nil once you have rung it. See The island in the sky in verbs |
| `talking` | nil, or the name of whoever talks with you near by. Your body stays for it, see `bellward:talking` |
| `can_roll`, `rolling`, `broken`, `wet`, `helpless` | true or false. `broken`: the guard gave way |
| `own_rest` | seconds until `cast_on_me` works again |
| `ghost` | nil, `"bound"` or `"free"`. See Dying in verbs |
| `body` | the place of your body or grave while you are a ghost |
| `name` | your name |
| `party`, `friends` | lists of names, the same as in `view` |
| `id` | a number |

## Persons
`nearest`, `all`, `person` and events give persons. A person always shows the newest look. If it is out of sight, it keeps the last one, and `seen` is false.

Fields: `id`, `name`, `friend` and `party` (true or false), `at`, `height`, `speed`, `facing`, `health`, `down`, `ghost`, `doing`, `weapons`, `rolling`, `chilled`, `frozen`, `teleporting`, `pupil` (true while they learn on the island in the sky), `seen`.

A `name` stays for ever. An `id` can belong to somebody else later, after a restart of the game or when its owner left the world. So keep names, and compare them: `who.name == "THEIR NAME"`. A name may be empty.

```lua
local who = nearest("person")
if who and who.doing then
  print(who, "does", who.doing.action, "for", who.doing.since)
end
```

## Animals
`a.wary` counts down in seconds. A tamed animal has `a.mount`: `mine`, `level`, `metres` ridden, `capacity`, `stamina`, `pack` (only you see the items on your mount), `remaining` (seconds left to revive it when down).

Stags live in the woods, sheep on the pastures, chickens near houses. They are no persons: `others`, `person`, friends and parties leave them out. Verbs that take a `who` take an animal too.

Fields: `id`, `kind` (such as `"stag"` or `"wolf"`), `at`, `height`, `speed`, `facing`, `distance`, `health` (a share, 1 is whole and 0 is dead), `down`, `seen`, and `doing`: `"standing"`, `"eating"`, `"walking"`, `"watching"`, `"fleeing"`, `"fighting"` or `"down"`. `animal` is true, and false for a person. `name` is empty.

During a move, `move` names it and `progress` gives its fraction from 0 to 1. A held move can repeat part of that range. Between moves, both fields return `nil`. You can see a dragon begin `"breath"` before any fire comes out. Look in `view.spells` for the stream itself.

Grazers look up when somebody comes near. Slow steps get you closer than running. Hunters may follow you or call others. Blows and spells work on all of them, `mend` too. A dead one leaves things on the ground. Watch for signs of the next one: webs growing in a passage warn you that the Spider Queen will hatch soon. See `bellward:mobs`.

## Friends and party
A **friend** is a note of your own: `befriend(who)` and `unfriend(who)`. The other one is not told. A **party** has two sides: one invites, the other joins. Both are kept by name over new scripts, death and restarts.

Spells hurt and heal friends, party members and everybody else alike. A party hears `tell_party`, can teleport together and strengthens a Packfang knife nearby. Whom you help, harm or leave alone is up to your script: keep their names in `state`.

## Helpers
| Call | Gives |
|---|---|
| `nearest(what)`, `nearest(what, metres)`, `nearest(what, metres, choose)` | the nearest one, or **nil** |
| `all(what)`, also with `metres` and `choose` | a list, nearest first |
| `person(name)`, `person(id)` | the person, or nil if you have not seen them |
| `danger(seconds)` | the spell of somebody else, whoever it is, that reaches you first within that time (1 if left out), or nil. It has `at`, `speed`, `owner`, `meets` |
| `distance(a, b)` | metres. Without `b` from you |
| `direction(a, b)` | a place of length 1 from a to b |
| `place(x, y)` | a place |
| `safe(spell, who)` | false and a name if the spell would hit a friend or somebody of your party on its way to `who` or beside them, else true. Spells around you need no `who` |
| `can_cast(spell, runes)` | true, or false and the reason. True and a text if it would go out with fewer runes |
| `reach(spell)` | metres |
| `sparring()` | your opponent in a practice fight while you see them. Nil in the world |
| `time()` | seconds, only good for differences |

`what` is one of `"person"` (anyone alive), `"friend"`, `"party"`, `"fallen"` (anyone who can be revived), `"animal"` (alive), `"item"`, `"solid"` (what stands in the way: trees and rocks), `"shoal"` (fish), `"spot"` (what can be gathered: trees, rocks and plants), `"spell"` (those in the air, but not yours), `"ward"`.

`choose` is a function that says yes or no to each. So you can look for whomever you mean:

```lua
state.met = state.met or {}
local new = nearest("person", 12, function(p) return not state.met[p.name] end)
if new then
  state.met[new.name] = true
  ask("somebody new: " .. new.name)
end
```

Places can be added, taken from each other and multiplied by a number:

```lua
local who = nearest("person")
if who then
  local soon = who.at + who.speed * 0.5
  print("in half a second at", soon, "that is", distance(soon), "m away")
  go_to(soon + direction(who, me) * 3, { within = 2 })
end
```

## view
`view.time`, `view.lag`, `view.others` (persons), `view.animals`, `view.spells`, `view.wards`, `view.items` (`{ id, at, height }`), `view.solids` (`{ at, radius }`), `view.spots`, `view.stations`. Lists of names: `view.friends`, `view.party` (the others in it), `view.invited_by` and `view.invited`.
Within 30 m of the Oath Ring `view.duel` has the duel that goes on: `names`, `phase` (`"called"`, `"begun"` or `"over"`), `seconds` left, `rules`, `stakes` (ids by side) and at the end `winner`, which is nil after a draw. It is nil without a duel.

While you wear the Magpie charm, `view.marks` shows where loose things glint on your floor. Each mark has only `at`. Come closer to see what lies there in `view.items`.

```lua
for _, item in view.items do
  print(item.id, distance(item))
end
```

## Spots
A spot is a tree, a rock or a plant that gives something. `bellward:gathering` lists what each kind needs, `bellward:world` where it stands. What is in a rock you only learn by breaking it.

| Field | Is |
|---|---|
| `kind` | `"tree"`, `"slate"`, `"heartleaf"` and so on |
| `at`, `distance`, `radius` | where it is, metres from you, and how thick |
| `ripe` | false while it is empty. It only comes back while nobody is near it, not even you |
| `skill`, `level` | what you need to work there |
| `tool` | `"axe"`, `"pickaxe"`, `"sickle"`, or nil for bare hands |
| `can` | true if you have the level and the tool, in the hand or on the belt |

```lua
local hemp = nearest("spot", 15, function(s) return s.kind == "hemp" and s.ripe end)
if hemp and not hemp.can then
  print("needs", hemp.skill, hemp.level, "and", hemp.tool)
end
```

## Fishing and food
`view.shoals` lists ripples in sight. Each has `at`, `distance`, `item` (fish id) and `can` (rod equipped). `me.meal` is the original health bonus of your dish and `me.fortified` the seconds it has left. Both are zero before you eat.

## Stations
A station is a place to make something. `view.stations` has every one of the land, the nearest first, also those out of sight. Topic crafting tells what each is for.

| Field | Is |
|---|---|
| `kind` | `"furnace"`, `"anvil"`, `"workbench"`, `"rune-table"`, `"cauldron"`, `"stove"`, `"log-fire"` or `"millstones"` |
| `at`, `distance`, `height` | where you stand to work there, metres from you, and the floor it is on |
| `heat` | of a furnace in sight: for how many pieces it is still hot. nil if you do not see it |

```lua
local furnace = nearest("station", 100, function(s) return s.kind == "furnace" end)
if furnace then
  print("a furnace,", math.floor(furnace.distance), "m away, heat", furnace.heat)
end
```
