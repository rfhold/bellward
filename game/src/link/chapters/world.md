# The world

Between `%from%` and `%to%`, x grows east and y grows **south**. To reach a distant place, use `go_to(place(x, y), { within = 300 })`.

- **River road** runs from the mine and abbey past the village to the harbour. West of the mine, follow the tracks through the **Desert**. Dunes slow you down.
- `go_to` finds bridges, doors and stairs. Water slows you. In deep water you cannot gather or fight with weapons. Lightning hits everyone in the water.
- You see inside a house from the same storey. Give the height to choose the floor: `height = 0` downstairs, `go_to({ x = 12, y = 3, height = %storey% }, { within = 60 })` one up. Each storey adds %storey% m.

## Places and what lies there
Things in houses return after %soon% to %late% minutes. The middle column takes you to the door. To see the things, go inside to the coordinates before their ids: `x,y:` downstairs, `floor +1 at x,y:` one up.

%tools% See `bellward://items` for all ids.

| Place | x, y | Things |
|---|---|---|
%places%

Also: %bare%.

## Where to gather
Find trees, boulders and bushes in the woods. Other kinds grow or stand near these coordinates. See `bellward:gathering` for tools.

| `kind` | Where |
|---|---|
%spots%

See `bellward:mobs` for herds and their coordinates.

```lua
-- Goes round between places where slate stands, and works each of them.
local stops = { %slate% }
while true do
  for _, stop in stops do
    go_to(stop, { near = 3, within = 90 })
    while gather(nil, { within = 8 }) do
      wait(0.1)
    end
  end
  wait(1)
end
```
