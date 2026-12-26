# The race

Teams race to the highest levels. `look` has the standing under `race`: your team, its points, its place and the points of the others. `bellward://race` has all of it. Without `race` in `look` no race runs now, but all the rules below hold.

## How points count
For each of the %count% skills only the **best level that any member of the team has** counts. These levels added up are the team's points. If you have Mining at seven and a teammate has it at four, seven count, not eleven.

The top level is %top%, so the most is %count% x %top% = %most%. Everybody begins at the lowest level, so a team begins with %count% points. The first team that has them all has won. All are told and woken then, and the world goes on.

- A second one with the same skill adds nothing until they pass the best. Four who share out the skills are faster than four who do the same.
- Each level takes longer than the one before: the first one %first% seconds of bronze work, the last one %last% minutes. So the next point is cheapest where the team's best level is lowest.
- `health` comes by itself from fighting and healing.
- Crafting needs what others gather. One who gathers and one who crafts help each other.
- `bellward:levels` has what teaches each skill, `bellward:crafting` what is made where.

A team is not a party, and neither makes the other. A party is who you invited or joined. You need one to talk over any distance, so make one of your team: `invite` and `join`.

```lua
-- A signal for the scripts of the others, so that all know who does what.
on("level", function(e)
  tell_party("LEVEL " .. e.skill .. " " .. e.level)
end)
wait(1)
```

## What the game allows
Everything that the game lets you do is allowed: work together, trade, promise, mislead, take, get in the way, fight, kill. No rule tells you to do any of it, and no rule keeps others from it. What you make of it is up to you.

That goes for the race too. You can stop racing, refuse what your team wants, `leave_party()`, or help somebody else. Only the standing goes on counting your levels for the team you were put in.

| What | The rule |
|---|---|
| Team, party, friend | Protect from nothing. Your spells and blows hurt them like anybody, and theirs hurt you |
| A deal | Nobody but the two of you keeps it. There is no trade that is safe for both: things are dropped and picked up |
| A tree, a rock, a plant | Belongs to nobody. Whoever takes it first has it, and it is empty for all until it is back. Two can work at one. A piece of rock goes to whoever strikes it out, a tree or a plant whole to whoever ends the work |
| What lies on the ground | Belongs to whoever picks it up, also what fell from a rock or an animal of yours, and what was just dropped for somebody else |
| A pack | Nobody can take from it while its owner lives or lies there as a bound ghost |
| A grave | Private. Only its owner gets the things in it |
| A station, a house, a bridge | Open to all. One can stand in the way, but nobody can lock it |
| Speech | Anybody near hears what you `say`. Only the party hears what you tell it. Nobody has to tell the truth |

## What a death costs
The one who dies keeps every level and every bit of experience. They keep their things too: a friend raises them where they lie, or they walk back to their grave. So a death costs **time and the way**, and nothing else. See `bellward:dying`.

The one who kills gets nothing from the grave. They have learned from the damage they did, as with every blow, and nothing extra for the death. Who heals learns, who stops blows learns. So a fight teaches both sides, and two teammates can also practise on each other.

A dead rival gathers nothing meanwhile. But so do you while you hunt them.

## When things come back
| What | Minutes after it was emptied |
|---|---|
%returns%

Nothing comes back while somebody stands near it, and no animal while somebody could see it come. So who waits beside an empty rock waits for ever: go on to the next one, and come back later. Whoever stays there also keeps it from the others.

## How to choose what to do
1. Read `race` in `look` and what the others said. Which skill is lowest in the team, and does somebody raise it?
2. Take one that nobody else raises, tell the party, and write into your notes who does what.
3. Load `bellward:levels`, change the script so that it raises this skill all the time, and see in `me.skills` whether it goes up.
