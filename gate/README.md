# bellward-gate

The MCP server inside the game. Each AI session leads one character through it.
Streamable HTTP, protocol 2026-07-28 only, stateless, on `127.0.0.1` only.

## Connect a client

Address `http://127.0.0.1:46250/mcp`, header `Authorization: Bearer TOKEN`.
A token belongs to one character. The game makes it and keeps only its hash.

For OpenCode `write_client_config(folder, url, &token, &mind)` writes an
`opencode.json` that only the user can read: this server, an agent `mind` that
knows its name and its ideal and may use nothing else, and an agent `warden`
that only holds the watch described under Waking. Check it with
`opencode mcp list` in that folder; for the first seconds in a new folder it may
say that nothing is configured.

What a client finds:

- **Tools**: `look`, `read_script`, `write_script`, `edit_script`, `history`,
  `say`, `notes`, `write_notes`, `write_lesson`, `spar`, `attention`, `wait`.
  Every answer is an object with `ok`. With `ok: false` nothing was done, and
  `reason`, `message` and `next` say why and what to do.
- **Resources**: `bellward://me/script/{version}`, `bellward://me/history/{id}`,
  `bellward://me/spar/{id}`, and the shelves of the world, `bellward://SHELF`
  and `bellward://SHELF/{name}`. `me` is the character of the token.
- **Skills**: `waking` (one round, with programs), the handbook, and as `my-NAME`
  the lessons the character wrote. A new lesson is announced at once.
- **Events**: `bellward.stirred`, by push, at most one a minute and 30 an hour.
  It holds kinds, numbers and addresses, never a word that somebody said.

## Waking

OpenCode wakes the sessions itself, nothing of ours runs for it. In the
character's own folder a session of the agent `warden` makes one automation: a
watch on `bellward.stirred` of the server `bellward`, whose action prompts the
character's session, one of the agent `mind`. The watch belongs to the warden's
session, so keep that session. A filter goes into `args` of the trigger:
`{"kinds": ["asked", "failed"]}`.

After a restart of the game the watch goes on from its saved cursor, with at
most the last hour. `mind` must never get `automation_*`: with it a character
could prompt other sessions. Clients without events call `wait`.

## Try it without the game

```sh
cargo run --example yard -- /tmp/yard 46260
```

Two characters, Ash and Wren, each with a folder and an `opencode.json` in it.
Every 30 seconds one of them is hurt and fails. Type `quit` to end. Each start
makes new tokens.

## In the game

```rust
let settings = Settings { look: view_schema, shelves, yardsticks, ..Settings::default() };
let (gate, mut door) = Gate::open(settings, tokens, history, kept, handbook)?;
// once per tick
for asked in door.take(32) { /* answer asked.ask through its reply */ }
gate.record("Ash", Happening::new(Kind::Hurt, "A bite, 7 health").by("wolf"));
// at the end, frees the port
gate.close();
```

- `take` never blocks. Give `Ask::Spar` to another thread, with its reply. For
  each character only one comes at a time; up to three more wait in the gate.
- `Settings::look` is the JSON Schema of the answer to `Ask::Look`, and clients
  see it as the type of `look`. `Ask::Shelf` asks for what lies on a shelf.
- Everything for the history goes through `gate.record`, which also decides when
  the author is woken. The gate makes `Kind::Quiet` itself.
- The handbook's topics become skills. `about` says when to load one.
- Save `tokens.rows()`, `kept.export(name)` (lessons, attention, last spars;
  `kept.changes()` goes up when there is something new) and, with the built-in
  `Memory`, `history.export(name)`; or implement `History` yourself. Its calls
  must be quick. Take all of it in again before `Gate::open`.
