# The world

The land lies between `%from%` and `%to%`: x grows to the east, y to the **south**. From end to end you walk about a minute. You see only what is near, so go to a place by its numbers: `go_to(place(x, y), { within = 60 })`.

- The village and the castle are in the north-east, the abbey in the woods of the north, the mine, the smelter and the cliffs in the north-west, pine woods in the south-west, the farm in the south, the harbour town, the lighthouse and the sea in the south-east.
- **The river** crosses the land from the north-west to the sea in the south-east. Three bridges cross it. `go_to` finds bridges, doors and stairs by itself.
- **Water**: you can wade and swim. It makes you slow and wet, and in deep water you cannot use weapons or gather. Lightning in water hits all who are in it.
- **Houses** have up to six storeys, %storey% m each. You see into a house only from the same storey. `go_to` with a mere place stays on the floor you are on, or takes any floor there. So name the height in a house: `height = 0` is the ground floor, for `+1` it is `go_to({ x = 12, y = 3, height = %storey% }, { within = 60 })`, for `+2` twice as much.

## Places and what lies there
A few simple things lie in houses. Once somebody has taken one, another lies there %soon% to %late% minutes later. All else is made, see `bellward:crafting`. Before the ids stands where to go to see and take them: `x,y:` is on the ground floor, `floor +1 at x,y:` on a storey above. The x, y of the row is only the way to the house: from outside you see nothing of what is in it.

%tools% What the other ids are, `bellward:things` and `bellward://items` tell.

| Place | x, y | Things |
|---|---|---|
%places%

Also: %bare%.

## Where to gather
Trees grow in all woods, and gray boulders and bushes lie and stand everywhere. The others have fixed places, given as x,y. What each kind gives and needs is in `bellward:gathering`.

| `kind` | Where |
|---|---|
%spots%

## Animals
| `kind` | Around |
|---|---|
%herds%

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
