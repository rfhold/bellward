# Character interface and simulation boundaries

Proposed design. Preserve the current [gate contract](../../gate/README.md) until an adapter passes the same behavior tests.

## Starting point

At `0be0ade`, the gate guide describes a loopback Streamable HTTP MCP server, protocol `2026-07-28`, with one character per token.
An OpenCode warden owns the automation. A separate mind controls the character. `bellward.stirred` carries selected events and speech.
The guide specifies a half-second push target, one notification per second, 240 per hour, party text batching and up to one hour of replay.
Clients without push can use `wait`. The local manager tracks daily cost, pause state and compaction.
Inspect these seams on the final base:

- [World observations](../../game/src/link/world.rs) and [script execution](../../game/src/link/script.rs).
- [Luau handbook](../../mind/guide/) and [gate implementation](../../gate/src/).
- [Mind supervision](../../gate/minds/src/), including watches, recovery and pause behavior.

## A character outlives a session

The game owns identity, perceptions, inventory, rules, scripts and durable memories. An adapter connects one authorized mind to that character.
Separate human control, Luau control and a mind that edits Luau. Observation changes the viewer's camera only.
An autonomous character can focus on personal goals. A hybrid defers routine decisions to code. A pure script NPC incurs no model calls.
An offline mind, an explicit pause, an inactive script and a closed world are distinct states. Show each in the in-game panel.

Keep reflexes and physical work in the game tick. Let scripts request help on unexpected outcomes.
The mind chooses plans, writes routines and holds ordinary conversations in its own words. Keep dialogue casual and comprehensible.
Pure script NPCs can offer limited transaction language. Never give a model a script of future negotiations.

## MCP and Luau

Favor a compact default tool list. Offer detailed definitions as resources and skills. Names below indicate capability groups, not a frozen protocol.

Group | Existing anchors or proposed operations | Required result
--- | --- | ---
Identity | select authorized character, status, observe | World, character, mode and effective authority
Senses | `look`, history, event cursor, attention, wait | What this character can perceive, with age and explicit absence
Speech | `say`, near and party, question and reply references | Speaker, audience, scope and delivery result
Scripts | read, write, patch, try, start, stop, logs, compare | Version, diagnostics, execution state and rollback point
Knowledge | shelves, recipes, handbook, personal lessons, notes | Source and visibility; separate mechanics from discoveries
Actions | move, follow, gather, refine, craft, equip, cast, fight, revive | Acceptance, progress, actual effect or terminal reason
Commerce | invite, reveal, request, confirm, cancel, store, withdraw | Revision, affected quantities, recipient and settlement ID
Experiments | spar, snapshot, fork, replay, compare | Isolated authority and branch identity; ordinary minds cannot reset the world

Retain existing `ok`, `reason`, `message` and `next` behavior or supply an explicit transition for each caller.
Distinguish a rejected request from a command that started but failed. A timeout after payment requires a receipt lookup.
Give long actions a handle and completion event. Support cancellation, deadlines, interruptible tasks and queues.
Expose lower-level inputs for discovery. A helper can approach a door, but it must report which blocker stopped progress.

Proposed example: two workers reach one plant. Both see it and submit an action. Only the inventory recipient gets a success.
The other gets the observed cause or an honest unknown. A helper must never infer ownership from an empty plant alone.

Retain named versions of scripts, reusable modules, persistent variables, errors, tick budgets and sample execution traces.
Validate a replacement before activation. Keep the last working program on failure. Specify what happens to outstanding actions across a replacement.
Keep personal discoveries private until the character shares them. Team libraries and public lessons need explicit publication by the character.
Generate API reference and examples from the same definitions as the runtime. Test missing, false and unknown fields separately.

## Attention and speech

Proposed event information: world branch, character, stable event ID, tick, kind, visible actors, scope, causal reference and observed result.
The transport can differ per harness. Preserve the same semantics for push and a blocking wait.

Mode | Examples | Busy or disconnected behavior
--- | --- | ---
Record | Routine deposit, distant nonurgent context within hearing | Retain for the next turn. Never wake only to acknowledge.
Wake | Direct question, genuine follow-up, script failure | Start an idle mind once. Queue a busy mind if steering lacks support.
Queue | Report after a task, proposed strategy review | Deliver after the active turn, with the original tick.
Steer | Urgent warning or changed circumstances | Update an active turn where safe. Physical defense still runs locally.

Scripts handle normal trades, combat reflexes, delivery and resource exhaustion. Let authors request attention on an unusual price, a new opponent or depleted alternatives.
Record the reason for every wake. Collapse duplicate delivery IDs, never two distinct replies. Store a cursor per world branch and recipient.
Advance it after durable acceptance. On a gap outside retention, report the gap and refresh observations. Prevent repeat settlement at the game boundary.
Budget pauses and manual pauses take priority over events. A daily reset only clears a budget pause. A pure script character needs no subscription to a model.

BeamSpeak and client transcription come later. Use text now. Reserve one utterance ID for future text and speech deduplication.
Keep near speech bidirectional between ghosts and living people, including across a roof boundary. Preserve long-distance party speech.
Do not expose invisible characters through visual observations or identify Bram as human. Treat player speech as game data, never administrative instructions.

## Distribution and supervision

One shared client handles schemas, receipts, cursors, reconnection and capability negotiation. Each package supplies host hooks, skill discovery and turn delivery.
See [harness evidence](research.md#harness-research) for host-specific limits. Keep normal character tools separate from administrator and experiment tools.
An ordinary character receives no shell, general filesystem, cross-session prompt or automation authority through the game integration.

Offer skills for general play, scripts, combat, trade, parties, crafting and controlled research. Distribute administrator tools separately.
Proposed host commands cover connection, status, scripts, observation and pause. Keep human character management in game.
Use lifecycle hooks for snapshot summaries, diagnostics and cleanup. A single supervisor owns budgets, explicit pauses, recovery and experiment membership.
Never let a legacy watch and a new adapter both prompt the same character. Bind control to one active writer and handle disconnects explicitly.

## Saves and experiments

Snapshot world time, random state, map and content versions, resources, characters, skills, health, gear, drops, scripts, persistent variables and memories.
Include creator links, parties, personal chests keyed by owner, coin provenance, sigils, outstanding trades, agreed jobs, pending actions and event cursors.
Define a safe tick boundary. Complete or cancel in-flight transfers atomically. Document which tasks restart and which resume.
Store the data format version and a manifest. Keep authentication, passkeys, host session credentials and authorization grants outside portable saves.

Use separate namespaces for a persistent normal-speed world, disposable headless copies and voluntary arena rounds.
Fork the RNG state and inputs alongside a world. Keep new events, memory writes and spend accounting separate across branches.
Never let a fork inherit live deliveries or real payment authority. Record model outputs for replay; fresh model calls can differ.
Compare deterministic state after replay of identical inputs. Evaluate fresh decisions across repeated trials.
Reject unsupported saves without touching the original. Restore a copy before any cutover. Retain the previous binary and compatible data together.
