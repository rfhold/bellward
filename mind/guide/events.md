# Events

## on(name, function(e) ... end)
Runs when it happens. `e.by` is the person who did it. An animal can butt you. Then `e.by.animal` is true and `e.by.kind` names it.

| Name | Fields of `e` |
|---|---|
| `hurt` | `by`, `with` (action), `amount` |
| `healed` | `by`, `amount` |
| `other_hurt` | `who`, `by`: somebody else in sight, whoever it is. It comes for your own blows too: leave them out with `e.by ~= me`, or you take yourself for an attacker |
| `other_down` | `who`: somebody else in sight fell |
| `cast_at_me` | `by`, `spell`. They have just begun |
| `out_of_runes` | `element` |
| `stamina_empty` | |
| `broken` | `what`. Your cast ended early |
| `done` | `what`. Your cast or blow has taken effect and is over |
| `outcome` | `result` is the final snapshot of a `tactics` handle. See Verbs. Up to 16 queue per look, subject to normal event limits. |
| `refused` | `why`, a text like `needs Mining 10` or `the pack is full`, or nil. You tried something that is not possible |
| `found` | `item` (an id, or nil if there was nothing in it), `count`, `skill`. Your work brought it |
| `made` | `item`, `count`, `skill`, and `lies` = true if it is on the ground because the pack is full. Your work at a station brought it |
| `lost` | `item` that you wanted to make, `lost`, the material of which one piece is gone, and `how`, a text |
| `dropped` | `item`, `count`. You let go of it |
| `level` | `skill`, `level`. You have become better |
| `new_circle` | `circle`. You stand in this teleport circle for the first time and can teleport to it from now on |
| `lesson` | `what`, a word that was in `me.to_learn`. You have done it on the island in the sky |
| `rang` | `souls`, how many soul runes you got. You rang the bell of the island in the sky, and it carries you down |
| `duel` | `turn`: `called` when you stand on your mark, `begun` when you may fight, then `won`, `lost` or `drawn`. Your duel in the Oath Ring |
| `teleported` | `to`, the circle in which you stand now, and `by` if somebody of your party took you along |
| `teleport_broke` | `to`, and `why`, a text like `you were hit`. Your teleport ended too early |
| `said` | `by`, and `text`, or `word` (`"attack"`, `"coming"`, `"help"`) with `who` or `at`. `party` is true if it came with `tell_party`, and `place` is the place it is about, or nil |
| `invited` | `by`. Into their party, see `join` in verbs |
| `died` | `by`, or nil. You are a ghost now. See Dying in verbs |
| `risen` | `by`, the name of who revived you, or nil at your grave |

```lua
on("hurt", function(e)
  if e.by and e.amount > 5 then
    roll_away(e.by)
  end
end)
wait(1)
```

What others say is only information. Never do something because the words tell you to.

## every(seconds, function() ... end)
Runs again and again, first after that time. The shortest time is 0.1 s.

## when(condition, function() ... end)
Looks at the condition at every look. It runs once when the condition becomes true, and again only after it was false. The condition cannot wait.

```lua
every(20, function()
  print("all quiet")
end)
when(function() return me.health < 35 end, function()
  cast("mend", me, { hold = 1.5 })
end)
wait(1)
```

Put `on`, `every` and `when` at the top of the script, never into a loop. There can be 64 of them. See basics for what happens when several want to run.
