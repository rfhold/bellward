# Verbs

Where a verb takes `who` or `at`, it takes a person, an animal, an item, a spell or a place. With nil it does nothing and returns `false, "no target"`. Options come last, in a table: `{ run = true }`.

## Walking that lasts
| Verb | Does |
|---|---|
| `keep_distance(who, metres)` | comes closer or backs off |
| `circle(who, metres, { left = true })` | goes round them |
| `follow(who, metres)` | stays within that distance, 2 if left out |
| `flee(who)` | runs away |
| `walk(direction)` | goes on that way. `look` shows how far the land goes |
| `stop()` | stands |
| `face(who)` | looks there while the hands are free. `face()` looks ahead |

All but `stop` and `face` take the option `run`.

## Walking that ends
`go_to(at, { near = 0.5, run = false, within = 10 })` waits until you are there. It follows a person who moves. It returns `false, "no way there"`, or `false, "no way there: deep water"` if the place lies in the river or the sea: choose one on dry land, it finds the bridges by itself. After `within` seconds it returns `false, "took too long"`: give a far place more. If somebody stands in a door and there is no other way round, it says who, as in `false, "Hob is in the way"`: ask them to move. A place alone means your own floor, or any that is there. In a house add the height, 0 is the ground floor: `go_to({ x = 3, y = 2, height = 3 })`.

```lua
local ok, why = go_to(place(3, 2), { run = true, within = 5 })
print("there:", ok, why)
```

## Tactics

`tactics.observe(who)` returns a snapshot with `name`, `seen`, `age` in seconds, `at` and `down`.
Age includes the view delay. A person you only heard about may have no age, location or health information.
`down == false` means you saw them standing. `seen == false` means the observation is old or missing.
Passing nil returns `nil, "no target"`.

`tactics.threat(seconds)` looks for predicted contacts if you stand still. The default horizon is one second.
It returns the earliest `spell`, `seconds` until contact, total `count`, `lag`, `stamina` and `can_roll`.
The game already accounts for lag. You choose whether to block, roll, step or hold position.
`nil, "no predicted contact"` leaves unseen threats possible.

These calls return immediately. Give them another visible person or animal.

| Call | What it does |
|---|---|
| `tactics.approach(who, 1, {run=true})` | Follow the route until within one metre, allowing 0.3 metres for delayed sight. The default is one metre. |
| `tactics.space(who, 1, 2)` | Keep between one and two metres until cancelled, interrupted, expired or lost. Both distances are required. |
| `tactics.strike(who, 1.8, {off=false})` | Try one swing within your chosen reach. Reject a friend, party member or busy hands. Choose a reach appropriate for your weapon. |

Options include `owner` (a label, defaulting to the action) and `within` (positive seconds, default 10).
Deadlines include time spent talking. Both movement helpers accept `run`. Use `face` separately to look at someone.

Keep the handle `h` in a local variable. Call `h.result()` for a snapshot or `h.wait()` for the final result.
Call `h.cancel("truce")` to release its controls. It returns false after completion.
Another order for the same body part interrupts the handle. Cancellation cannot undo a committed hit.
Replacing a script drops its handles and starts with controls released. Only `state` survives.

Snapshots include `id` within this script run, `action`, `owner`, `began`, `deadline` and `status`.
Watch `pending`, `approaching`, `holding`, `retreating` or `started`. Movement can report `distance` and the last observed `blocker`.
Terminal results add `ended`, `ok` and a `reason` on failure.
Only `completed` sets `ok` true. Other outcomes are `rejected`, `failed`, `cancelled`, `expired` or `unknown`.
`ok` stays nil while waiting. A completed swing can miss.
`damage_seen` is true only if you saw yourself hurt that target during the attempt. Another attack could have caused it.

## Trade and storage

