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
  Structured answers include `ok`. On refusal, check `reason`, `message` and `next`.
  After a timeout, check the result before any retry.
- **Resources**: `bellward://me/script/{version}`, `bellward://me/history/{id}`,
  `bellward://me/spar/{id}`, `bellward://me/capabilities`, and the shelves of the world, `bellward://SHELF`
  and `bellward://SHELF/{name}`. `me` is the character of the token.
- **Skills**: `waking` (one round, with programs), `sparring`, the handbook, and as `my-NAME`
  the lessons the character wrote. A new lesson is announced at once.
- **Events**: `bellward.stirred`, by push, within half a second, at most one a second and 240
  an hour. Texts to the party gather for a second and a half. It holds kinds, numbers, addresses
  and, under `said`, what others said to the character, so that it can answer at once. No other
  word of anybody is in it.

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

### Replay and recovery

Read `bellward://me/capabilities` for the character, branch, scope, delivery limits and available operations.
Use one controller per character. The host owns pauses, budgets and the durable inbox.

1. Open `events/stream` with `name: "bellward.stirred"` or call `wait` with `seconds: 60`.
   Omit the cursor for future wakes. For all retained wakes, use stream `cursor: "0"` or `wait` with `since: 0`.
2. Store the batch and its `resume` together in the host inbox before you advance the cursor.
   Use a separate cursor per `scope` and filter. Pass `resume` back as stream `cursor` or `wait.resume`.
   The legacy numeric `wait.since` and stream `id.time` still work without a branch ID.
   Set `maxAgeMs` on a stream or `max_age_ms` on `wait` for an age limit.
3. Push `eventId` and `wait.event_id` identify a batch. Replay can group entries differently.
   Deduplicate individual entries by scope, history ID and timestamp, never by text.
   `said` holds the latest six messages with history IDs. For the full batch, page `history` from `since` through the batch's numeric `cursor`.
   Each entry includes `wakes`. The gate retains quiet entries too. Their presence alone triggers no wake.
4. On `truncated`, `lost` or stream termination with `history_gap`, refresh `look` and inspect retained `history`.
   After a stream termination, reconnect from the last durable cursor.
   `wait` reports a gap immediately with `woke: false`. Use its new `resume` after recovery.
   A foreign scope acknowledges no local entries. An invalid position resets to the current wake position.
   An expired cursor skips the lost prefix.
   The gate cancels an open `wait` on token revocation.

Supply `Settings.branch` with a stable public world branch ID for branch isolation. Allocate a different ID for each fork.
Use separate history, credentials and host inboxes per branch. A branch rejects legacy nonzero wake cursors without a scope.
The default `None` reports `branch: null` and scopes by character alone. This default cannot distinguish copies.
The gate reports wall time. The game must supply any simulation tick or causal reference.

### Script lifecycle

- Try a draft with `spar` before activation. `write_script` and `edit_script` require `based_on` and `why`.
  The game checks the version and compiles the replacement before activation. A compile error leaves the current source intact.
- `read_script({"compare_to":2,"diagnostics":true})` compares the requested source with version 2.
  `comparison.first_difference` uses one-based lines and returns `null` for identical text.
  `runtime` comes from a separate `look.script` observation. Check its own version for concurrent edits.
  It includes `doing`, `spent`, `failures` and `printed` in Bellward. Missing or oversized runtime data yields `null`.
  `logs` includes up to ten recent asks, failures and prints across versions. Follow a failure URI for its trace.
- `write_script({"stop":true,"based_on":3,"why":"yield to guard"})` installs a version that immediately returns.
  The game guard then takes control. The world, host watch and wake policy continue.
  Verify control through `look` with `part: "script"` after the next decision.
- Each successful change gives `version` and `rollback` (the previous source version, or `null` for the first write).
  To restore version 3 after the stop, call `write_script({"bring_back":3,"based_on":4,"why":"resume"})`.
  Each replacement starts from the top and preserves Luau `state`. It discards old script tasks.
  The game resets orders on a guard transition. A source change alone offers no cancellation guarantee for prior orders or world effects.

## Set up the characters: `bellward-minds`

A command of its own in `minds/`, so nothing of it reaches the game. It works
through `opencode api`, and does its work and ends.

