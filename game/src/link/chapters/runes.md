# Runes and spells

A spell costs runes of its element. `me.runes` has what you carry. `can_cast(spell, runes)` tells whether you can, and why not. A cast that is broken off before it takes effect costs nothing.

## One, two or three runes
| `runes =` | Costs | Strength | From level | Orb, bolt and lance fly after | `cast_on_me("life")` heals |
|---|---|---|---|---|---|
%powers%

The level is that of `devotion` for life and ward, and of `arcana` for all other elements. Below it the spell goes out with fewer runes: `me.most_runes` has your limit. More runes also make a spell wider. For its runes a small cast gives more, for its time a big one.

A stream (`beam fire breath ice chain heal`) costs its price every %stream% s while you hold it. Rings and shields cost it every %upkeep% s, and a ward costs %one% rune more for each hit it stops.

## Every spell
Reach is in metres. Damage is for one rune.

| Spell | Reach | Damage | What it does |
|---|---|---|---|
%spells%

More runes and practice raise the damage. Your own spells never hurt yourself, but everybody else in the way, friends too.

## Pages and books
Spells with a page need it **in the book in your off hand**: `me.pages` lists them with the casts that are left. Each cast wears the page, and in the end it crumbles.

| Page | Casts |
|---|---|
%pages%

A book holds %books%. The Travel book (`G04`) cannot be held, so it helps no spell. A page that you pick up goes into the held book if there is room, otherwise into the pack, where it is of no use until `put_page(id)` moves it into the held book.

## Aim and hold
```lua
local who = nearest("person", reach("bolt"), function(p) return p == sparring() end)
if who then
  cast("bolt", who, { runes = 2 })              -- leads the target by itself
  cast("beam", who, { hold = 2 })               -- a stream follows whoever it is aimed at
  cast("inferno", who, { gather = 1 })          -- gathered while you stand, needs its page
end
cast("dome", me, { hold = 3 })                  -- needs its page
```
- `beam`, `ice`, `heal`, `bolt` and `orb` take the first body in the way, whoever it is. Trees and walls stop them.
- `nova`, `burst`, `frost`, `gust`, `mend` and `revive` go out around you and need no target.
- A roll, a dash or being thrown over breaks off a cast. So does cold that freezes you.

## Heal, raise, ward
| What | How |
|---|---|
| Heal somebody | `cast("heal", who, { hold = 2 })`, %heal% health a second for one rune. Stay in reach, with nobody between |
| Heal all near, you too | `cast("mend", me, { hold = 2 })`, just as much for each. It heals whoever stands there |
| Heal yourself at once | `cast_on_me("life")`, %own% health for one rune |
| Raise the dead | `cast("revive")` within its reach of the body. They rise with %risen% health, more with more runes. Not after they gave up |
| Stop rays and balls | `cast("guard", who, { hold = 2 })` in front of you while you stand. What it stops costs stamina; with none left it breaks |
| Shut a way | `cast("wall", at)`. Tapped it stands %ward% s, held as long as you pay |
| Protect a group | `cast("dome", me, { hold = 4 })`. Shots from outside stop at it. Who stands inside with you is not stopped |

## What works together
| First | Then | Gives |
|---|---|---|
| Target in water or `wet` | Cold: `ice`, `frost`, `lance` | It freezes and cannot act for a moment |
| Target in water | Lightning: `strike`, `burst` or `chain` that touches the water | %water% damage to **everybody** in that water near it, you too if another one casts |
| Target chilled | `chain` | It jumps further. Chilled bodies are also slow, so everything hits more easily |
| Target far or running | `ice` or `lance`, then `bolt`, `strike` | They cannot get away |
| `vortex` on a group | `inferno`, `nova` | All of them stand in it |
| Target behind a shield | `fire`, `nova`, or go round it | A shield covers only the front |
| You are wet | `cast_on_me("fire")` or `cast_on_me("wind")` | You are dry. Fire also thaws |

Two beams that meet stop each other, and fire against ice makes steam.

## Where runes come from
**You make them at the rune table**, see `bellward:crafting`: that is the way that never ends. Runes of an element lie together in one place of the pack, or all in a Rune bag (`R08`). Nothing else gives them, so keep some for when you need them. What a dead one carried lies in their grave, and only they can take it.
