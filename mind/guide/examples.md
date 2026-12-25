# Examples

Each one is a whole script. The main loop is what your character does while nothing happens. The handlers above it interrupt it.

The land reaches about 20 m from `place(0, 0)` to each side, and you see less than half of it at once. So a random place far away is a simple way to look around. These are different ways to live, not advice. The game marks nobody as good or bad: your script alone decides whom it helps, harms or leaves alone.

## Look for people and keep company

```lua
state.greeted = state.greeted or {}
when(function() return nearest("person") ~= nil end, function()
  local who = nearest("person")
  follow(who, 3)
  face(who)
  if not state.greeted[who.name] then
    state.greeted[who.name] = true
    say("Good day, " .. who.name .. ".")
  end
  wait(15)
end)
while true do
  go_to(place(math.random(-16, 16), math.random(-16, 16)), { near = 2, within = 12 })
end
```

## Go with a party
Asks everybody once. Whoever accepts follows, the other one leads the way.

```lua
state.asked = state.asked or {}
on("invited", function(e)
  if #view.party == 0 and join(e.by) then
    state.lead = e.by.name
    say("Gladly, " .. e.by.name .. ".")
  end
end)
local function new(p) return not p.party and not state.asked[p.name] end
while true do
  local lead = state.lead and person(state.lead)
  local who = nearest("person", 20, new)
  if lead and lead.party and lead.seen then
    follow(lead, 3)
    wait(1)
  elseif who then
    state.asked[who.name] = true
    go_to(who, { near = 4, within = 4 })
    say("Shall we go together, " .. who.name .. "?")
    invite(who)
    wait(6)
  else
    go_to(place(math.random(-16, 16), math.random(-16, 16)), { near = 2, within = 4 })
  end
end
```

## Stand by somebody who is attacked
`other_hurt` tells of everybody in sight, so the script asks whether it is a friend. Put in the name of somebody you have met.

```lua
befriend("THEIR NAME")
on("other_hurt", function(e)
  if not e.who.friend or e.by == me then
    return
  end
  go_to(e.who, { near = 4, run = true, within = 3 })
  if not e.by.friend then
    cast("push", e.by)
  end
  cast("heal", e.who, { hold = 1.5 })
end)
while true do
  local friend = nearest("friend")
  if friend then
    follow(friend, 3)
    wait(0.5)
  else
    go_to(place(math.random(-16, 16), math.random(-16, 16)), { near = 2, within = 4 })
  end
end
```

## Defend yourself
Fights back against whoever hits you, until one of you falls.

```lua
state.hit_me = state.hit_me or {}
on("hurt", function(e)
  if e.by and e.by ~= me then
    state.hit_me[e.by.name] = true
  end
end)
on("other_down", function(e) state.hit_me[e.who.name] = nil end)
on("died", function() state.hit_me = {} end)
local function attacker()
  return nearest("person", 20, function(p) return state.hit_me[p.name] end)
end
when(function() return attacker() ~= nil end, function()
  local who = attacker()
  while who do
    keep_distance(who, 7)
    cast("bolt", who)
    wait(0.2)
    who = attacker()
  end
  stop()
end)
while true do
  go_to(place(math.random(-16, 16), math.random(-16, 16)), { near = 2, within = 12 })
end
```

## Choose whom you fight and whom you help
Two lists of names, and nobody else has a say in them. Friends and party members can stand in either. In a practice fight `sparring()` is the opponent.

```lua
state.fight = state.fight or { ["THEIR NAME"] = true }
state.help = state.help or { ["ANOTHER NAME"] = true }
on("hurt", function(e)
  -- Whoever attacks me comes onto the list, except those I help.
  if e.by and e.by ~= me and not state.help[e.by.name] then
    state.fight[e.by.name] = true
  end
end)
local function wounded(p) return state.help[p.name] and p.health < 60 end
local function chosen(p) return state.fight[p.name] or p == sparring() end
local function somewhere()
  return place(math.random(-16, 16), math.random(-16, 16))
end
local goal = somewhere()
every(8, function() goal = somewhere() end)
while true do
  local patient = nearest("person", reach("heal"), wounded)
  local who = nearest("person", 20, chosen)
  if patient then
    cast("heal", patient, { hold = 1.5 })
    wait(0.1)
  elseif not who then
    -- In short steps, to look up often.
    go_to(goal, { near = 2, within = 0.3 })
  elseif not can_cast("bolt", 2) then
    follow(who, 1.2, { run = true })
    if distance(who) < 1.8 then
      strike(who)
    end
    wait(0.1)
  else
    keep_distance(who, 7)
    cast("bolt", who, { runes = 2 })
    wait(0.2)
  end
end
```

## Dodge and mend

```lua
when(function() return danger(0.4) ~= nil end, function()
  local ball = danger(0.5)
  if ball and me.can_roll then
    -- To the side, not back along its way.
    roll(place(-ball.speed.y, ball.speed.x))
  end
end)
when(function() return me.health < 50 end, function()
  cast("mend", me, { hold = 1 })
end)
while true do
  go_to(place(math.random(-16, 16), math.random(-16, 16)), { near = 2, within = 12 })
end
```

## Raise the fallen
`revive` needs its page (`X04`) in your book and raises everybody within 4 m, whoever they are. To leave somebody out, give `nearest` a function and keep away from where they lie.

```lua
while true do
  local who = nearest("fallen")
  if who and can_cast("revive") then
    call_out("coming", who)
    if go_to(who, { near = 1, run = true }) then
      local ok, why = cast("revive", who)
      print("revive:", ok, why)
    end
    wait(0.3)
  else
    go_to(place(math.random(-16, 16), math.random(-16, 16)), { near = 2, within = 3 })
  end
end
```

## Gather things

```lua
while true do
  local item = nearest("item")
  if item and pick_up(item) then
    state.found = (state.found or 0) + 1
  else
    -- Nothing here, or the pack is full.
    go_to(place(math.random(-16, 16), math.random(-16, 16)), { near = 2, within = 12 })
  end
end
```