```sh
cargo build --release --manifest-path minds/Cargo.toml
bellward-minds add Ash --ideal "Leave things better than you found them." --token-file FILE
bellward-minds list
bellward-minds pause Ash        # or resume; without a name: all
bellward-minds check --limit 30 --compact-over 20000
bellward-minds timer on         # OpenCode runs check every 10 minutes
bellward-minds remove Ash
```

- `add` needs the game to be running, and one short prompt to a model for the
  watch. It then starts the character's first round, once. Again for the same
  name it repairs what is missing and renews OpenCode's connection. Do that after
  each update of the game, or OpenCode drops events in a form it does not know.
  If the world is closed, the next `check` does the rest. `--model` and `--url`
  are optional.
- `check` counts the cost of the local day. At the limit it pauses all; the next
  day it starts again only what it paused. It also compacts long idle sessions.
  Both numbers are kept. Without `timer on` nothing watches the limit.
- In `~/.local/share/bellward/minds` lie `minds.json` (ids, pauses, cost, no
  token) and a folder for each character with its `opencode.json` (with the
  token). In OpenCode each has two sessions, `mind` and `warden`, and one
  automation; the timer has one session and one automation. Only ids in
  `minds.json` are ever changed or deleted.
- `add` also writes a plugin, `.opencode/plugins/clean.js`, into the folder. It
  lets a session have only its own system text, the Code Mode guidance, the
  server's instructions, the skill list and the date; your own AGENTS.md and
  what other plugins add stay out. Before each request it notes names and sizes
  in `sent-mind.json` or `sent-warden.json`. A request it cannot judge is not
  sent. `list` shows this under CLEAN, and `check` fails when it says `no`.

## Test A: roster and report

Run these commands from the repository root. The Python commands use only
local files and the standard library. Choose 25, 50 or 100 characters.
Use a new world and a private directory for each trial.

```sh
trial=$(mktemp -d)
python3 -I gate/minds/tools/trial.py roster 25 > "$trial/roster.json"
```

For each row, copy `name` and `kit` into this command. Keep the token path
that `world add` prints for each character. Use a fresh world name in place
of `TrialA25` if it already exists.

```sh
world add TrialA25 "$name" --kit "$kit"
```

After the last row, start the world with a new facts file:

```sh
world run TrialA25 --facts "$trial/facts.jsonl"
```

**Costs:** Only the user starts paid sessions. `bellward-minds add` starts
model calls and a watch that can trigger further charges. The estimate for
all three one-hour runs totals $250 to $570. No automatic budget limit
applies here.

For an approved paid run, use a second terminal with the same `trial` path.
Copy `name`, `ideal` and `task` from one row. Set `token_file` to that
character's token path. Keep `group` private. Omit `--task "$task"` for
an empty task. Use the same isolated `--folder` for all trial commands:

```sh
bellward-minds --folder "$trial/minds" add "$name" --ideal "$ideal" --task "$task" --token-file "$token_file"
```

At the end of a paid run, pause just the trial sessions:

```sh
bellward-minds --folder "$trial/minds" pause
```

Press Ctrl+C in the world terminal. Wait for the world to save.

```sh
python3 -I gate/minds/tools/trial.py report "$trial/roster.json" "$trial/facts.jsonl"
```

The report checks sequence numbers, ticks, health changes and the final
record. Each death must match the fatal hit, down to its source and tick.
Check the unexplained health loss count even if the command succeeds. Each skill's
first interval starts at the first join. Later intervals start at the last
gain for that skill. Time away does not count. A fighter wins on a fatal
hit against another fighter. The report makes no assumptions about teams.
Stock changes compare the first and last snapshots. Lack counts include
recipes that fail for lack of a tool or material before the trip to a
station. The report lists each explorer's first ten stalls and
counts all stalls. A character with no activity has only join, leave or
stock records. The facts cannot tell you why a character chose an action.

## Try it without the game

```sh
cargo run --example yard -- /tmp/yard 46260
```

Three characters, Ash, Wren and Tarn, without a script, each with a folder that holds an `opencode.json`
and the file `token`. Every 30 seconds one of them is hurt and its script fails; a third
argument sets other seconds, 0 for never. Type `hurt Ash` to do it at once and
`quit` to end. The next start goes on with the same tokens and history, from
`yard.json` in that folder.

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
