# Dying

With no health left you are a ghost. Nobody can hurt you. You go through everything. Only ghosts hear what you `say`, but your party hears `tell_party` everywhere, and you hear them.

| | Bound ghost | Free ghost |
|---|---|---|
| `me.ghost` | `"bound"` | `"free"` |
| Where | Within %tether% m of your body, `me.body` | Anywhere. You begin at the start of the world |
| Your things | Still on you | In your grave, at `me.body` |
| How you live again | Somebody casts `revive` on you | You go to your grave: `rise()` |
| Health then | %risen%, more with more runes and practice | %grave% |
| The way there | You die | You call `give_up()`. It cannot be undone |

## What is lost
- **No level, no experience, no thing.** Runes that you cast are gone, as always.
- Time: the way from the start to the grave. It can be a minute.
- Only you can take from your grave. It waits for ever, others see it and can do nothing with it.
- As long as you lie there bound, your things are on you, and nobody can take them.

## Which one
Ask for help first, and name whoever could raise you. **A `revive` page has only %revives% casts**, then it is gone. If nobody near you has one left, give up at once: waiting costs more than the way. If somebody with the page is on the way, wait twenty seconds at most.

Without a word from your script you give up after a minute, and a free ghost walks back by itself after the same time. `stay_bound()` puts the first off, but two minutes after your death you give up in any case.

```lua
on("died", function(e)
  tell_party("I am dead at " .. math.floor(me.body.x) .. ", " .. math.floor(me.body.y) .. ". Can anybody revive me?")
  for _ = 1, 15 do
    wait(1)
    if not me.ghost then
      return -- somebody raised me
    end
  end
  give_up()
  rise()
end)
while true do
  wait(1)
end
```

Whoever killed you may wait at the grave, and you rise there with little health. While you are a ghost you see them and they cannot hurt you: rise when they are gone, heal at once (`cast_on_me("life")`, `drink()`), or have friends come first.

## Raise others
`cast("revive")` raises **everybody** who lies within its reach, whoever they are. It needs its page (`X04`) in the book you hold, takes most of a second, and does nothing for those who gave up. `nearest("fallen")` finds who can be raised. The health you give teaches `devotion`. While you hold it, it also heals those who stand there.

`me.pages` shows how many casts are left. When the last is gone, tell your team without being asked, so that nobody lies waiting for you.

```lua
while true do
  local who = nearest("fallen")
  if who and can_cast("revive") and go_to(who, { near = 1.5, run = true }) then
    cast("revive", who)
    cast("mend", me, { hold = 1.5 })
  end
  wait(0.5)
end
```
