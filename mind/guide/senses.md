# Senses

You see what a player at your character would see: about 9 m to each side and 8 m up and down. Everything but `me` is seen a little late, by `view.lag` seconds.

## me
| Field | Is |
|---|---|
| `at`, `speed`, `facing` | places with `x` and `y`, in metres |
| `health`, `stamina` | 0 to 100. A roll needs 30 stamina |
| `runes` | `arcane fire ice life storm ward wind`. 999 never run out |
| `pages` | list of `{ spell, uses }` in the held book |
| `doing` | nil or `{ action, since, gathered, power }` |
| `weapons` | `main` and `off`, each the action it does, or nil |
| `pack` | list of item ids |
| `can_roll`, `rolling`, `broken`, `wet`, `helpless` | true or false. `broken`: the guard gave way |
| `own_rest` | seconds until `cast_on_me` works again |
| `ghost` | nil, `"bound"` or `"free"`. See Dying in verbs |
| `body` | the place of your body or grave while you are a ghost |
| `name` | your name |
| `id`, `team` | numbers |

## Persons
`nearest`, `all`, `person` and events give persons. A person always shows the newest look. If it is out of sight, it keeps the last one, and `seen` is false.

Fields: `id`, `name`, `team`, `kind` (`"foe"`, `"ally"`, `"other"`), `at`, `speed`, `facing`, `health`, `down`, `ghost`, `doing`, `weapons`, `rolling`, `chilled`, `frozen`, `seen`.

A `name` stays for ever, an `id` can be another one after a restart of the game. So keep names, and compare them: `foe.name == "Wren"`. A name may be empty.

```lua
local foe = nearest("foe")
if foe and foe.seen and foe.doing then
  print(foe, "does", foe.doing.action, "for", foe.doing.since)
end
```

## Helpers
| Call | Gives |
|---|---|
| `nearest(what)`, `nearest(what, metres)` | the nearest one, or **nil** |
| `all(what)` | a list, nearest first |
| `person(name)`, `person(id)` | the person, or nil if you have not seen them |
| `danger(seconds)` | the hostile spell that reaches you first within that time (1 if left out), or nil. It has `at`, `speed`, `owner`, `meets` |
| `distance(a, b)` | metres. Without `b` from you |
| `direction(a, b)` | a place of length 1 from a to b |
| `place(x, y)` | a place |
| `can_cast(spell, runes)` | true, or false and the reason |
| `reach(spell)` | metres |
| `time()` | seconds, only good for differences |

`what` is one of `"foe"`, `"ally"`, `"fallen"` (an ally who can be revived), `"person"` (anyone alive), `"item"`, `"solid"` (trees and rocks), `"spell"` (hostile ones in the air), `"ward"`.

Places can be added, taken from each other and multiplied by a number:

```lua
local foe = nearest("foe")
if foe then
  local soon = foe.at + foe.speed * 0.5
  print("in half a second at", soon, "that is", distance(soon), "m away")
  go_to(soon + direction(foe, me) * 3, { within = 2 })
end
```

## view
`view.time`, `view.lag`, `view.others` (persons), `view.spells`, `view.wards`, `view.items` (`{ id, at }`), `view.solids` (`{ at, radius }`).

```lua
for _, item in view.items do
  print(item.id, distance(item))
end
```
