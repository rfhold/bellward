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

Fields: `id`, `name`, `team`, `kind` (`"ally"`, `"foe"`, `"stranger"`), `at`, `speed`, `facing`, `health`, `down`, `ghost`, `doing`, `weapons`, `rolling`, `chilled`, `frozen`, `seen`.

A `name` stays for ever, an `id` can be another one after a restart of the game. So keep names, and compare them: `who.name == "THEIR NAME"`. A name may be empty.

```lua
local who = nearest("person")
if who and who.doing then
  print(who, "does", who.doing.action, "for", who.doing.since)
end
```

## Ties
Everybody is a `"stranger"` until your script says otherwise: `befriend(who)` makes an ally, `oppose(who)` a foe, and `forget(who)` takes it back. Only people of your own team are allies from the start. Most characters have no team, `me.team` is 0 then.

A tie is only yours. The other one is not told and may see you differently. It changes no rule: spells hurt and heal allies, foes and strangers alike. It decides what `kind`, `nearest`, `danger` and the events `ally_hurt`, `ally_down` and `foe_down` mean. It is kept by name over new scripts, death and restarts, so a script may say it again, but does not have to. `ties` in the answer of `look` shows all of them.

## Helpers
| Call | Gives |
|---|---|
| `nearest(what)`, `nearest(what, metres)` | the nearest one, or **nil** |
| `all(what)` | a list, nearest first |
| `person(name)`, `person(id)` | the person, or nil if you have not seen them |
| `danger(seconds)` | the spell of a foe or stranger that reaches you first within that time (1 if left out), or nil. It has `at`, `speed`, `owner`, `meets` |
| `distance(a, b)` | metres. Without `b` from you |
| `direction(a, b)` | a place of length 1 from a to b |
| `place(x, y)` | a place |
| `can_cast(spell, runes)` | true, or false and the reason |
| `reach(spell)` | metres |
| `time()` | seconds, only good for differences |

`what` is one of `"person"` (anyone alive), `"stranger"`, `"ally"`, `"foe"`, `"fallen"` (anyone but a foe who can be revived), `"item"`, `"solid"` (trees and rocks), `"spell"` (those in the air of foes and strangers), `"ward"`.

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
`view.time`, `view.lag`, `view.others` (persons), `view.spells`, `view.wards`, `view.items` (`{ id, at }`), `view.solids` (`{ at, radius }`).

```lua
for _, item in view.items do
  print(item.id, distance(item))
end
```
