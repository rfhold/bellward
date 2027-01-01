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
| `beam orb bolt lance strike`, arrows, sword, staff, wand, axe, pickaxe, the blows of animals | knife, `fire breath ice chain nova burst inferno push gust` |

- `danger(seconds)` is a spell in the air that will reach you. Roll to the **side** when `danger(0.3)` finds one.
- Against rings (`nova burst frost gust`) get out of their reach. Against `inferno` go to the side while it is gathered: `who.doing.action` is `"inferno"`.
- **`strike` marks its place first.** `cast_at_me` tells you at the press, and the bolt falls %warning% s later on that same place, whoever stands there then. Roll or run out of the mark at once. It is set where you would be if you went on straight, so do not simply run on. A `dome`, or a `guard` held toward the caster, stops it too. Stay out of water. Its caster can neither cast, hit nor guard for %strike% s after the press: answer then.

```lua
-- Rolls through shots, and leaves the mark of a strike.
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
  if me.can_roll then
    roll_away(e.by)
  elseif can_cast("guard") and me.stamina > 40 then
    cast("guard", e.by, { hold = 1.5 })
  else
    walk(place(math.random() - 0.5, math.random() - 0.5), { run = true })
    wait(0.5)
    stop()
  end
end)
while true do
  wait(1)
end
```

## A whole fight
Uses `nova` and `burst` close, as nobody rolls through them, and `bolt` further off. `strike` from the Strike page is only for who cannot leave its mark: anybody else rolls out of it, and you stand there with bound hands. When it is hurt it heals itself first. It fights `sparring()` and whoever hits it, but nobody of the party.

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
-- Who cannot leave the mark of a strike: frozen, slowed, or bound to a spell.
local bound = { inferno = true, shield = true, revive = true, strike = true }
local function held(p)
  return p.frozen or p.chilled or (p.doing ~= nil and bound[p.doing.action] == true)
end
while true do
  local who = nearest("person", 20, foe)
  if not who then
    stop()
    wait(0.3)
  else
    local far = distance(who)
    if me.health < 75 and (me.own_rest or 0) <= 0 then
      cast_on_me("life")
    elseif far < 3.6 and can_cast("nova") and safe("nova") then
      cast("nova")
    elseif far < 3.6 and can_cast("burst") and safe("burst") then
      cast("burst")
    elseif far < 9 and held(who) and can_cast("strike") and safe("strike", who) then
      cast("strike", who)
    elseif far < 1.8 and me.weapons.main ~= "punch" then
      strike(who)
    elseif far > 3.6 and can_cast("bolt") and safe("bolt", who) then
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

Animals: see `bellward:mobs`. Try a fight with `spar` first, see `bellward:sparring`.
