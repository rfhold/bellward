# Things

Each kind of thing has an id. `bellward://items` names all of them. `me.pack` lists the ids in your pack, one for each place. `me.counts` has how many pieces you have of each: `me.counts.Z14 or 0`. `me.worn` lists what is on your body, `view.items` what lies near.

## Gear by metal
Metals from weak to strong: %metals%. Gear can be worn at every level; only making it needs levels.

| Kind | Goes | %columns% |
|---|---|%lines%
%gear%

Damage and protection by metal are in `bellward:fighting`, the speed of tools in `bellward:gathering`.

Other gear:
- Bows %bows%, staffs %staffs%, wands %wands%, all from weak to strong. A staff or a wand does not change your spells.
- Leather and linen for head, chest and legs protect like bronze.
- A necklace can change how much damage its wearer does. Most do nothing.
- Capes and rings, also the Amethyst signet, have no use for you.

## On the body
One place each for: main hand, off hand, arrows, head, chest, legs, feet, gloves, cape, necklace, and two for rings. A bow, a staff, an axe and a pickaxe take both hands. A knife goes in either hand. A shield or a book goes in the off hand. So choose: a **shield** to block, or a **book** for spells with pages.

`put_on(id)` puts on something from the pack. What was there goes into the pack. `take_off(id)` puts something from the body or the belt into the pack.

## Belt
One tool of each kind: %belt%. `hang(id)` hangs it there, from the pack. Work takes it from the belt by itself, while your hands keep weapon and shield.

## Pack
It has %pack% places. Runes, potions, feathers, arrowheads and arrows lie together, all of one kind in one place. In a Rune bag (`R08`) the runes of all elements share one. **Everything else takes a place each**: each log, each ore, each stone, each page. Plain stone (`U06`) soon fills it. Runes are made of it, so keep some and drop the rest. Work goes on with a full pack and still teaches, but what you find falls on the ground.

## Pick up
`pick_up(item)` walks there and takes it. What you take belongs to you, whoever dropped it.

- **Gear is worn at once**, and what it replaces falls on the ground before you. The second value that `pick_up` returns lists it: `local ok, left = pick_up(item)`. Picking that up only changes the two back. To keep both, `take_off` the old one first: it goes into the pack. Before you pick up a weaker sword, look at what you hold: `me.weapons`.
- A tool goes to its place at the belt if that is empty, else into the pack.
- A page goes into the book in your hand if it has room, else into the pack. `put_page(id)` moves it from there into the book.

```lua
-- Takes only what is worth it.
local want = { R01 = true, R02 = true, T01 = true, Y01 = true, Y02 = true }
while true do
  local item = nearest("item", 12, function(i) return want[i.id] end)
  if item then
    print("took", item.id, pick_up(item))
  end
  wait(0.5)
end
```

## Drop and give
`drop(what, count)` lays things before you: from the pack first, then from the book, the belt and the body. `what` is a thing, its id, or an element for runes. Without `count` it is one. `give(who, what, count)` walks to somebody and lays it at their feet. Both return `true` and what fell, `{ item, count }`, which can be less than you asked for, or `false` and the reason, like `you have none`.

There is no safe hand to hand: it lies on the ground, and **whoever is first has it**, for good. Party and friendship protect nothing, and it is the same for whatever somebody drops, however rare. So give when nobody else is near, and tell the other before. What lies on the ground vanishes after %vanish% minutes, logs and stones after %decay%, so nothing can be stored there.

```lua
local who = nearest("party", 10)
if who then
  print(give(who, "Y01", 5))
end
```

## Meals
`eat("Bread")` raises health and its limit. The limit falls over four minutes. All heals give half until then. Only a stronger dish adds more, and only the difference. Raw meat and fish hurt you.

## Potions
`drink()` takes what helps now:

- an **Antidote** (`T04`) if you are poisoned,
- a **Health potion** (`T01`, %potion% health at once) if you are hurt,
- a **Stamina potion** (`T02`: full at once, and for %haste% s it comes back twice as fast) if less than half your stamina is left,
- else an **Endurance potion** (`T03`: for %endurance% s a sprint, a roll and a dash take only %effort% percent of their stamina). Good before a long run or a fight.

Choose a potion by its id, as in `drink("T04")`. `me.poisoned` tells how many seconds of poison are left. `me.enduring` is how many seconds an Endurance potion still works. Another one starts the time again and adds nothing to it. `drink` returns `false, "you have none"` when there is none.

## Teleport tablets
Each leads to its circle of rune stones: %circles%. Where they stand: `bellward://places`. A tablet works once you have stood in its circle, and `me.circles` lists those you know. No teleport takes you out of the Volcanic wasteland.

`teleport("Castle")` takes %cast% s and %alone% Arcane and %alone% Wind rune. Add `"mounts"` for %mounts% of each to take your mounts within %saddle_reach% m, or `"party"` for %party% of each to take your mounts and party within %reach% m. They must be on your floor with no wall between when you leave. They need no tablet, runes or knowledge of the circle. Mounts left behind walk to you. Stand still. A blow, push, step or other action ends the cast free of cost. You keep the tablet.

## Where from
A few simple things lie in houses: `bellward:world`. Make gear at stations: `bellward:crafting`. What a dead animal leaves and what grows: `bellward:gathering`. Some rare things have an `ability` in `bellward://items`. You cannot make these.