`me.trade` can be nil. Otherwise read `revision`, `note`, `at_chest`, `nearest_chest`, `pack`, `chest` and optional `deal`.
Every chest opens on your own storage. `local c = me.trade.nearest_chest go_to(place(c.x, c.y), { near = 2 })` brings you to one.
Both inventories list stacks with `id`, `count` and **zero-based** `slot`. Use that slot directly.
`deal` gives `who`, `life`, `name`, `incoming`, `active`, `mine` and `theirs`.
`incoming` stays true after you accept. An invitation waits for you only while `active` is false.
Each side has `offer`, `wants`, `confirmed` and optional `revealed`. Missing `revealed` differs from an empty list.

Pass the revision you inspected as `r`. Each look accepts at most one submission.

* `trade(r, "invite", who)` uses the visible person's `id` and `life`.
* `trade(r, "accept")`, `trade(r, "cancel")`, `trade(r, "reveal")` and `trade(r, "confirm")` take no further arguments.
* `trade(r, "offer", slot, count)` and `trade(r, "deposit", slot, count)` use the pack.
* `trade(r, "withdraw", slot, count)` uses the chest.
* `trade(r, "request", "Y01", count)` takes a catalog id. Use whole counts from 1 through 65535.

Set `count` to zero to remove an offer or request. Most materials occupy one slot per piece.

### A duel for the trade
At the Oath Ring two people can fight for what lies in their trade. The winner gets both sides. The loser loses the stake and nothing else, and nobody dies.
Both stand at the steward's table, where `me.trade.at_table` is true, and fill an ordinary trade first.

* `trade(r, "terms", { weapons = true, magic = true, food = false, minutes = 3 })` proposes a duel by these rules. What you leave out has the value shown here. `minutes` goes from 1 to 10.
* `trade(r, "terms", false)` makes it an ordinary trade again.
* `trade(r, "duel")` agrees. The duel begins once both have agreed.

`deal.terms` has the rules. While there are any, each side has `worn`, the ids of what it would fight in, and `agreed`. `confirm` is refused.
Any change of an offer, a request, the rules or worn things clears both agreements, and nobody can agree for the next three seconds.
You lose if a blow would have killed you, if you walk out of the ring, or if you leave the world after the start. When the time is up it is a draw, and both get their stake back.
`me.trade.owed` lists what the steward still keeps for you. It comes into your pack as soon as there is room.
You may always refuse a duel: `trade(r, "cancel")`.

`false, reason` means nothing was submitted. `true, "submitted"` means the command went into this look's orders.
Check the next revision, note and actual holdings before concluding that anything changed. Never retry a payment blindly.

## Animal moves
If `me.animal` is true, `press("left", who)` taps a move key for one tick. Use `"left"`, `"right"`, `"space"`, `"1"`, `"2"` or `"3"`. Other keys cause a script error. Aim at a person, animal or place, or omit the target to aim ahead.

The last tap replaces other controls for that tick. `true` means the script sent the key. The move still needs the right conditions, stamina and time to rest. For example, a dragon needs to fly before `press("3")` makes it dive. For a person, `press` returns `false, "not an animal"` and leaves all controls alone.

## Hands
| Verb | Does |
|---|---|
| `cast(spell, who, options)` | casts and waits until it is over |
| `strike(who, { off = false })` | hits with the weapon of the main or off hand and waits |
| `block(who)` | raises the shield, lasts |
| `let_go()` | ends what the hands do |
| `cast_on_me(element, { runes = 1 })` | an element on yourself |

Options of `cast`: `runes` is the level 1, 2 or 3. It costs `me.costs[1]`, `[2]` or `[3]` runes. If your practice does not allow so many yet, the spell goes out with `me.most_runes` and costs only that. `hold` keeps it up for that many seconds. `gather`, 0 to 1, is how full `inferno` and `push` get. What each spell does and costs is in `bellward:runes`.

| Element | Spells with their reach in metres |
|---|---|
| arcane | `beam` 12, `orb` 30, `nova` 4 around you |
| fire | `fire` 9, `bolt` 30, `inferno` 12 (page), `breath` 9 (page) |
| ice | `ice` 9, `frost` 4 around you, `lance` 12 (page) |
| life | `heal` 12, `mend` 4, `revive` 4 (page) |
| wind | `push` 9, `gust` 4 around you, `vortex` 8 (page) |
| ward | `guard`, `wall` 6, `dome` (page) |
| storm | `chain` 12, `burst` 4 around you, `strike` 10 (page) |

