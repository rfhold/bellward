# bellward-gate

The MCP server inside the game. Each AI session leads one character through it.
Streamable HTTP, protocol 2026-07-28 only, stateless, on `127.0.0.1` only.

## Connect a client

Address `http://127.0.0.1:46250/mcp`, header `Authorization: Bearer TOKEN`.
A token belongs to one character. The game makes it and keeps only its hash.

For OpenCode `write_client_config(folder, url, &token)` writes an `opencode.json`
that only the user can read. It allows the tools of this server and denies
everything else. The part that connects:

```json
{ "mcp": { "servers": { "bellward": {
  "type": "remote",
  "url": "http://127.0.0.1:46250/mcp",
  "protocol": "2026-07-28",
  "oauth": false,
  "headers": { "Authorization": "Bearer TOKEN" },
  "timeout": { "execution": 360000 }
} } } }
```

Check it with `opencode mcp list` in that folder. To wake a session, make an
automation with an event trigger on `bellward.stirred`, if wanted only for some
kinds: `{"kinds": ["asked", "failed"]}`. Clients without events call `wait`.

## Try it without the game

```sh
cargo run --example yard -- /tmp/yard 46260
```

Two characters, Ash and Wren, each with a folder and an `opencode.json` in it.
Every 30 seconds one of them is hurt and fails. Type `quit` to end. Each start
makes new tokens.

## In the game

```rust
let (gate, mut door) = Gate::open(Settings::default(), tokens, history, handbook)?;
// once per tick
for asked in door.take(32) { /* answer asked.ask through its reply */ }
gate.record("Ash", Happening::new(Kind::Hurt, "A bite, 7 health").by("wolf"));
// at the end, frees the port
gate.close();
```

- `take` never blocks. Give `Ask::Spar` to another thread, with its reply.
- Everything for the history goes through `gate.record`, which also decides when
  the author is woken.
- Save `tokens.rows()` and, with the built-in `Memory`, `export(name)`; or
  implement `History` yourself. Its calls must be quick.
- `Kind::Quiet` comes from the game: only it knows when nothing has happened.
