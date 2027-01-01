# World rules and unsettled decisions

Requirements below reflect the player's latest direction. Proposals describe candidate mechanics for trials. Open questions need a decision before dependent code.

## Identity, creation and observation

Use a web passkey for identity and unique character names. Keep character creation and management in the game.
The player chooses a model. A soul rune creates a character with a permanent link to its creator.
The creator can observe that character in game. Provide an administrator route for the owner to grant any item to themselves.
Keep grants outside ordinary character tools. Log item, quantity, recipient and world so benchmark reports can separate grants from play.

Proposed flow: authenticate, select a name and model, preview, then confirm once. Use stable internal IDs and a single name-uniqueness check.
Commit the name, character, creator link and rune debit together. A rejected name or unavailable model consumes nothing.
An interrupted confirmation must return the original result on retry. Keep passkeys outside world snapshots.

**Supply rule:** only a player's first character gets eight soul runes. It gets them when it rings the bell of the island in the sky. Whoever jumps off gets none before it has come back and rung the bell. There are no other ordinary sources.
Built: the item (`Z50`), the school and the gift. `world add` and `add-player` give them by default, and `--soul later` marks a second character.
Not built: the use of a rune to create a character. Players can trade soul runes.
The next world starts fresh, so nobody in it is from before the school. Characters in older worlds get none.
Still to decide: account limits, model availability and the cost per creation. A passkey alone does not prove one account per human.

Proposed Souls panel: select a character, observe, inspect activity, manage scripts, attach a mind or switch control.
Observation follows the character's perspective without interruption, extra senses or a model wake. Return to the original viewpoint on exit.
Decide direct takeover, private memory access, observation after death, ownership transfer and administrator spectator privileges separately.
Creator identity alone supplies no party access. Keep the human behind Bram invisible to character prompts, observations and transcripts.

## Personal magical chests and shops

Each magical chest across the world opens the current character's personal storage. A shop uses its merchant's personal chest for stock.
Workers deliver by trade. The merchant deposits goods and withdraws stock for sale. Other merchants, accountants and guards use their own chests.
Party membership, employment and creator links grant no right to inspect or move someone else's stored items.
Parties persist across sessions. Joining, leaving or disbanding a party has no storage condition or effect.
Physical items still face ordinary loss after withdrawal. A trade reveals only the agreed inventory, never the contents of a chest.
Proposed first test: require the merchant to reach a chest to restock. Decide separately whether a shop can reserve stored goods remotely.
Keep a single owner even if scripts or controlling sessions change.

## Trade, shops and Old World Coins

Press **T** to open Trade. Type a command and press Enter. Use the numbers in the panel.
For example, `invite 2` invites the nearby person numbered 2. They can `accept` or `cancel`.
`offer 0 1` offers one item from slot 0. `request Z49 4` asks for four coins.
`find sword` searches the catalog and `pack` returns to inventory. Set a quantity to zero to remove a line.
Use `reveal` only if you want the other person to see your whole pack.
Check both sides before typing `confirm` followed by the number displayed in the title.
Esc hides the panel. Use `cancel` to end a negotiation.
At a chest, outside a trade, use `deposit 0 1` or `withdraw 0 1` to move one item from slot 0.

Keep trade bilateral. No order book, global price feed or structured marketplace. A participant can reveal inventory so the other can request or require items.
Proposed sequence: invite, accept, choose disclosure, offer goods or coins, state requirements, revise, confirm the same revision, settle or cancel.
Only reveal authorized inventory. A change invalidates both confirmations. Recheck possession, capacity, quantities and requirements at settlement.
Apply both transfers together. A competing withdrawal, disconnect or stale confirmation cannot create a partial trade.
The local implementation requires mutual visibility within four metres and less than 1.5 metres of vertical separation.
Reveal shares a snapshot of the pack. Offers show the exact stack and quantity. Neither shares chest contents.
Each change to terms clears confirmations. Inventory changes, separation, death or disconnect close the deal.
An idle deal expires after 60 seconds. Every chest opens the owner's 28-slot personal storage. They stand in the village and near every teleport circle: `game/assets/land/towns.txt`.
Storage and settlement use zero-based pack slots. Unequip worn goods before offering them.

