# Matched arena trials

Run these commands from the repository root. Use local scripts approved for the trial.

```sh
cargo build --manifest-path game/Cargo.toml --release --locked --offline -j 2 --no-default-features --features minds --bin arena
arena=game/target/release/arena
results=$(mktemp)
"$arena" trial offline/wall.json > "$results" &&
  "$arena" replay "$results" &&
  python3 offline/arena.py "$results"
python3 offline/arena.py "$results" --timeline | less
python3 offline/arena.py "$results" --hit 1 | less
```

Use `offline/wall-rust.json` to change only Rust defense or `offline/three.json` for three Rust sides.
For eight seconds of team play, use `offline/squads.json` (two pairs) or `offline/trios.json` (three pairs).
Both use seed 829 and switch the first fighter's controller while keeping the healer and opposing teams fixed.
The original `arena fighter swordsman 10 731 30` form still runs two sides.

In `wall.json`, `hold.luau` waits in place. `roll.luau` requests a perpendicular roll for moving threats and rolls away from stationary hazards when `danger(0.5)` detects a threat and stamina permits.
The seat swap reverses which flank faces the wall.
Compare the same `seed`, `start` and `tick` across branches in `--timeline`.
Find the first change in `pad`, then compare `decision.view.spells`, `decision.orders`, `at` and `touches`.
Each branch counts hits separately. A successful escape can shift or remove a hit.

For a worked example, select seed 731, start `[2, 1]`, actor `side-1-1`.
In the saved script trial the bolt deals 17 damage on tick 39 in both branches.
The first different controls arrive on tick 40, based on observation tick 27.
The new script rolls along `[0.30, 0.95]`, the flank marked `wall_clear: false`.
By tick 50 it has moved about 0.37 metres while the old script holds position.
The roll came too late to prevent the bolt hit. The other flank tests clear,
but this pair does not establish what would happen on that path.

In the Rust example with the same start, both branches take the bolt on tick 35.
On tick 40 the baseline rolls toward the clear flank and the defense variant
reports `too_late` and keeps walking. Compare the later contacts separately.
These observations depend on the build. Check the timeline again when policies change.

Each plan sets a scene, sides, distinct seeds, `"starts": "all"` and a limit of 1–480 simulation ticks.
Sides contain one to eight human roles each. Their one-based indices identify teams.
Each seed runs both duel orders or all six three-team orders.
The first member of side one changes policy between `old` and `new`.
Role, gear, skills, default `Temper`, opponents and seat assignments stay fixed within each pair.
Use `{"rust":"fighter"}` or `{"luau":{"file":"hold.luau","version":1}}`. Paths resolve beside the plan.
Scripts start with empty state, fresh lives and a single saved version.
The `variant` form in `wall-rust.json` sets any of `defense`, `spacing` and `attacks` on the subject.
The script adapter tracks one rival, so Luau trials require duels.
`wall` places two people beside the inn. `field` uses the seeded arena.

Each JSON line contains one branch, build and balance fingerprints, seed list, fixture, spawn manifest and input tape.
Keep the executable and original scripts separately. Fingerprints identify local inputs and provide no authenticity guarantee.
The runner records with one worker and repeats with two workers and sampling disabled.
Small fights use the normal serial path below 16 bots.
It then replays the serialized controls from spawn without calling the controllers.
Replay checks the same executable, initial state, each tick's combat state and events, and final score.
It cannot verify controller metadata, fallback reports or elapsed time.
Mid-fight restore is unsupported. A failed command invalidates the batch. Discard partial files.

The timeline joins names and initial lives with decisions, controls, resulting poses and contacts.
Only the first actors of sides one and two have decision samples. A missing sample or reason appears as `null`.
Use `--hit 1` for five seconds before and three after each branch's first damaging tick, clipped to available frames.
`full_window: false` marks a clipped window. Exclude it from comparisons that need all eight seconds.
Branches without that hit produce no rows. `decision.tick` names the pre-step scene; `tick` names the resulting step.
Tick one applies the first controls. `wall_us` measures recording time separately from simulated seconds.
It includes first-run initialization, so branch totals cannot isolate controller cost.
The summary reports the first tick where controls or state differ. `null` means no observed difference.
Totals include all runs. Timeouts count as draws.
The paired score excludes entire seeds with controller faults or fallback.
It averages side one's scores over starts per seed, then reports the mean and range of new minus old.
Wins score one, draws half and losses zero. Small examples check the harness; they cannot establish policy quality.