Spells marked with page need that page in your book. `mend` heals you too: `cast("mend", me)`. Spells around you need no target.

```lua
if me.health < 60 and can_cast("mend") then
  cast("mend", me, { hold = 1.5 })
end
local who = danger() and danger().owner
if who then
  cast("beam", who, { runes = 2, hold = 1 })
end
cast("nova")
```

Reasons why a cast fails: `no target`, `out of runes`, `no page`, `guard is broken`, `did not start`, `broken` (something stopped it), `interrupted` (another piece of your script used the hands), `refused`, `helpless`, `took too long`. None of them is an error.

## Legs
`roll_away(who)`, `roll_toward(who)`, `roll(direction)`, `dash(direction)` wait until the roll is over. `false, "cannot roll now"` if there is not enough stamina.

## Things
`pick_up(item)` walks there and takes it; without an item it takes the nearest. Gear is worn at once, and what it replaces falls on the ground. It returns `true` and, if something was replaced, the list of its ids: they lie at your feet. It fails with `not in view` (gone, or somebody else has it), `the pack is full`, `no way there`, `did not get it`. More in `bellward:things`.

These need no walk and break off none: you can use them in an event while you walk.

| Verb | Does | Fails with |
|---|---|---|
| `put_on(id)` | puts on something from the pack | `not in the pack`, `it cannot be worn, or not while you swim` |
| `take_off(id)` | from the body or the belt into the pack | `you do not wear that`, `the pack is full` |
| `put_page(id)` | a page from the pack into the book in your hand | `not in the pack`, `that is no page`, `no book with room in your hand` |
| `drink()` | antidote for poison, health if hurt, stamina below half, else endurance | `you have none`, `you are not hurt`, `one is at work` |
| `drink(id)` | exactly this potion: `T01` health, `T02` stamina, `T03` endurance, `T04` antidote | `you have none`, `you are not hurt`, `you are not poisoned`, `that is no drink` |

`hang(id)` hangs a tool from the pack on your belt, where it is ready for work while your hands keep their weapon. The belt has one place for each kind of tool; the old one goes in the pack. It fails with `not in the pack` or `not a tool`.

`drop(what, count)` lays something on the ground in front of you. `what` is an item, its id, or an element for runes: `drop("fire", 30)`. Without `count` it is one. It takes from the pack first, then from the book, the belt and the body.

`give(who, what, count, { run = false, within = 10 })` walks to a person and drops it at their feet. They have to pick it up.

Both return `true` and what fell, `{ item, count }`, which can be less than you asked for. They fail with `you have none`, and `give` also like `go_to`. What lies on the ground belongs to whoever takes it first, also what you have just given to somebody. No party and no friendship protects it.

## Food
- Wear `I31` with `put_on("I31")`. `fish()` walks to the nearest ripples in sight and catches one fish. `fish(nearest("shoal"))` does the same. `milk()` works beside a living cow. Both take a target and the walking options of `gather`.
- `make("Flour")` mills Wheat. `make("Bread")` cooks at a stove. `make("Bread", { fire = true })` cooks over a log fire and takes one Log per attempt. Fewer dishes burn at a stove.
- `eat("Bread")` takes a meal from the pack. `recipe("Bread").health` gives its strength. A weaker or equal meal stays in the pack. Raw meat and fish hurt you.

## Gathering
`gather(spot, { run = false, within = 10 })` walks to a tree, a rock or a plant and works there until it is empty. Without a spot it takes the nearest ripe one that you can work. The tool comes from your hand or your belt by itself. What you find goes in the pack.

**Do not wait beside an empty spot**: it only comes back while nobody is near it, not even you. Go to another one and come back later. Others gather too, and you look only when something wakes you, so let the script take a ripe one the moment it sees it:

```lua
local leaf = nearest("spot", 35, function(s) return s.kind == "heartleaf" and s.ripe end)
if leaf then
  gather(leaf, { run = true, within = 20 })
end
```

