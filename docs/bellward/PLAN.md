# Delivery plan: from a visible mistake to a repeatable trial

Revision 6 · 28 December 2026 · local implementation approved on island `main` at `f6712be`. The player owns policy decisions and live run approval.
Integration checks: [host adapters](../../integrations/README.md), [arena and replay](../../offline/arena.md), [saved traders and settlement](../../game/tests/market.rs), [Luau trade](../../mind/tests/trade.rs) and [gate events](../../gate/tests/events.rs).
The coordinator owns combined verification and review fixes. Use at most twelve build threads. Keep the world, agent watches and race automation paused.
The settlement uses thirty saved scripts and seed 731. Run `cargo test --manifest-path game/Cargo.toml --release --locked --offline -j 2 --test market -- --include-ignored --test-threads=1`.
It checks the race configuration, trade records, script failures and reopened inventories. It cannot measure voluntary participation, employment or social learning.
The wall trial (seed 731) exposed a stationary hazard with no perpendicular escape direction. The revised example rolls away from it. Keep experimental tactics opt-in until longer matched trials show an advantage.
The island wait has ended. **BeamSpeak comes later.** Text, existing MCP events and saved Luau scripts suffice for this work.
Only personal chests remain. A shop keeps stock in its merchant's personal chest. Parties have no storage rights or disbandment condition.
Player decisions: escalate per incident (first hostility red 1, first kill at least 2, repeat kill 3; repeated hits do not stack). Signed score, attacking red exempt, killing red moves one step toward opposite, death moves either one toward neutral, opposite 3 reduces damage 5%, PvP only with no arena penalties. Full player and bot bilateral trade, disclosure, counteroffers, confirmations, coins and personal chests. Reputation owner handles sim/play, moment, picture and view integration. Coin owner handles catalog and mob drops. Coordinator owns trade.

## First deliverable

Watch a scripted fighter face a projectile beside a wall. Select the hit and see what the fighter could see, which escape it chose,
what controls it sent and where the simulation put it. Repeat the same fight with one script change. Show both paths and explain the difference.
Run this without a model, a voice client, a production account or an open persistent world.

The first milestone ends when that comparison works for a Rust brain and a saved Luau script.
The longer goal is to improve movement, defense and attacks across ordinary inhabitants, hired guards and research teams.
Keep the existing physics and human control limits as the reference. See [trial design](bot-trials.md) for measurements and examples.

## Stage A — isolate first

Completed foundation: [offline evaluator](../../offline/README.md), [fixtures](../../offline/fixtures.py) and [cases](cases.md).
Keep these as expected outcomes. Connect real trial outputs through a small reader. Do not turn the fixtures into another simulation.
The retired party storage examples now check personal ownership. The voice echo fixture is a future compatibility example only.

## Baseline and constraints

Local `main` and remote `refs/heads/main` matched `f6712be` at inspection. `a3126aa` is an ancestor.
No blanket cherry-pick or separate island merge is necessary. Recheck the base at implementation time.

Evidence | Implication
--- | ---
[Island and network play](../../game/README.md#the-world) | The guide describes over 420,000 square metres of dry land and 602 mobs of 33 kinds. Start with small scenes, then measure full island load.
[Skills](../../game/src/sim/skills.rs) and [race](../../game/src/link/race.rs) | The guide lists 18 skills. `Skill::RACE` selects 15. Preserve the team-best rule and ordinary XP rate.
[World command](../../game/src/bin/world.rs), [Facts](../../game/src/link/facts.rs), [tick trace](../../game/src/sim/trace.rs) | `world run` already accepts `--facts`. Build on the ordered health and item evidence and versioned JSON lines.
[Arena CLI](../../game/src/bin/arena.rs) and [arena library](../../game/src/bots/arena.rs) | The CLI accepts two sides and rotates seats by seed parity. Add matched starts within each seed before claiming a controlled comparison.
[Trial](../../game/tests/trial.rs) and [facts tests](../../game/tests/facts.rs) | Reuse the existing local path through saved Luau, worlds and observations. No paid sessions in baseline tests.
[Network pictures](../../game/src/net/picture.rs) and [fight interpolation](../../game/src/sim/replay.rs) | Visual reconstruction between pictures serves a different purpose from reproducing authoritative inputs.

This is source inspection. It establishes neither performance nor runtime correctness. Preserve the [overnight regressions](research.md#historical-regression-inventory).

## Work order and approval boundaries

Step | Scope and dependency | Evidence required to proceed
--- | --- | ---
1. Establish the baseline | Coordinator records revision, features, fixtures, thread limit and relevant existing test results. Capture unmodified Rust and Luau examples. | Reproducible seeds and a list of prior failures. No balance edits.
2. Explain one fight | Simulation owner extends optional observation at perception, orders, controls and resolution. Add a local timeline reader. | Both actors' timelines explain the wall trial. Trace on/off yields identical actions and results. Missing evidence stays explicit.
3. Repeat and compare | Trial owner extends headless arena and temporary world tests. Add paired manifests, six three-team starts and bounded incident replay. | Repeat from a seed, locate first divergence, compare both script versions and reject mismatched pairs. No production writes.
4. Improve the common controls | Bot owner tests approach, spacing, obstacle clearance, reaction, recovery and group movement. Change one behavior per comparison. | Pass the movement and combat gates in [bot trials](bot-trials.md). Show local and remote views.
5. Give scripts the same choices | Luau and gate owners expose observations, cancellable intentions, outcomes, diagnostics, script versions and attention. | Reproduce the first trial with a script, edit it, replay, restore the old version and preserve current scripts and wakes.
6. Add reputation | Simulation owner can start attribution tests after step 2. Decide the unresolved rules before applying scores. Client owner adds visible sigils. | One authoritative transition per incident, matching views, correct death ordering and damage reduction. Voluntary arena policy explicit.
7. Test combined behavior | Scenario owner runs disposable guard, worker and team scenarios after steps 3–6. | Compare like-for-like fights, include quiet shifts, employer aggression, refusals and a peaceful marked customer. Show actual costs and excluded cases.

The local implementation covers all seven steps. Longer behavior trials and interactive client checks remain separate validation work.
Keep trace writers and combat rules under separate review. Coordinate changes in `bots.rs`, `orders.rs` and `link/script.rs` sequentially.
The same agent can own several roles. No parallel edits to shared files.

## Follow-on work

- [World rules](world.md): passkey identity, in-game creation, linked characters, observation, authorized self-grants and shop operations.
  Use the implemented personal chests, coins and direct trade for exchanges. Employment and wage examples still use synthetic records.
- [Interface](interface.md): compare host adapters only after script-only and text event tests pass. Keep one controller per character.
  BeamSpeak, client transcripts and speech deduplication follow independently. No stage above depends on them.
- [Population](experiments.md): introduce autonomous entrants only after the player approves spend, roster, duration and stop conditions.
  Preserve the historical inhabitants and their right to refuse work. Keep Bram's identity private.

## Safety and handoff

Use disposable directories and local synthetic data. Leave prior saves, the paused watches and old race automation alone.
Do not run a model, reopen a window, change a live save, publish, commit or push under this plan.
Before any save transition, agree on supported versions, test restore on a copy and keep the previous binary and data together.
Stop on cross-world writes, unexplained state divergence, hidden information leaks, double settlement or unbounded event delivery.
Record each stage's revision, seeds, observed failures, checks, outstanding policy choices and next approved scope.
