# Trace, experiment and bot design

Proposed work on `f6712be`. The result should look deliberate at normal speed: a fighter leaves room for an ally,
steps away from a real threat and attacks when a target comes within reach. Sometimes the fighter misjudges the situation.
Keep the mistake visible and explainable. Do not optimize for flawless dodges or constant motion.

## 1. Trace one decision end to end

The existing [Facts writer](../../game/src/link/facts.rs) emits `seq`, `tick`, `event` and optional `who`.
Its start record includes a version, rate and places. Its finish record counts unexplained changes.
Preserve these semantics. Keep the body-only facts file usable on its own. Put detailed decisions in an opt-in companion stream.
The [simulation trace](../../game/src/sim/trace.rs) observes changes within a tick. It must never award XP or wake a mind.

Record a run manifest once: build, content and balance identifiers, seed, map or fixture, tick rate, initial state reference,
actor lifetimes, equipment, skill levels, script versions, `Temper`, team and spawn assignments, run limits and trace mode.
Join rows by run, branch, tick, within-tick order, actor lifetime and decision or action ID. A reused slot must not inherit old credit.
Keep the facts sequence and recipient delivery cursors distinct. Use simulation ticks for causality and monotonic elapsed time for cost and latency.

Layer | Minimum evidence | Question
--- | --- | ---
Perception | Observation tick, decision tick, visible threat and velocity, perceived reach, stamina, nearby obstacles and relevant status | Did the cue reach the character in time?
Choice | Controller, script version, active goal, selected response, alternatives rejected and reason where available | Did it choose a bad option or lack a viable option?
Execution | Order issue and expiry, desired path and facing, actual `Pad`, queued action, refusal, cancellation or fallback | Did the controls express the choice?
Resolution | Position, velocity, facing, stamina, attack phase, hit, block, damage, owner, cause and terminal effect | What did server rules permit?
Presentation | Optional client picture ticks and displayed pose or effect timing for the same incident | Did the viewer see a different sequence?

Record explicit reason codes from the controller. Never invent a reason from the result or collect private model reasoning.
Scope detailed samples to selected actors and a bounded incident window. Suggested first cut: five seconds before the trigger and three after.
Trigger on a hit, stalled path, failed dodge, interrupted strike, unexpected death, script fault or explicit bookmark.
Keep summary counters for everyone else. Bound memory and queue length. Count dropped rows and mark incomplete windows unsuitable for exact comparison.
Exclude credentials, conversations, private inventory, raw scripts and diaries from general traces. Store reproducible script inputs separately under local trial authority.

Example diagnosis: the projectile becomes visible at the delayed observation tick. The bot chooses left, but the left exit ends at a wall.
If the order reached `Pad`, investigate clearance. If it never reached `Pad`, inspect cancellation or stamina.
If the server path clears the wall but the client appears to clip it, inspect interpolation. These are hypotheses for the first trial.

## 2. Simulation and replay

Start with the real [arena](../../game/src/bots/arena.rs) `stage`, `fight` and `Score`, plus temporary [Luau trials](../../game/tests/trial.rs).
Keep the existing two-side CLI usable. Add a trial input that explicitly names sides, starts, seeds, timeouts and script versions.
Check every two-side assumption in spawn geometry, target selection, victory, score and team communication before enabling a third side.

1. **Repeat:** start from the same fixture and seed. Compare authoritative state and events at checkpoints. Locate the first differing tick.
2. **Replay inputs:** feed recorded controls and external decisions through the same simulator from the original state. Skip fresh inference.
3. **Compare policies:** rerun with one changed brain or script. Permit outcomes to diverge and report paired differences.
4. **Fork later:** allow a mid-run start only after restore tests cover RNG, cooldowns, delayed views, orders, script state and pending effects.

A facts file alone cannot reconstruct state. When a suspended Luau task cannot resume exactly, replay from the start or a proven safe boundary.
Mark unsupported checkpoints explicitly. Never silently replace a lost task with an idle one.
Advance simulated time faster only in isolation. Preserve the tick interval, reaction delays and action costs. Report wall time separately.
Test one worker and multiple workers with the same inputs. Keep resource use within the existing twelve-thread cap.

## 3. Make movement and combat look intentional

[Bots](../../game/src/bots.rs) already stagger thoughts, consume delayed views and issue orders that become controls every tick.
Default `Temper` uses a 0.2-second reaction, 0.1-second thought interval, turn rate 9 radians per second and aim error 0.05.
The reaction floor is 0.1 seconds. Keep these as the first comparison baseline.
[Orders](../../game/src/bots/orders.rs) already support keep, circle, block, roll, dash, strike and cast.
[Rust brains](../../game/src/bots/brains.rs) already assess projectile meeting times and some cast cues.
[Motion](../../game/src/sim/motion.rs) already defines acceleration, brakes, roll and dash curves. Improve the inputs first.

### Approach and spacing