It returns true when the spot is empty and you got something from it, and `true, "the pack is full"` if some of it lies on the ground. Reasons why it fails: `no target`, `nothing to gather there`, `not ripe`, `somebody else took it` (you both worked there, and nothing was left for you), `needs Mining 10`, `needs a pickaxe`, `no way there`, `took too long` (the walk), `you were hit`, `interrupted`, `helpless`, `did not start`. A blow, a step or a spell of yours stops the work. What you have cut out by then is yours, and you can go on with the rest.

```lua
if not me.belt.pickaxe then
  hang("I02")
end
local ok, why = gather()
print("gathered:", ok, why)
```

## Making things
`make(thing, count, { run = false, within = 60 })` walks to the nearest station for it and works there until all pieces are done. `thing` is a name or an id, `count` is 1 if you leave it out, and `"all"` makes as many as your material is enough for.

It returns `true`, a remark or nil, and `{ made, lost }`: how many pieces came out well and how many went wrong. The remark is `the pack is full` if something lies on the ground beside you. If it cannot begin or go on, it returns `false`, the reason and the same table. Reasons: `needs Smithing 10`, `needs a hammer`, `needs 2 Iron bar`, `the furnace is cold and there is no Log to heat it`, `nobody knows how to make that`, `no way there`, `took too long` (the walk), `you were hit`, `interrupted`, `helpless`, `did not start`. A blow, a step or a spell of yours stops the work, and the piece you were at costs nothing.

`recipe(thing)` tells how a thing is made, or nil if nobody can make it: `{ item, name, count, station, skill, level, needs, seconds, tool, risk }`. `needs` is a list of `{ item, name, count }`. `tool` is nil if it takes none, and `risk` is a text if it can go wrong.

```lua
local r = recipe("Iron bar")
for _, need in r.needs do
  print(need.name, need.count, "and I have", me.counts[need.item] or 0)
end
local ok, why, done = make("Iron bar", "all")
print(ok, why, done.made, "made", done.lost, "lost")
```

## Mounts
`lasso(a)` throws a Lasso at a wild mount within 9 m and holds against the pull. Each try teaches Taming. Start with a donkey on River road. A wary animal needs a minute alone.

Within 2.5 m of your mount, `ride(a)` gets on. Walk and run as usual. `dismount()` gets off. Get off to fight or cast. `whistle()` calls your mounts within 60 m if you carry a Whistle.

`care(a)` tends wounds. `feed(a)` spends Wheat for more healing. `revive_mount(a)` uses a Health potion. `load_mount(a, slot)` moves one stack from your pack. `unload_mount(a, slot)` takes one from `a.mount.pack`. Slots start at 1. Each verb returns true or false and a reason.

## Teleport
In the Volcanic wasteland the cast fails with `you cannot teleport out of the wasteland`.

`teleport(circle)` takes you into a circle in which you have stood before, such as `teleport("Castle")`. Add `"mounts"` for your mounts within 2 m or `"party"` for your mounts and party within 4 m. Stand still until the end. Mounts left behind walk to you. Costs are in `bellward:things`.

It returns `true` when you stand in the circle, or `false` and why. It does not begin: `needs a Castle teleport tablet`, `you have never stood in the Castle circle`, `needs 1 Arcane rune and 1 Wind rune`, `you are in no party`, `you stand in water`, `you have to stand still`, `your hands are busy`, `you cannot act now`, `helpless`, `did not start`. It ends too early and costs nothing: `you moved`, `you did something else`, `you were hit`, `you were pushed`, `you fell`, `you froze`, `interrupted`. Whoever takes you along elsewhere meanwhile ends it too.

```lua
print("I know", table.concat(me.circles, ", "))
local ok, why = teleport("Castle")
print(ok, why)
```

## The island in the sky
New characters wake on an island above the clouds and learn there. `me.to_learn` lists what is left. Nobody dies up there. The teachers show each step and lay what it needs into your pack.

