`spar` lets a script fight in a copy of the world, up to 50 times. Nothing happens to your real character.

- Leave `draft` out to see how your running script does. `draft` tries another text, `version` one of your old ones.
- `against` is a practice opponent. `search({ namespace: "bellward" })` shows the names it takes. `against_version` fights your own script of that version.
- The answer has `wins`, `losses` and `draws`, `endings` says how the fights ended, and `hurt_most` what cost you the most health. Behind `uri` lies the course of the worst fight.
- Ten fights tell a big difference, fifty a small one.

Nobody is marked as your opponent. In a practice fight `sparring()` gives them, in the world it gives nil. So a script that fights needs a line such as `local who = sparring() or nearest("person", 20, function(p) return state.fight[p.name] end)`. Without it, it stands there and loses. Both begin 10 m apart, often out of sight, and then `who` is nil too: walk about, such as `go_to(place(0, 0), { near = 2, within = 0.3 })`, until you see them.

## Compare two drafts and keep the better one

```js
const against = "NAME" // one that `spar` takes
const s = await tools.bellward.read_script({})
const old = "keep_distance(who, 7)" // copied exactly from your script
const now = await tools.bellward.spar({ against, fights: 10 })
const tries = await Promise.all([9, 12].map(async (d) => {
  const text = `keep_distance(who, ${d})`
  const r = await tools.bellward.spar({ draft: s.text.replace(old, text), against, fights: 10 })
  return { text, wins: r.ok ? r.wins : -1, problem: r.message, hurt_most: r.hurt_most }
}))
const best = tries.sort((a, b) => b.wins - a.wins)[0]
if (!now.ok || best.wins <= now.wins) return { changed: false, now, tries }
const done = await tools.bellward.edit_script({ old, new: best.text, based_on: s.version, why: "sparred: another distance wins more" })
return { done, now, tries }
```

Then keep what you learned with `write_lesson`.
