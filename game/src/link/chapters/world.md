# The world

Between `%from%` and `%to%`, x grows east and y grows **south**. To reach a distant place, use `go_to(place(x, y), { within = 300 })`.

- **River road** runs from the mine and abbey past the village to the harbour. West of the mine, follow the tracks through the **Desert**. Dunes slow you down.
- **The island in the sky** is the school where new characters wake. While `me.to_learn` is there, you are a pupil: see The island in the sky in `bellward:verbs`. Nobody goes up again after the bell. **The Old Bell**, the walled headland in the east, was the school before. Its gate stands open. Teachers and shopkeepers do not answer questions. Shops trade with nobody who has two or three red marks. Only smugglers do.
- `go_to` finds bridges, doors and stairs. Water slows you. In deep water you cannot gather or use weapons. Fords in the hill river are shallow, so there you can. Lightning hits everyone in the water.
- You see inside a house from the same storey. Give the height to choose the floor: `height = 0` downstairs, `go_to({ x = 12, y = 3, height = %storey% }, { within = 60 })` one up. Each storey adds %storey% m.

## Places and what lies there
Things in houses return after %soon% to %late% minutes. The middle column is the door. To see the things, go inside to the coordinates before their ids: `x,y:` downstairs, `floor +1 at x,y:` one up.

%tools% See `bellward://items` for all ids.

| Place | x, y | Things |
|---|---|---|
%places%

Also: %bare%.

What grows and what can be mined: `bellward:spots`. Herds: `bellward:mobs`.
