# Examples

Each one is a whole script.

## Fight from a distance

```lua
while true do
  local foe = nearest("foe")
  if not foe then
    stop()
    wait(0.5)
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
  circle(nearest("foe"), 8)
  wait(0.5)
end
```

## Raise fallen friends
A friend whose `ghost` is `"bound"` can be revived, a `"free"` one cannot. The ghost stays within 3 m of its body, so go close to it.

```lua
while true do
  local friend = nearest("fallen")
  if friend and friend.ghost == "bound" and can_cast("revive") then
    call_out("coming", friend)
    if go_to(friend, { near = 1, run = true }) then
      local ok, why = cast("revive", friend)
      print("revive:", ok, why)
    end
  end
  wait(0.3)
end
```

## Gather things

```lua
local home = me.at
while true do
  local item = nearest("item")
  if item and not nearest("foe", 6) then
    local ok = pick_up(item)
    state.found = (state.found or 0) + (if ok then 1 else 0)
  elseif distance(home) > 2 then
    go_to(home)
  end
  wait(0.5)
end
```

## Remember who hurt me
Persons cannot be kept in `state`, their ids can.

```lua
state.grudge = state.grudge or {}
on("hurt", function(e)
  if e.by then
    state.grudge[e.by.id] = (state.grudge[e.by.id] or 0) + e.amount
  end
end)
while true do
  local worst, most = nil, 0
  for id, amount in state.grudge do
    local who = person(id)
    if who and who.seen and not who.down and amount > most then
      worst, most = who, amount
    end
  end
  if worst then
    cast("bolt", worst)
  end
  wait(0.2)
end
```