- Use the existing route for long travel. Near the goal, choose an approach with room to stop and face the task.
- Keep a distance band. Resume pursuit only outside a wider boundary. Track short reversals at the edge of attack reach.
- Prefer the current clear side around a blocker. Switch when clearance fails or another route offers a sustained advantage.
- Let allies approach different reachable positions. Yield at doorways and recover the original goal after a short avoidance step.
- Stand still when the task calls for it. Do not add random sway, steering noise or reaction delays on top of existing lag.

### Defense

Estimate the threat from visible cues and the delayed view. Compare time until contact with feasible sidestep, block, roll or dash windows.
Check the full route and landing area against walls, allies, water and other visible threats. Preserve stamina for recovery.
Prefer a small step when it suffices. Hold a block when pinned. Sometimes accept a hit when every escape is worse.
Test a near miss, a feint, intersecting projectiles, a blocked flank and a late cue. Include attacks that no legal response could evade.
Measure unnecessary rolls and missed viable defenses separately. Never grant hidden target information, instant turns or extra invulnerability.

### Attacks

Approach, orient, commit, recover and reassess. Use weapon reach, target motion, obstacles, available stamina and legal action windows.
Aim at a plausible intercept from recent observations. Stop tracking a hidden target once the available evidence expires.
Avoid repeated strike requests during recovery. Do not cancel a committed swing unless the same rules permit a player to cancel it.
Test moving targets at the range boundary, an ally crossing the line, an enemy behind a door, a baited swing and a retreat.
Compare hits, whiffs, time in reach without attacking, target churn and opportunities left to counterattack.

### Scripts and autonomy

Keep [Luau](../../game/src/link/script.rs) and Rust on the same perception and input path.
Trace the `Careful` fallback separately so a broken script cannot take credit for survival.
Expose optional helpers for approach, spacing, threat assessment and action outcomes. Let authors choose tactics or send lower-level orders.
Give each ongoing intention an owner, deadline, cancellation reason and terminal result. Avoid stale pursuit after a truce.
Keep the existing handbook examples and saved scripts as compatibility tests. Validate replacements before activation.
MCP supplies summaries, selected public observations, script edits and requests for help. Reflexes stay local. No model turn per tick.
Distinguish script wake, host delivery and actual model turn. Reuse the [attention cases](cases.md#c-mind-delivery).

## 4. Reputation from the same incidents

The simulation resolves reputation even with tracing off. Export observations of that result through the trace.
Distinguish deliberate hostile intent, contact, damage and death. Carry source and ownership through arrows, spells, persistent effects and delayed kills.
Give each resolved consequence a stable identity. Multiple observations of the same consequence cannot award repeated marks.
Capture the victim's mark before death. Resolve killer credit against that snapshot, then remove one red level from the victim.
Keep the visible three-step warning and opposite level-three 5% reduction consistent in server damage, client display and bot perception.
Keep the ground mark distinct from teleport circles and the administrator's mark. Never disclose it through a hidden actor.

Implement attribution tests before balancing. A work stroke, a nearby red customer and a hired guard's presence alone prove no aggression.
Compare the [unresolved policies](world.md#reputation-two-directions-three-levels) against the same recorded incidents without applying either policy to a live world.
Include red-one deaths, a guard who strikes first, fast repeated hits, helper damage, intoxication or poison where supported, and reciprocal kill farming.
Keep training consequences inside the trial. Test the bonus separately from tactical skill and hold reputation equal during strategy comparisons.

## 5. Acceptance and evidence

Start with open ground, a narrow doorway, a wall on one flank, a busy shop and a bridge.
Capture matched local and network views at normal speed. Include idle workers and peaceful travel alongside combat.
For each change, retain a baseline and candidate clip with identical initial conditions. Hide version labels and alternate presentation order.
Ask reviewers which seems more deliberate, which cue explains the response and where the motion looks mechanical. Allow ties.

Measure | Definition
--- | ---
Route quality | Time to arrival, path length versus feasible reference, time without progress, repeated side changes and collisions per travel minute
Defense | Visible cue to first legal response, clearance at impact, avoidable hits, unnecessary evasions and stamina spent per threat
Attack | Committed attempts, hits, whiffs, invalid repeats during recovery, facing error at release and time to reengage
Teamwork | Blocked allies, spread on approach, shared targets, rescues, regroup time and abandoned pursuits
Runtime | Median and p95 tick time, slow script steps, trace volume, missing rows and memory with tracing off and on

Proposed first sample: ten fixed seeds per scene and version. Swap both starts per seed or rotate all six starts for three sides.
Keep kit, skills, reaction profile, objectives, time limits and opponents constant. Reserve additional seeds and unseen terrain for confirmation.
Average starts within each seed before comparing versions. Report draws, timeouts, exclusions and paired spread.
The [offline evaluator](../../offline/evaluate.py) checks pairing and score deltas. Extend it with movement metrics only after collecting baseline distributions.

Hard gates: no hidden perception, no illegal actions, no duplicate consequences, no state change from logging and no unexplained replay drift.
Before tuning, set tolerances for tick cost, completion time and combat effectiveness from the baseline.
Accept a behavioral change only when reviewers prefer it on held-out scenes and the targeted defect improves without a material regression elsewhere.
Reject apparent smoothness from inactivity, permanent retreat or slower universal movement. Report inconclusive results as such.
