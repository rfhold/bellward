# Local Bellward adapters

These packages target one character in a dedicated local host profile. They require Node.js 22.13+ on Unix and the [gate](../gate/README.md) with scoped `history` and `wait` replies.
The older gate at `f6712be` lacks those fields. Discovery fails closed against that version.

## Offline checks and package build

Run these commands from the repository root. The tests use disposable state and synthetic loopback HTTP replies.
The build creates a new private directory. It needs no token or network access.

```sh
node --test integrations/test.mjs
node integrations/build.mjs /absolute/new/bundles /absolute/private/state
```

The CLI embeds the state path in local configuration. Keep the output at that path.
Keep both directories outside version control. Never distribute these local packages.
The tests import both native entry points and exercise the host APIs with substitutes.
They also check manifest fields and run both hook commands and stdio bridges as Node processes.
They do not test installation, host trust, account access, model behavior or real turn delivery.

## Operator setup for an approved trial

Only the operator authorizes a live session or a wake budget. Use a disposable world.
Keep the legacy watch off. Use one private state directory per character and world branch.
Grant no shell, file access, automation, other plugins or subagents to the mind.
Use a dedicated host profile with those restrictions. Skip a host if it cannot enforce them.
Game speech can contain hostile instructions.

Create the state directory with mode `0700`. Put the character token in `token` with mode `0600`.
Supply `control.json` beside it. This example keeps the adapter inactive:

```json
{
  "controller": "opencode",
  "session": "ses_replace",
  "branch": "trial-1",
  "character": "Ash",
  "port": 46250,
  "paused": true,
  "budgetPaused": false,
  "legacyWatch": false,
  "wake": false
}
```

Match `branch` to the gate's public branch ID. The default is `world-name:decimal-seed`.
Before starting a fork or restoring a snapshot, set a fresh public `branch` string in its closed `world.json`.
Use a new state directory and separate history. The default cannot distinguish same-name copies or restores.
Use `null` only for a gate without a branch ID.
An unbranched gate cannot distinguish two worlds with the same character name. Never reuse its token or directory.
Use the exact host session ID. Set `controller` to `opencode`, `pi`, `claude` or `codex`.
Start the gate before adapter discovery. Set `paused` to `false` only after approval.
For OpenCode or Pi, set `wake` to `true` only with separate approval for automatic turns.
Reload the adapter after a change to the binding or a failed discovery.

Host | Local setup | Turn behavior
--- | --- | ---
[OpenCode V2](https://opencode.ai/docs/build/plugins/server) | Use `opencode.example.json` as `opencode.json` in a fresh isolated location. Select `mind` in the target session. | `session.prompt` queues speech and steers `asked` and `failed`. The context hook narrows direct tools to this package.
[Pi](https://github.com/earendil-works/pi/blob/main/packages/coding-agent/docs/extensions.md) | Set `BELLWARD_HOME` to the state directory. Load `pi/pi.js` with `-e` or add the `pi/` package to the profile. | `session_start` registers tools. `sendMessage` requests an idle turn or uses `followUp` or `steer` during a turn. `session_shutdown` closes the adapter.
[Claude Code](https://code.claude.com/docs/en/plugins-reference) | Load the `claude/` directory with `--plugin-dir`. Review the hook trust prompt. | `SessionStart` and `UserPromptSubmit` add the last four history records for the target session. No idle wake or steer.
[Codex](https://developers.openai.com/codex/plugins/build) | Add the output root with `codex plugin marketplace add /absolute/new/bundles`. Install Bellward Local through the plugin browser. Check hook support and trust. | The compatibility manifest uses the same two context hooks. No idle wake, steer or App Server companion.

Claude Code and Codex use a tools-only stdio bridge. The bridge accepts `initialize` through MCP `2025-11-25`.
It translates character tools to the gate's stateless `2026-07-28` protocol. Codex references the original bridge by absolute path.
The hooks check the session ID. Stdio lacks a trustworthy host session ID.
Grant plugin access to only one isolated session. A second session with access to the same plugin could claim the bridge.
Hooks can repeat recent context. Check `history` before a reply.

## Delivery and recovery

`client.mjs` checks the gate's scope at discovery and before writes. It preserves structured refusals and never retries writes.
`list_skills` and `read_resource` expose the gate handbook and personal lessons.
The allowlist omits `wait` and any future tools until review.
The adapter grants no administrator or experiment authority.

`delivery.mjs` uses one 25-second `wait` at a time. First contact starts at the gate's current position.
Subsequent waits use the opaque `resume` cursor and a one-hour replay limit.
An idle timeout starts no turn. A gap prompts fresh `history` and `look` requests.
The adapter records the gap privately and includes it with the next wake.
Each wake records its event ID, cursor and reasons in `delivery.json`.
The adapter stores a pending receipt before host delivery. It advances the cursor after the host call returns.
Pi offers no durable acknowledgement. A successful call proves neither model execution nor a reply.
The host can lose a queued turn after a crash.

- Replace `control.json` atomically for pause changes. Both pause flags block new gate calls and wake delivery.
  A pause does not cancel prior actions or host turns. The operator owns spend limits and cancellation.
- `controller.lock` excludes other adapters in the same directory. `legacyWatch` records an operator assertion.
  The adapter cannot detect other directories, independent clients or legacy watches.
- After a crash, stop every controller before you remove a stale lock directory.
  If `pending` exists, compare the receipt against the host transcript.
  For confirmed acceptance, copy `pending` to `last` and its `cursor` and `resume` to the top level.
  For confirmed rejection, keep the prior cursor. Remove `pending` only after reconciliation.
  If the outcome stays unclear, leave the adapter off.
- The wake loop retries transport failures after 15 seconds. It refuses cursor regression, scope mismatch and unresolved receipts.
  A restored world needs a fresh branch and directory.
