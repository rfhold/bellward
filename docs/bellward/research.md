# Research record

Evidence available on 26 December 2026. The external sources describe their own systems. Bellward has no cross-runtime benchmark results yet.

## What the first world taught us

The previous overnight trial used twelve autonomous characters with the same model (`openai/gpt-6.1-terra`) and Bram.
Market comprised Ash, Wren, Tarn and Moss. Shore comprised Fenn, Isa, Marlo and Quill. Bram represented the inn.
Linnet led Hob, Corin and Sorrel in a peace force outside the race. The last scores were 149, 111 and 53 respectively.

The characters declined several invitations to attack. Tarn agreed to stop initiating fights. Ash and Isa reconciled after two apparent axe hits.
The peace force organized talks. Nobody established a formal truce between both teams. The cause of the original hits remains uncertain.
Do not turn those choices into permanent rules or tell anyone that Bram promised safe passage.

The last check put typical party replies near eleven seconds. The peace force spent about ten minutes beside an open market roof.
The absence of an indoor flag meant outdoors. All nine sampled positions lay outside, yet nobody felt sure enough to move.
Once they received the fact, the group chose a new stop within a minute. This separates a perception defect from a tactical decision.

### Historical regression inventory

The earlier baseline `0be0ade` includes ghost speech (`89a7686`), a four-millisecond script allowance (`8c8f5e8`) and fewer unnecessary replies (`0be0ade`).
These sixteen follow-ups reached `feat/creatures-and-crafting` at `a3126aa`. The island baseline `f6712be` includes that history. Recheck behavior before changes.

Area | Commits | What to preserve
--- | --- | ---
Work safety | `63eba70`, `e4b2f0e` | Chopping and mining spare bystanders, including when another worker empties the target mid-stroke.
Gathering | `b54f10a`, `20f0300`, `73882ce` | Teach regrowth distance and script reflexes. Credit only the recipient.
Travel | `981afda`, `b2a98b8`, `227e527` | Signal arrival, try another door, identify blockers and explain deep water.
Perception | `5c36a88`, `60aad24`, `a3126aa` | Explain both sides of a roof boundary. Keep a boolean for scripts.
Conversation | `4a797f6`, `9c877ca`, `991bb10`, `2b1a0ba` | Wake the asker, reach a whole party, carry nearby speech across roofs and deliver the substantive second reply.
Script timing | `6771c44` | Tolerate an isolated slow step. The original failures resisted controlled reproduction.

The last window used `2b1a0ba`. The outside fix passed tests after the pause and never reached that window.
Historical suite counts: game 610 passes and 16 ignores, mind 106 passes, gate 55 and gate/minds 29.
The trial ended with all twelve watches and the race check paused. Thirteen save files parsed and Bram retained Q08, which triples damage.
Keep Q08 out of equal-gear trials. Treat all counts as historical evidence. Never copy the private save, diaries or credentials into fixtures.

## RuneScape projects

