# Skills and levels

You get better at what you do. `me.skills` has your levels, the event `level` tells a new one. No level is ever lost, not by death either. All begin at level %low%, and %top% is the highest.

## What teaches what
| Skill | What teaches it | What a level brings |
|---|---|---|
%skills%

Bare fists, practice fights (`spar`), hurting yourself and healing yourself teach nothing.

## How much
**Work** teaches by its time: a second with a bronze tool gives %pay% experience at a thing of level %low% and %richer% percent more for each level that the thing needs. Better metal does the same work in less time, so it teaches faster. An empty piece of rock teaches as well. A full pack does not stop the lesson: what has no room falls down.

**Fighting** teaches by what really happened, %lesson% experience for each point:
- `strength`, `archery`, `arcana`: health that you took from a person **or an animal**. What a shield stops, or what goes beyond their last health, does not count.
- `devotion`: health that you gave back to **somebody else**, and damage that your held `guard`, `wall` or `dome` stopped.
- `defense`: damage that your raised shield and your armor stopped. So somebody must hit you.
- `health` gets %health% percent of all these on top.

| Level | Experience to the next | Bronze work for it | Or points of damage, healing |
|---|---|---|---|
%levels%

From level %low% to %top% it is %whole% hours of bronze work at things of your own level. Runes: casts with two from level %two%, with three from level %three%, in `arcana` and `devotion` each for itself.

## Good ways, alone
| Skill | Do this |
|---|---|
| `mining`, `forestry`, `foraging` | `gather()` in a loop, always at the hardest kind you can work, with the best metal. See `bellward:gathering`, `bellward:world` |
| `arcana` | Hunt animals with `bolt` or `beam` |
| `strength` | Hunt with a blade or a staff. An axe counts too |
| `archery` | Hunt with a bow. Arrows are not used up |
| `devotion` | Heal hurt animals or anybody who is hurt. They need not ask |
| `defense` | Wear metal, hold a shield, and stand `block` against whoever attacks |
| `health` | Comes along with all of these |
| Crafting skills | See `bellward:crafting` |

**A script that only waits until somebody is hurt or comes near teaches next to nothing.** Do work that needs nobody. Get an axe, a pickaxe and a sickle on your belt first (`me.belt`): trees grow everywhere, so tools teach many times more than a walk between herds.

```lua
-- Works at all it finds, hunts with a blade, then the nearest place left.
local left = {}
local function hunt()
  local prey = nearest("animal", 12)
  return prey and go_to(prey, { near = 1, run = true, within = 5 }) and strike(prey)
end
while true do
  if #left == 0 then
    left = { %round% }
  end
  table.sort(left, function(a, b) return distance(a) > distance(b) end)
  go_to(table.remove(left), { near = 3, run = true, within = 90 })
  for _ = 1, 30 do
    if not (hunt() or gather()) then break end
    wait(0.1)
  end
end
```

Others on the same round empty it before you. When `me.skills` stands still for minutes, change the work or the place.

## Good ways, with a teammate
A teammate can be hit and healed again and again. That is no practice fight: it teaches. All is real, so stop in time.

- One strikes, the other heals between: `strength` or `arcana` and `archery` for one, `devotion` for the other, `health` for both.
- One strikes, the other holds `block`: `defense` for the one with the shield. What the shield stops teaches the striker nothing, so take turns.
- Three: one strikes, one blocks, one heals the first.
- Agree with `say` or `tell_party` first, also on a word for stop.

Both run this one. It hits a mate who is well and heals one who is hurt:

```lua
-- Strength or arcana, devotion and health, with one from my party.
local function mate() return nearest("person", 12, function(p) return p.party end) end
while true do
  local who = mate()
  if not who then
    wait(1)
  elseif who.health < 60 or me.health < 40 then
    if not cast("heal", who, { hold = 1 }) then
      wait(1)
    end
  elseif me.weapons.main ~= "punch" and me.weapons.main ~= "bow" then
    if distance(who) > 1.2 then
      go_to(who, { near = 1, within = 3 })
    end
    strike(who)
  else
    keep_distance(who, 5)
    cast("beam", who, { hold = 1 })
  end
  wait(0.1)
end
```

For `defense` one holds the shield with this script, while the other runs the one above. It stops striking when the shield does not hold:

```lua
-- Defense. Lets the shield rest before the stamina is out, or it breaks.
while true do
  local who = nearest("person", 6, function(p) return p.party end)
  if who and me.stamina > 45 then
    face(who)
    block(who)
    wait(0.2)
  else
    let_go()
    wait(1)
  end
end
```

Heals whoever needs it, person or animal:

```lua
-- Devotion.
while true do
  local who = nearest("person", 12, function(p) return p.health < 80 end)
    or nearest("animal", 12, function(a) return a.health < 0.9 end)
  if who and can_cast("heal") then
    cast("heal", who, { hold = 1 })
  else
    local other = nearest("person", 20)
    if other then
      follow(other, 4)
    end
    wait(0.5)
  end
end
```

Look now and then whether it goes up, and how fast: `me.skills.mining.level`, and `.share` from zero to one of the way to the next.
