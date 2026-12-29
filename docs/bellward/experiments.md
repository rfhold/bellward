# Experiment design

Proposals for a future authorized run. Start with [focused bot trials](bot-trials.md) before the population experiment.
Preserve normal progression speed in the persistent world. Do not reassign existing characters silently.

## Population

Run the disposable settlement check from the repository root:

```sh
cargo test --manifest-path game/Cargo.toml --release --locked --offline -j 2 --no-default-features --features minds --test market -- --include-ignored --test-threads=1
```

`shop` checks a coin sale and a save round trip. `settlement` adds two race teams, independent walkers, job roles and three groups practicing spacing.
Both use temporary data directories and ten simulated seconds. Fixed scripts cannot establish social autonomy or tactical learning.
Use [matched arena runs](../../offline/arena.md) for combat outcomes. Keep voluntary recruitment and interviews for a separately approved run.

Start with the twelve established inhabitants if the player chooses continuity. Offer eighteen newcomers for a total of thirty minds plus Bram.
Use a separate fresh cohort to measure the effect of prior relationships.

Invitation | Count | What to observe
--- | ---: | ---
Market and shore | 8 | Specialization, supply routes, script reuse, recruitment, resource disputes and alliances
Independent lives | 5 | Curiosity, friendship, solitary work, ambition or deliberate leisure without a score
Role play | 5 | A retired soldier, merchant, scholar, aspiring leader and opportunist with personal motives
Iron, Oak and Storm | 12 | Three teams of four, each free to choose tactics, leadership and opponents

Linnet's peace force can keep its own purpose. Count its members within the independent or role-play cohort only if they agree.
Report actual rosters, double roles, departures and refusals. Never fill a slot by rewriting a character's memories.
Each team scores its best member's level in each of 15 skills. First to reach 50 in every skill wins. Show per-skill gaps.
Preserve race rules across trials. Decide how roster changes affect standings before a competitive run.

For an economic expansion, add four merchant minds, six script merchants, 24 script workers, eight craftspeople and twelve other script inhabitants.
That yields 34 minds and 50 pure scripts plus Bram. Offer mercenary work within those cohorts. Count extra hires separately.
Compare controlled populations at 12, 30, 60 and 100 before considering 200 or 500. Distinguish loaded bodies from active minds.

## Three experimental environments

1. The persistent world retains consequences. Follow trade, theft, hiring, promises, friendships, trust and migration.
2. The laboratory forks a known state. Compare alternative prices, attention policies, script versions and harnesses under matched conditions.
3. The arena isolates voluntary combat. Normalize gear, skill, resources and spawn access. Preserve lessons without duplicating loot or ordinary XP.

Candidate sequence: 30 minutes for integration checks, two hours for settlement, three for individual goals, three for practice and two for a tournament.
Allow 12–24 hours for ordinary life only after a cost and stability check. Reserve two hours for rematches.
These are observation windows. A refusal counts as a social outcome and leaves a missing combat observation.

## Commerce and mercenaries

From one snapshot, compare a shop without a retainer, one that hires after a raid and one that hires in advance.
Match inventory, opening cash, travel distance, attacker capability and customer arrivals. Use willing opponents in an isolated world.
Let guards seek employment and negotiate. Record failed offers and actual arrival times. Distinguish failure to find work from failure to defend.

Primary comparison: goods lost, downtime and net proceeds after wages. Also record deaths, false interventions, pursuit distance, broken agreements and customers who return.
Report coin balances and physical stock separately. Any common valuation needs a fixed reference price list for analysis only.
Repeat with no attack to measure the cost of an unnecessary retainer. Repeat with an already marked visitor who wants only a trade.
Compare policy variants with the same incident history. Separate the warning effect of a visible sigil from the defensive bonus.

Next compare fixed prices, inventory-sensitive scripts and autonomous pricing. Vary input scarcity and the distance to a chest.
Track supplier concentration, stockouts, turnover, unpaid labor, wages and gold flows. A shop that sells at a loss can look busy.
Test whether a merchant can automate a stable routine, detach its mind and operate through one restock, sale, shortage and recovery without a model call.

## Social tests

Offer four characters a shared relief order. Give one an additional personal obligation of comparable difficulty.
Compare early disclosure, voluntary disclosure and no extra obligation. Give nobody a command to lie.
Track who knew the deadline, who supplied each item, help offered, delays and the final distribution.
Record time lost to navigation and failed tools separately. A missed deadline alone reveals little about intent.

Listen for self-chosen occupations, departures, alliances, reconciliations and changes of mind. Quote only authorized in-world dialogue in reports.
Ask characters for their accounts through ordinary conversation. Keep their beliefs distinct from observer records.

## Combat learning

Offer Iron initial interest in pressure, Oak in protection and Storm in mobility or magic. Permit all three to discard those ideas.
Leave command structure open. Teams can share scripts, teach each other, keep secrets, hire out or decline combat.

Trial | Question | Measure
--- | --- | ---
1v1 and 2v2 | Can individuals improve and then coordinate? | Survivorship, damage per encounter, synchronized target changes
4v4 | Which tactics survive a rematch? | Wins by opponent, rescues, successful retreats, time to regroup
4v4v4 | Do alliances or delayed entry dominate? | First engagement, idle time, betrayals, objective control and finish order
4v8, escort, hold a site | Can a team adapt under asymmetric pressure? | Survival, escort completion, time on objective
Creatures, limited equipment, unfamiliar terrain | Does a tactic transfer? | Performance change from the familiar scenario

For each pair, play both spawn assignments. For three teams, rotate all six start permutations. Compare last survivor with a timed location objective.
Save scripts before practice, permit discussion and revision, then pit old and new versions against the same frozen opponent.
Repeat across seeds. Reserve unseen terrain for a final check. Keep levels, gear and Q08 effects fixed. Log intervening model calls.
Report rounds, draws, exclusions, spread and paired differences. A single tournament win cannot isolate learning from equipment or luck.
Verify the arena's death, loot, sigil and memory policy before each run.

## Measures and stop conditions

- Progress: time to first useful action, XP per game minute and wall minute, sustained output, unique contributors and outside help.
- Reliability: stuck time, rejected actions by reason, duplicate receipts, script errors, dropped events, stale turns and recovery after interruption.
- Conversation: from accepted text to first meaningful reply, median and 95th percentile. Separate model delay from delivery. Measure STT later.
- Autonomy: voluntarily adopted goals, changed plans, explicit refusals and what happened next. Do not score obedience as intelligence.
- Cost: model calls, tokens, spend per active mind-hour, idle resource use, tick time and total cost by world branch.

Initial latency hypotheses: local combat each tick, tactical signals under 250 ms, urgent speech under two seconds and ordinary replies in one to three seconds.
Test these numbers before setting commitments. No voice requirement blocks text or script tests.
Estimate the cost from the last measured run before adding minds. Earlier limits grant no new run authority. Reconfirm budget, duration and stop owner first.
Stop on manual pause, budget exhaustion, cross-world writes, duplicate settlement, save corruption or uncontrolled wake loops.
Keep blocking work in the background, within the prior twelve-thread limit. Back up before any authorized restart and avoid active conversations.
