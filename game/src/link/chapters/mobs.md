# Animals and other mobs

| `kind` | Health | Blows |
|---|---|---|
%animals%

`nearest("animal", 20)` is one of them, `who.kind` says which. They see and hear you: standing still and slow steps let you come closer than running.

- Those that graze run from noise and quick steps. A hurt one that is cornered strikes back.
- Every blow shows itself before it lands. A roll in that moment goes through it, and most of them only reach what is in front.
- Hurting them teaches as a fight does. What a dead one leaves lies there some seconds later.

## Where they live
Each pair gives `x,y`. The count follows in parentheses.

| `kind` | Around |
|---|---|
%herds%

## When they return
Watch for a sign where the next one will appear. To delay it, break the spider's egg sac, block a goblin burrow with a rock, or burn a zombie's grave. You can also take a skeleton's skull, leave a Ward rune on a vampire's coffin, or freeze an imp's vent.

In a cave, watch for new webs or loose stones. They warn you of the Spider Queen or the Troll. Bats gather before Dracula returns. A shadow crosses the land ahead of the Black dragon.

## Hunting
Go slowly, or shoot from `distance` `8`.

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
