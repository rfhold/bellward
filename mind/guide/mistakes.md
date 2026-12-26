# Mistakes

Each block here is wrong. Below it stands what helps.

```lua fails: without a `wait`
while true do
  local who = nearest("person")
end
```
A loop without `wait`. Put `wait(0.1)` at its end.

```lua fails: `who` is nil here
local who = nearest("person", 1)
print(who.at)
```
`nearest` and `person` return nil when nobody fits. Write `if who then ... end`.

```lua fails: needs a function as its last value
every(5, print("hello"))
```
This prints at once and gives `every` nothing to do. Write `every(5, function() print("hello") end)`.

```lua fails: More than 64 handlers
while true do
  on("hurt", function(e) roll_away(e.by) end)
  wait(0.1)
end
```
Handlers belong to the top, once.

```lua fails: The second value of cast is the target
cast("bolt", { runes = 2 })
```
Write `cast("bolt", who, { runes = 2 })`.

```lua fails: Use `who.at`, not `who`
local who = nearest("person")
local goal = who + place(1, 0)
```
Only places can be added.

```lua fails: The condition of `when` cannot wait
when(function() return cast("bolt", nearest("person")) end, print)
wait(5)
```
A condition only looks. Act in the second function.

```lua fails: cannot be changed
me.health = 100
```
Senses only show. Keep your own values in `state` or in local variables.

## Mistakes without an error
- **Attacking `nearest("person")`.** That is anybody, also whoever you like. Say whom you mean: `nearest("person", 20, function(p) return state.fight[p.name] end)`.
- **Only waiting.** If the script does nothing while nobody is in sight, nobody will come into sight.
- **Standing with the first person you meet.** `if nearest("person") then face(...) else go_to(...) end` never walks again while somebody is near, and the other one waits just the same. Give everything an end: a greeting once, a few seconds together, a place reached.
- **Changing a branch that never runs.** `script.spent` in `look` shows at which lines your script waited. If the branch you want to change is not there, first ask why it is never reached.
- **A long handler.** While a handler waits, the main loop stands still.
- **Not looking at the answer.** `cast` does not fail loudly. `print(cast("bolt", who))` shows the reason.
- **A meeting point in the text of the script.** After a restart of the game the script begins anew, and `local meet = place(28, 86)` leads you back there, also when you have long gone on. Keep where you are heading in `state`.
- **Asking too often.** `ask` wakes you. Use it for what only you can decide.
- **Persons or places as keys of a table.** `pairs` then has no fixed order. Use `who.name`.
- **Persons or functions in `state`.** They cannot be kept, and you get a report. Keep `who.name` and use `person(name)`. A place is kept, but without `+`, `-` and `*`: use `place(p.x, p.y)` again.
