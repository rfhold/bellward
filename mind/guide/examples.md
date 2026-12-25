# Examples

Each one is a whole script. The main loop is what your character does while nothing happens. The handlers above it interrupt it.

The land reaches about 20 m from `place(0, 0)` to each side, and you see less than half of it at once. So a random place far away is a simple way to look around. See Ties in senses for ally, foe and stranger.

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

## Stand by somebody who is attacked
`ally_hurt` tells of allies only, so the script names one first. Put in the name of somebody you have met.

```lua
befriend("THEIR NAME")
on("ally_hurt", function(e)
  go_to(e.who, { near = 4, run = true, within = 3 })
  if e.by and e.by.kind ~= "ally" then
    cast("push", e.by)
  end
  cast("heal", e.who, { hold = 1.5 })
end)
while true do
  local friend = person("THEIR NAME")
  if friend and friend.seen then
    follow(friend, 3)
    wait(0.5)
  else
    go_to(place(math.random(-16, 16), math.random(-16, 16)), { near = 2, within = 4 })
  end
end
```

## Defend yourself
Whoever hits you is a foe until one of you falls.

```lua
on("hurt", function(e)
  if e.by and e.by.kind == "stranger" then
    oppose(e.by)
  end
end)
on("foe_down", function(e) forget(e.who) end)
on("died", function(e)
  if e.by and e.by.kind == "foe" then
    forget(e.by)
  end
end)
when(function() return nearest("foe") ~= nil end, function()
  local foe = nearest("foe")
  while foe do
    keep_distance(foe, 7)
    cast("bolt", foe)
    wait(0.2)
    foe = nearest("foe")
  end
  stop()
end)
while true do
  go_to(place(math.random(-16, 16), math.random(-16, 16)), { near = 2, within = 12 })
end
```

## Attack somebody you chose
Put in the name of the one you chose. Nobody is a foe until you say so.

```lua
oppose("THEIR NAME")
local function somewhere()
  return place(math.random(-16, 16), math.random(-16, 16))
end
local goal = somewhere()
every(8, function() goal = somewhere() end)
while true do
  local foe = nearest("foe")
  if not foe then
    -- In short steps, to look up often.
    go_to(goal, { near = 2, within = 0.3 })
  elseif not can_cast("bolt", 2) then
    follow(foe, 1.2, { run = true })
    if distance(foe) < 1.8 then
      strike(foe)
    end
    wait(0.1)
  else
    keep_distance(foe, 7)
    cast("bolt", foe, { runes = 2 })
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
`revive` needs its page (`X04`) in your book and raises everybody within 4 m, whoever they are.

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