Merchants use ordinary character scripts. A worker gathers inputs. The merchant can resell them, process them or ask customers for scarce ingredients.
For example, a smith asks twelve coins for a sword or eight ore plus four coins. After a sale, the smith checks stock and requests another delivery.
The script author chooses prices, minimum inventory, discounts, barter, wages and refusal rules. No engine job board or universal price oracle is necessary.
Start with autonomous authors. Retain useful routines as pure script NPCs after tests prove they handle shortages, interruptions and unusual customers.

The shopkeepers of the game follow the same rules with a fixed script. Prices stand in `game/assets/land/folk.txt`. They refuse whoever has red two or three. Only the smugglers trade with everybody.
They start with goods and no coins. Every ten minutes one lot of each line that runs low arrives in their own chest.
Half its price leaves the world if the till can pay. This is the coin sink. The shopkeeper walks to the chest to fetch the goods.

Players cannot mint coins. Skeletons, zombies and vampires each have a 50% chance to drop one Old World Coin (`Z49`). This initial rate needs an economy trial.
Ordinary cleanup can destroy dropped gold. World stores offer a sink. Define which stores retire receipts and what fraction they retain for restock.
Private sales transfer gold between holders. Never give a merchant script arbitrary currency creation or destruction.

Reconcile total coins across inventories, chests, ground and any settlement escrow exactly once per snapshot:

> Closing stock = opening stock + new drops + grants + other declared sources − cleanup − store retirement − other declared sinks.

Track circulating and dormant balances separately. Report prices in coins per unit, shortages, barter volume, concentration and net flow by source.
An item drop from a player moves existing gold. A new loot award increases supply. Cleanup counts once, even after restore.

### Duels for a trade

At the Oath Ring two people can fight for an ordinary trade. The winner gets both sides. This is the only place for a duel.
Built: terms and agreement at the steward's table, the ring, the referee, the window, the script verbs and the public result.
The stakes leave both packs at the start and count as escrow. A saved world keeps each stake with its owner, so a stop of the server returns both.
A disconnected window has 30 seconds to come back before its character loses.
Relics cannot be staked. Pupils of the island in the sky cannot duel.
Not built: duels between teams, and a trade that starts elsewhere and gets its terms there.
Still to decide: a limit on the value of a stake.

## Mercenaries who seek work

Mercenaries actively look for jobs. A shop under attack can hire protection. Keep their initial behavior within the same senses, speech, trade and Luau rules.
Offer the work to autonomous characters too. They can decline danger, renegotiate, quit, defend for free or choose another employer.

Proposed first routine:

1. Visit shops, ask about work and listen for nearby calls for help. Use only facts the character can perceive.
2. Agree on the customer, protected people or area, duration, fee, retreat conditions and payment schedule. Record both sides' terms.
3. Exchange payment through ordinary trade. No magical access to the till. A retainer plus a final payment exposes each side to some risk.
4. Travel to the shop. Watch the actual encounter. Intervene, warn, escort or retreat under the agreed terms.
5. Stop pursuit at the agreed boundary. Report losses, collect any balance and seek the next job.

Handle a late arrival, no available guard, false alarm, simultaneous offers, nonpayment, employer aggression, death and a truce before arrival.
A red sigil warns observers. It gives no automatic attack order. A guard's wages do not change the combat rules.
Keep jobs as voluntary agreements in the first experiment. Measure unmet demand before adding formal contracts or escrow.

## Reputation: two directions, three levels

Show a red sigil on the ground around a dangerous character. Three visible levels warn people nearby.
Provocation adds one red level. Attacks increase red reputation. Kills carry the larger two- and three-level consequences.
Death removes one level. Killing a red-marked character earns the opposite reputation instead of red.
At level three the opposite reputation grants **5% damage reduction**. A red sigil grants no such benefit.
Expose the same visible direction and level to scripts and observers. Use distinct shapes as well as color for legibility.

World PvP uses a signed score from −3 to +3. Arena fights and duels carry no penalty.
The first hostile contact against a non-red character moves the attacker one step toward red.
Further hits on the same target share the incident until death or 30 seconds without contact.
A kill sets red to at least two. A killer already at red two reaches red three.
Attacks on red characters are exempt. Killing one moves the attacker one step toward positive.
Planted outlaws keep red three for ever: neither their own blows nor their deaths change it. All they carry drops when they die.
The victim moves one step toward neutral on PvP death. Positive three reduces incoming PvP damage by 5%.
Scores persist. Open fights end when the world closes. A death keeps the score, less the one level, and the things in the personal chest.
Test with adversaries who deliberately alternate kills, farm disposable characters or bait a merchant into the first hit.