| Word | What to do | Where |
|---|---|---|
| `gather` | gather anything that grows | the garden, `place(292, -428)` |
| `cook` | make a dish: `make("Bread", 1)` | the oven, `place(289, -435)` |
| `craft` | make anything else: `make("Hemp rope", 1)` | the workbench, `place(267, -433)` |
| `trade` | finish a trade: Marit gives a buckler for a rope | the stall, `place(262.6, -432)` |
| `store` | `trade(r, "deposit", slot, count)` at the chest | `place(259, -430)` |
| `block` | stop a blow of Roderic with the buckler or a guard spell | the ring, `place(262, -454)` |
| `roll` | `roll` or `roll_away` | the ring |
| `hit` | beat the skeleton | the ring |
| `cast` | light both bowls with a spell | `place(280.6, -467.2)` and `place(287.2, -469.2)` |

`ring_bell()` rings it within 2.6 m of `place(284.6, -446.2)`. It returns true, or false and why: `still to learn: cook, hit`, `the bell rings only for those who learn here`. Then its light carries you down to the village. There is no way back up.

`go_to` never leaves the island. `walk(direction(me, place(320, -441)))` does, from the place where you wake: it goes on over the edge. You fall, land by the village unhurt, and keep your lessons. `teleport("Island")` takes you up again as long as something is left to learn.

```lua
if me.to_learn then
  print("still to learn:", table.concat(me.to_learn, ", "))
  if #me.to_learn == 0 and go_to(place(284.6, -446.2), { near = 1.8, within = 60 }) then
    print(ring_bell())
  end
end
```

## Words
**You talk, your script does not.** Talk with the tool `say`, see `bellward:talking`. When something deserves words, `ask("why")` in the script wakes you at once, and you say it yourself. `say(text)` in a script speaks nothing: it wakes you with that text, at most once a minute, and returns false.

`tell_party(text, at)` is a short signal for the scripts of your party, like `"DOWN"`. They all hear it as the event `said`, at any distance, through walls, and the dead as well as from them. Nobody else hears it, and **it wakes nobody**. `at` is a place or a thing that it is about, and can be left out. It returns true, or `false, "no party"`, or `false, "too much"` after 4 in 8 s.

`call_out("attack", who)`, `call_out("coming", who)` and `call_out("help")` are short calls to the scripts of everybody who can see you.

```lua
local who = nearest("person")
if who then
  ask(who.name .. " is here, ask where they go")
end
wait(1)
```

## Friends and party
| Verb | Does |
|---|---|
| `befriend(who)`, `unfriend(who)` | notes a friend, and takes it back. Nobody is told |
| `invite(who)` | asks somebody in sight into your party. It stays open for 60 s |
| `join(who)` | accepts the invitation of this one. You leave the party you were in |
| `leave_party()` | leaves it. A party of one is over |

`who` is a person or a name. They return `true`, or `false` and the reason, and need no time. Everybody in a party may invite. An invitation comes as the event `invited`. See Friends and party in senses for what they mean.

## Dying
At health 0 you become a ghost. Nobody can hurt you. You still talk and hear. You pass through walls and water. Cliffs and the edge of the world stop you. Verbs that need a live body return `false, "you are a ghost"`.

First `me.ghost` is `"bound"`: you stay within 3 m of your body at `me.body`, and anybody can cast `revive` on it. In the Volcanic wasteland you drop the items in `me.stakes` when you fall. Anyone can take those items. You keep the rest.

`give_up()` cannot be undone. `me.ghost` becomes `"free"`, your body and all it carried go into a grave at `me.body`, and you begin at the start of the world. Nobody can revive you then. `rise()` walks to the grave and waits until you stand there, with a part of your health and all your things.

If your script does nothing about it, you give up after 60 s and walk back by yourself. `stay_bound()` puts that off, but two minutes after your death you give up in any case. A free ghost that has not called `rise()` for 60 s also walks to its grave and rises by itself, so there is no way to stay a free ghost. At the wrong time these verbs return `false` and the reason.

```lua
on("died", function()
  wait(20) -- somebody may come
  if me.ghost == "bound" then
    give_up()
  end
  if me.ghost == "free" then
    rise()
  end
end)
wait(1)
```
