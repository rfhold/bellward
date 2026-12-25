# Mistakes

Each block here is wrong. Below it stands what helps.

```lua fails: without a `wait`
while true do
  local foe = nearest("foe")
end
```
A loop without `wait`. Put `wait(0.1)` at its end.

```lua fails: `foe` is nil here
local foe = nearest("foe", 1)
print(foe.at)
```
`nearest` and `person` return nil when nobody fits. Write `if foe then ... end`.

```lua fails: needs a function as its last value
every(5, say("hello"))
```
This speaks at once and gives `every` nothing to do. Write `every(5, function() say("hello") end)`.

```lua fails: More than 64 handlers
while true do
  on("hurt", function() roll_away(nearest("foe")) end)
  wait(0.1)
end
```
Handlers belong to the top, once.

```lua fails: The second value of cast is the target
cast("bolt", { runes = 2 })
```
Write `cast("bolt", foe, { runes = 2 })`.

```lua fails: Use `foe.at`, not `foe`
local foe = nearest("foe")
local goal = foe + place(1, 0)
```
Only places can be added.

```lua fails: The condition of `when` cannot wait
when(function() return cast("bolt", nearest("foe")) end, print)
wait(5)
```
A condition only looks. Act in the second function.

```lua fails: cannot be changed
me.health = 100
```
Senses only show. Keep your own values in `state` or in local variables.

## Mistakes without an error
- **A long handler.** While a handler waits, the main loop stands still.
- **Not looking at the answer.** `cast` does not fail loudly. `print(cast("bolt", foe))` shows the reason.
- **Asking too often.** `ask` wakes you. Use it for what only you can decide.
- **Persons or places as keys of a table.** `pairs` then has no fixed order. Use `foe.name`.
- **Persons or functions in `state`.** They cannot be kept, and you get a report. Keep `foe.name` and use `person(name)`. A place is kept, but without `+`, `-` and `*`: use `place(p.x, p.y)` again.
