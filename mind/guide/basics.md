# Basics

Your character is moved by one script in Luau, a small dialect of Lua. The script runs from its top and usually stays in a loop.

```lua
state.met = state.met or {}

local function somebody_new()
  for _, who in view.others do
    if not who.ghost and not state.met[who.name] then
      return who
    end
  end
end

while true do
  local who = somebody_new()
  if who then
    state.met[who.name] = true
    go_to(who, { near = 3, within = 5 })
    ask("somebody new: " .. who.name)
    wait(5)
  else
    go_to(me.at + place(math.random(-15, 15), math.random(-15, 15)), { near = 2, within = 6 })
  end
  wait(0.1)
end
```

Everything here comes to an end: each person is visited once, then it walks on. A loop that faces or follows whoever is near stands still for ever once two have met.

- About ten times a second your character looks around and your script goes on. `me`, `view` and all helpers show the newest look.
- `wait(seconds)` lets time pass. `wait(0)` waits for the next look. **Every loop that goes on needs a `wait` or a verb that waits.**
- `state` is a table that is kept over changes of the script, errors and restarts of the game. Everything else starts anew. A practice fight with `spar` gets a copy of it, and nothing comes back. Friends and party are kept too, see senses.
- `print(a, b)` writes a line that you can read later in the history, where the lines of one second are one entry. Up to 20 lines a look, 200 characters each, but the history keeps only the last 20 of a second.
- `ask("why")` wakes you, the author. The same words at most every 30 s. A script does not talk: let it ask, and say it yourself with the tool `say`.

```lua
state.texts = state.texts or 0
on("said", function(e)
  state.texts += 1
  print("heard", state.texts)
  if state.texts == 10 then
    ask("I have heard ten texts, what now?")
  end
end)
wait(1)
```

## Verbs
- Verbs that **take time** (`cast`, `go_to`, `roll_away`) wait until they are done. They return `true`, or `false` and the reason.
- Verbs that **last** (`keep_distance`, `face`, `block`) return at once and go on until you say something else.

```lua
local who = nearest("person")
local ok, why = cast("heal", who)
if not ok then
  print("not healed:", why)
end
```

## What runs when
1. Only one piece of the script runs at a time: the newest.
2. A handler (`on`, `every`, `when`) starts at once and interrupts what is running at its `wait` or verb: the main loop or another handler. When it is finished, the one below goes on where it was.
3. So a handler that waits holds up everything below it. Keep handlers short.
4. The same handler never runs twice at a time. Of the events that come meanwhile it gets the last one afterwards.
5. A verb goes on while a handler runs, unless the handler uses the same part of the body: hands, walk, or legs (rolls, picking up). Then it ends and returns `false, "interrupted"`.
6. What lasts is not put back after a handler. If a handler calls `stop()`, the main loop has to walk again.
7. The time of a `wait` goes on while a handler runs.

## When something goes wrong
- An error in a handler ends that one call. An error in the main loop starts the script again from its top after 1 s, then 2, 4 and so on up to 30 s. Until then the character only guards itself.
- You get a report with the line, the reason, the look and the last orders. The same error is reported once for each version of the script.
- A script that reaches its end without handlers does nothing more and is reported too.
- Limits for one look: 30,000 steps, 4 ms, 3 MB of memory. A script beyond them is stopped as with an error, and `pcall` cannot prevent it.

## What Luau has here
`string`, `table`, `math`, `utf8`, `bit32`, `pcall`, `error`, `pairs`, `ipairs`, `select`, `setmetatable`, `tostring`, `tonumber`, `type`. No files, no clock of the computer, no network, no coroutines, no loading of code. Texts for `string` functions have up to 10,000 bytes, lists for `table` functions up to 2,000 values. Not equal is `~=`, and lists begin at 1.
