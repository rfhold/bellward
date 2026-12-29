# Where to gather

Trees, boulders and bushes are in the woods, other kinds near these coordinates. See `bellward:gathering` for tools.

| `kind` | Where |
|---|---|
%spots%

```lua
-- Goes round the places with slate and works each.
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