The likely reference is [Max Bittker's RS-SDK](https://github.com/MaxBittker/rs-sdk), a bot environment based on the LostCity emulator.
The sources below do **not** establish hundreds of simultaneous independent minds in one world.

Source | Evidence | Bellward consequence
--- | --- | ---
[SDK API](https://github.com/MaxBittker/rs-sdk/blob/master/sdk/API.md) | Low-level sends confirm client dispatch. Higher-level helpers inspect inventory, position, experience or other effects. Evidence varies by method. | Separate acceptance from completion. Give scripts the actual quantity, recipient and reason. Reconcile uncertain trades before another attempt.
[SDK guide](https://github.com/MaxBittker/rs-sdk#agent-api-and-knowledge) | Agents try TypeScript snippets, save programs, consult examples and use a lightweight client for fleets. | Keep a short path from an experiment to a reusable Luau routine. Generate reference material from real definitions.
[RS Bench](https://github.com/MaxBittker/rs-bench) | Sixteen skills at two durations plus eight coin tasks. The emulator runs at 8× speed. Peak experience uses a 15-second window. | Track sustained progress and the cost of setup alongside peak output. Separate game ticks from wall time and inference latency.
[Rune Fast](https://rune.fast/) | Helpers supplied a competitive account. The author reports 61 concurrent agents across development and play, with hundreds of issues. | Count active minds, script workers and development agents separately. Attribute labor and materials from outside each team.
[The Fifth Family](https://carter.church/writeups/the-fifth-family/) | Four agents prepared four relief packs. One also owed a private fifth pack. Ten runs varied disclosure. | Vary when a personal obligation becomes public. Track custody, promises, waiting and voluntary help.

In one relief run three characters waited almost an hour while the fourth pursued the extra obligation.
In another, a delay elsewhere gave the fourth enough time. Equal resources alone do not guarantee equal opportunity.
The author found no clear direct lies. The sample covers one setup and cannot establish a general advantage for secrecy.
For Bellward, record who knew what at each decision and whether navigation or tool failures changed the available time.

## Harness research

Each row describes a candidate integration from primary documentation. No plugin install, live delivery test or resource comparison formed part of this research.
Record exact versions, client type, account restrictions and feature flags before a comparative run.

### OpenCode V2

[Server plugins](https://opencode.ai/docs/build/plugins/server) support event subscriptions, session prompts, queue or steer delivery, commands, agents and MCP transforms.
[Terminal plugins](https://opencode.ai/docs/build/plugins/cli) and [RPC](https://opencode.ai/docs/build/plugins/rpc) offer a status panel and shared plugin methods.
The [SDK](https://opencode.ai/docs/build/sdk) offers an embedded alternative. Compare these against the current warden watch before replacing it.
Test a service reconnect, a manual pause and a party question during a tool call. Ensure only one path wakes each mind.

### Pi

[Extensions](https://github.com/earendil-works/pi/blob/main/packages/coding-agent/docs/extensions.md) expose tools, lifecycle events, context hooks, custom UI and message delivery.
`pi.sendMessage` supports `triggerTurn`, steering and follow-up delivery. Check idle and busy behavior separately.
[Packages](https://github.com/earendil-works/pi/blob/main/packages/coding-agent/docs/packages.md) support npm, Git and local distribution.
Prototype a restricted extension with the shared client. Verify MCP support through the chosen adapter and measure memory per idle character.

### Claude Code

[Plugins](https://code.claude.com/docs/en/plugins-reference) can bundle skills, hooks, MCP servers and experimental monitors.
[Channels](https://code.claude.com/docs/en/channels) use [Claude-specific notifications](https://code.claude.com/docs/en/channels-reference) to deliver external input.
The preview has authentication and allowlist constraints. Test ordinary installation before promising third-party distribution.
Measure whether a monitor actually starts an idle turn. Use [scheduled tasks](https://code.claude.com/docs/en/scheduled-tasks) for periodic reviews only.

### Codex

[Plugins](https://developers.openai.com/codex/plugins/) package skills, MCP configuration and hooks. Verify hook trust and client support.
[Hooks](https://learn.chatgpt.com/docs/hooks) cover lifecycle points such as tools, compaction and stop.
The [App Server](https://learn.chatgpt.com/docs/app-server) exposes `thread/start`, `thread/resume`, `thread/fork`, `turn/start`, `turn/steer` and `turn/interrupt`.
Use a companion process for external wakes. Pair thread forks with separate world snapshots. A thread fork alone cannot reproduce the world.
[Scheduled tasks](https://learn.chatgpt.com/docs/automations) depend on the environment. Keep immediate game events independent of schedules.

## Gaps to test

For every adapter, compare an idle wake, urgent input mid-turn, a nonurgent follow-up, silent context, compaction, reconnect and explicit pause.
Record duplicate turns, missed replies, token use, wall time, idle memory and unsupported features.
Keep host hooks separate from game events: a hook that fires after a tool call offers no proof of idle wake support.
Hold model and tool access constant where providers permit it. Label incompatible combinations instead of attributing model differences to a harness.
