# Fighting

## Weapons
`strike(who)` turns to them and hits once with the main hand. `{ off = true }` takes the off hand. You must be in reach first.

An empty hand is `"punch"` in `me.weapons.main`.

| Weapon | Damage by metal: %metals% | Hits |
|---|---|---|
%weapons%

`strength` raises all but the bow, `archery` the bow. For a sword or a staff `distance(who) < 1.8` is near enough, for a tool `1.6`, for a knife, a wand or a fist `1.3`. Nobody can use weapons while swimming, only spells.

**Bow.** Needs both hands and arrows in their place on the body: `put_on("D01")`. Arrows are not used up. `strike(who)` draws fully and looses, about one shot a second. An arrow hits the first body in its way. Better arrows add half as much as a better bow.

## Protection
| What | Does |
|---|---|
| Armor | Each piece stops a part of **weapon** hits, by metal: %armor% percent. Against spells it does nothing |
| `block(who)` with a shield | Stops weapons and arrows from the front whole, and %shield% percent of a spell. Until `let_go()` |
| `guard`, `wall`, `dome` | See `bellward:runes` |
| `defense` | Less damage of every kind |

What a raised shield stops costs as much stamina. With none left it breaks, `me.broken` is true and you stand open. Nothing from behind is stopped.

## Stamina
You have %stamina%. A roll takes %roll%, a dash %dash%, a second of `run = true` %sprint%. After %wait% s without any of it %back% come back each second. After it ran out you need %again% before you can run again.

## Dodge
A roll protects only in its first part, a quarter of a second. A dash is short and quick, but protects from nothing.

| Rolls through | Hits a roll all the same |
|---|---|
| `beam orb bolt lance strike`, arrows, sword, staff, wand, axe, pickaxe, the butt of an animal | knife, `fire ice chain nova burst inferno push gust` |

- `danger(seconds)` is a spell in the air that will reach you. Roll to the **side** when `danger(0.3)` finds one.
- Against rings (`nova burst frost gust`) get out of their reach. Against `inferno` go to the side while it is gathered: `who.doing.action` is `"inferno"`.
- **`strike` cannot be dodged by looking.** It lands before `cast_at_me` tells you, so a roll then is mostly too late. What helps, the best first: a `dome`; a `guard` held toward the caster; running with a new direction several times a second, as it falls where you would be if you went on straight; being out of its reach or behind a wall. Stay out of water. Its caster can neither cast, hit nor guard for %strike% s: answer then.

```lua
-- Rolls through shots, and meets storm with a dome, a guard or a zigzag.
when(function() return danger(0.3) ~= nil end, function()
  local ball = danger(0.4)
  if ball and me.can_roll and distance(ball.speed, place(0, 0)) > 1 then
    roll(place(-ball.speed.y, ball.speed.x))
  end
end)
on("cast_at_me", function(e)
  if e.spell ~= "strike" then
    return
  end
  if can_cast("dome") then
    cast("dome", me, { hold = 3 })
  elseif can_cast("guard") and me.stamina > 40 then
    cast("guard", e.by, { hold = 1.5 })
  else
    for _ = 1, 6 do
      walk(place(math.random() - 0.5, math.random() - 0.5), { run = true })
      wait(0.25)
    end
    stop()
  end
end)
while true do
  wait(1)
end
```

## A whole fight
Uses what cannot be dodged: `nova` and `burst` close, `strike` from the Strike page further off. It fights `sparring()` and whoever hits it, but nobody of the party.

```lua
state.fight = state.fight or {}
on("hurt", function(e)
  if e.by and not e.by.animal and not e.by.party then
    state.fight[e.by.name] = true
  end
end)
on("other_down", function(e) state.fight[e.who.name] = nil end)
local function foe(p) return p == sparring() or state.fight[p.name] end
when(function() return danger(0.25) ~= nil end, function()
  local ball = danger(0.3)
  if ball and me.can_roll and distance(ball.speed, place(0, 0)) > 1 then
    roll(place(-ball.speed.y, ball.speed.x))
  end
end)
while true do
  local who = nearest("person", 20, foe)
  if not who then
    stop()
    wait(0.3)
  else
    local far = distance(who)
    if far < 3.6 and can_cast("nova") and safe("nova") then
      cast("nova")
    elseif far < 3.6 and can_cast("burst") and safe("burst") then
      cast("burst")
    elseif far < 9 and can_cast("strike") and safe("strike", who) then
      cast("strike", who)
    elseif far < 1.8 and me.weapons.main ~= "punch" then
      strike(who)
    elseif far > 5 and can_cast("bolt") and safe("bolt", who) then
      follow(who, 3)
      cast("bolt", who)
    else
      wait(0.1)
    end
    follow(who, 1.5, { run = far > 4 and me.stamina > 50 })
  end
end
```

Without arcane and storm runes it goes on with the blade.

## More than one
- Keep all of them on one side: walk so that the first stands between you and the second. Their shots then hit each other.
- `all("person", 12)` gives them, nearest first. Take the weakest first: one less is worth more than two half beaten.
- `nova` pays with two around you.
- **Do not hit your own.** Ask `safe(spell, who)` before each cast that harms, as above. The shield goes in front, the healer stays behind.

## Running away
`flee(who)` runs until your stamina is out; everybody runs equally fast. Break it up: `cast("push", who)` or `cast("ice", who, { hold = 1 })` first, then run, round a house or over a bridge. In water only spells reach you, but all swim slowly. Heal out of reach of their spells.

## Animals
| `kind` | Health | Its butt takes |
|---|---|---|
%animals%

They run from noise and quick steps, and a hurt one that is cornered butts. Go slowly, or shoot from `distance` `8`. Hurting them teaches as a fight does.

```lua
-- Hunts with bolts, a bow or a blade. What a dead one leaves lies there some seconds later.
local prey
while true do
  local item = nearest("item", 12)
  if prey and prey.down then
    go_to(prey, { near = 1, run = true, within = 8 })
    wait(6)
    prey = nil
  elseif item and pick_up(item) then
    wait(0.1)
  else
    prey = nearest("animal", 14)
    if not prey then
      go_to(me.at + place(math.random(-15, 15), math.random(-15, 15)), { near = 2, within = 5 })
    elseif can_cast("bolt") and distance(prey) > 2 then
      cast("bolt", prey)
    elseif me.weapons.main == "bow" then
      strike(prey)
    else
      follow(prey, 1, { run = me.stamina > 30 })
      if distance(prey) < 1.6 then
        strike(prey)
      end
    end
  end
  wait(0.2)
end
```

Try a fight with `spar` first, see `bellward:sparring`.
