# Bellward offline checks

This package covers [Phase A](../docs/bellward/PLAN.md#stage-a--isolate-first) with synthetic observations. It uses Python 3.10+ and the standard library.
Run from the repository root:

```sh
python3 -B offline/test_cases.py -v
```

Run one case by name:

```sh
python3 -B offline/test_cases.py Shop.test_retry
```

The checks compare supplied outcomes with the [offline cases](../docs/bellward/cases.md). They never open a save, contact an agent or advance game time.
Passing tests establish what the evaluator accepts and rejects. Only a future integration run can establish actual game behavior.

## Inputs

[fixtures.py](fixtures.py) contains sample observations and alternative policy names. [evaluate.py](evaluate.py) checks observations and calculates metrics.
[test_cases.py](test_cases.py) supplies small examples inline and exercises the evaluator. A future adapter can translate game results to the same function arguments.
Keep real customer data, transcripts, credentials and saves out of the examples.

Case | Interpretation
--- | ---
Shop | Each sale receipt represents a committed transfer. Retry requests can repeat. A transfer cannot repeat. Compare each party's coins, ore and swords.
Economy | Every row records a positive quantity and a signed supply delta. A snapshot carries prior receipt IDs so cleanup cannot repeat across restore.
Storage | The merchant alone can see and withdraw shop stock through personal chests. Party membership confers no access.
Delivery | A trace describes the policy at receipt. Count new idle turns separately from records, steering and queued reports. Compare recipient-local sequence numbers for gaps.
Reputation | Positive numbers represent red in these examples. Negative numbers denote opposite credit. The sign convention does not settle how opposing credits combine.
Creation | The debit example assumes one rune per successful creation. Compare both starting grants. Keep observer and administrator checks separate.
Benchmarks | Match by seed and start order. A win scores one, a draw half, a loss zero. Average starts per seed, then compare versions within each seed.

Raid comparisons use the same opening stock, customer schedule, travel distance and threat within each scenario.
Subtract the no-guard outcome from each hire option. Report net coin receipts after wages, goods lost and downtime in seconds separately.
Quiet shifts expose the cost of protection without a raid. A third scenario changes the aggressor to the employer.
The report records alarm time, guard arrival, pursuit and refusal. The sample outcomes make no prediction about guard effectiveness.

Latency samples measure milliseconds to a meaningful reply. Use the median and nearest-rank 95th percentile.
Divide cost in cents by summed active mind-hours. Do not use wall time alone for concurrent minds.

## Failure controls

`Shop.test_retry` injects a duplicate sale. `Delivery.test_followup` drops the substantive reply after an acknowledgment.
`Economy.test_wage_as_sink` removes a wage from the total while the reported balance agrees with the error.
Each test requires a specific rejection. An unrelated exception or silent acceptance fails the suite.

The fixtures use simple sequences and final observations. They cannot prove atomicity under real concurrency, speech delivery latency, pathfinding, host compatibility or storage durability.
Keep unresolved policy variants visible until the player decides them. No automatic migration or live run follows this suite.
