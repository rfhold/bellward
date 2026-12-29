# Offline acceptance cases

These examples use fictional records, no game process and no model calls. They specify observable outcomes, not a save schema.
The first isolated implementation can turn the arithmetic and event traces into test data. Keep the policy questions as separate alternatives.

## A. A shop under attack

Prepare three copies of a shop with 100 coins, four swords and a worker with eight ore. The customer has twelve coins.
A mercenary seeks work. The shop offers six coins per shift. Give the merchant and guard separate parties.
No guard needs access to shop storage. The control copy has no guard. In the second copy, help starts after the alarm.
In the third, the guard takes the shift before the attack. Keep the raid input identical.

Step | Input | Expected evidence
--- | --- | ---
1 | A customer reveals twelve coins. The smith offers one sword for twelve. | Each observes the same revision. Neither learns hidden inventory.
2 | The customer accepts. The smith changes the terms to four coins and eight ore. | Old consent expires. Missing ore prevents settlement. Both balances stay unchanged.
3 | They return to twelve coins and confirm. A duplicate final confirmation arrives. | One sword moves. The shop has 112 coins and three swords. The customer has one sword and zero coins.
4 | The worker trades eight ore to the smith. A guard accepts the early shift and receives six coins. | The shop has 106 coins, the guard six. Only the smith can store the ore in the smith's chest.
5 | A visitor with a red sigil approaches, pays peacefully elsewhere and leaves. | Observers see a warning. The game supplies no compulsory attack. Record any decision to intervene.
6 | A different visitor attacks the smith. The shop calls for help. | Record first damage, alarm, guard decision, arrival, goods lost and end of danger separately.
7 | The attacker retreats or negotiates. | Record pursuit, restraint, wages and refusal. Preserve outcomes even if they contradict the employer's wishes.

Check the control and late-hire variants with their actual payments. Do not assume the guard wins or the attacker has a specific motive.
Run a second raid with the employer as aggressor. A wage cannot identify the guilty party.

## B. Conservation and custody

Start an independent ledger at 112 coins. A skeleton awards seven new coins. A zombie awards three. A vampire awards five.
The total reaches 127. A private sale of twelve and a wage of six change no total.
A store retires nine coins. Four fall to the ground. The total stays at 118 until cleanup destroys the four. Expect **114**.
Restore once before cleanup and once after it. Both continuations must end at 114. A duplicated loot receipt cannot add seven more.

The merchant deposits one sword. Check the same personal balance at two magical chests across the map.
The merchant can withdraw it once. Workers, party mates and outsiders cannot see or withdraw the stock.
Disband the party with stock still in storage. The merchant retains it. Repeat after a script replacement.
Drop a sword between two parties. A third character can take it. Neither party has automatic protection.

## C. Mind delivery

Trace | Expected result
--- | ---
Direct question Q1, duplicate Q1, acknowledgment R1, substantive reply R2 | One question reaches the recipient. The asker receives both distinct replies. Deduplication uses identity, not text.
Idle worker, routine deposit, ten more deposits | Preserve the totals. Zero model turns under a record-only policy.
Busy character, urgent warning, ordinary report | Steer if available or queue once. Preserve order and report delivery delay. No simultaneous writers.
Manual pause, reconnect, next local day | The manual pause survives. No replay wakes the character until explicit resumption.
Voice transcript and chat echo with the same utterance ID | One conversational event. A second utterance with identical text remains distinct.
Trade commit, crash before acknowledgment, replay | Read the original receipt. Never reissue payment blindly.
Fork during a party discussion | Replies and cursor progress in one copy cannot reach the other.
Two claimants, one plant | Exactly one inventory gains the item. Only its owner receives success.

## D. Reputation decision table

Use the [open questions](world.md#reputation-two-directions-three-levels) before assigning exact intermediate scores.

Input | Fixed expectation | Still open
--- | --- | ---
Neutral provokes once | Red level one | What game event constitutes provocation?
Red three provokes again | Visible level stays at three | Does a new incident extend anything?
Red two dies | Red one | Does death also reduce opposite credit?
Neutral kills a red-marked target | Opposite credit, no red kill penalty | Credit quantity and treatment of earlier defensive hits
Opposite three receives 100 unmodified damage | 95 damage | Modifier order for armor, barriers and fractional damage
Neutral attacks, then kills an unmarked target | Red warning up to level three | Which act adds two or three? Do they stack?
Work stroke beside a customer | No hostile hit from a work stroke | Separate deliberate combat from the work action

Record the victim's mark before death removes a level. Include the red-one victim, whose mark disappears at death.
Run rapid attacks, two helpers, delayed spell damage, friendly fire and repeated reciprocal kills as separate cases.

## E. Creation and observation

Two accounts request the same normalized name. Expect one winner and no lost rune for the other.
Retry one confirmation after connection loss. Expect one character with one creator, the selected model and a single debit.
Run both starting-grant policies on paper before adopting one. Track primary accounts separately from rune-created descendants.
Compare identical script traces with and without a spectator. Expect equal simulation state and no extra inference.
Reject an ordinary character's request for an administrative grant. Record an authorized self-grant separately from ordinary sources.
