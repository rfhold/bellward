# Bellward

> Original design study. See the [player guide](README.md) for the current game and controls.

Working title · Single-player · Bevy · 3D top-down castle defence

**The bell can mend the ward. It cannot mend the gate.**

You are a human keeper of the last pass. Beyond the causeway something is learning the words that undo your protection. Each time it speaks, the bell answers one note lower.

## One night in the valley

The castle sits at the centre of a valley. The ward protects the whole valley. Roads from four breaches converge at the castle gate. The keeper can fight at a distant ford, cut across the ridge or make a last stand at the gate.

See [The valley](VALLEY.md) for map generation, the minimap, the shop, environmental combat and example waves.

1. **Prepare.** The minimap reveals the next breach. Visit the shop, search for loot and choose where to intercept the enemy. Ring the bell from any road shrine when ready. No timer.
2. **The voice speaks.** “Stone remembers every hand that built it. I remember how they died.” Each syllable cracks another panel of the ward. The first crack marks the breach. Give the player time to move; pair the voice with captions and visible warning lines.
3. **Hold.** Intercept attackers before they reach the inner gate. Some hunt you, some rush the gate, others make ground unsafe. Sword swings, thrown bottles and spells all follow the cursor. A heavy hit can interrupt a wind-up.
4. **Recover.** The final kill sends a pulse back through the fallen glass. Shards rise and knit into the full ward from the start of the wave. The pulse refills chests and returns unclaimed enemy loot to the bench. Gate damage persists. Spend salvage on repairs or sell it for gold.
5. **Escalate.** Every fifth wave brings a named foe. After the first siege, continue into harder combinations. If you fall or the gate breaks, the run ends. For early testing, reset power each run and keep a record of the best defence.

### A choice worth testing

The troll is lifting its club over the gate. Three goblins are halfway through a flank. You have one flask of binding pitch. Throw it under the goblins and try to parry the club yourself, or root the troll and take the goblins down with a sweeping cut. Both should work. The sound of splintering wood tells you when you chose too late.

## Build a keeper

Choose a human background for starting stats and kit. A watch veteran starts with a shield and high **Vigour** (health and stamina); an apothecary with flasks and high **Dexterity** (handling and recovery); a bell scholar with a focus and high **Will** (mana and resistance to curses). Everyone can learn any skill. Give a skill point after each wave. Try three ranks per skill first.

| Skill | Rank 1: equipment + action | Rank 2: technique | Rank 3: signature |
|---|---|---|---|
| Melee | Longsword · sweeping cut | Riposte after a timed block | Greatsword · advancing whirlwind |
| Alchemy | Flask belt · binding pitch | Mix fire oil to ignite pitch | Retort · brew a duplicate of the last flask |
| Arcane | Wand · piercing bolt | Blink through a target | Forked staff · chained lightning |
| Enchanting | Rune hammer · inscribe a weapon | Move a rune onto a patch of ground | Linked seals · echo a hit between two marks |
| Defence | Kite shield · shove | Brace to intercept missiles | Tower shield · plant temporary cover |
| Devotion | Censer · swear an oath and pray | Earn favour through the oath | Relic · invoke a miracle |

**Devotion:** choose one patron per run. The Hearth Mother rewards standing between an enemy and the gate; her miracle shelters an area. The Ferryman rewards finishing marked foes; his lantern pulls spirits into solid form and drags living enemies with them. The Storm Saint rewards interrupting attacks; his thunderclap knocks a crowd back. Make every patron useful against every family.

**Loot:** common salvage, occasional equipment, distinctive monster parts. A spider silk rune on a sword slows the last enemy struck; on a shield it snares a blocked attacker. Show both outcomes before socketing. Let players salvage gear they lack the skill to wield. Test one socket per item to keep comparisons quick.

**Equipment:** [Bell & Brass](SHOP.md) sells distinct pieces of gear. A steel breastplate protects better than a worn coat. A few special items change how a skill works. For example, Cinderheart turns two consecutive melee slams into a line of fire that ignites trees.

**Default controls:** WASD move, mouse aim, left click weapon, right click guard or focus, Space dodge, Q/E/R equipped techniques or prayers, 1/2 consumables, F interact, Tab gear, Esc pause. Allow rebinding. Show range and landing point while aiming a flask. Keep movement independent of facing.

## Enemies as tactical problems

| Family | First encounter | Variation |
|---|---|---|
| Goblins | Runners slip past the player | Shield pack protects a sapper |
| Zombies | Slow bodies clog the approach | Bloated corpse leaves a toxic patch |
| Skeletons | Archer forces lateral movement | Pikeman pins a lane |
| Demons | Horned charger telegraphs a straight rush | Cinder fiend leaves a burning trail |
| Dragons | Siege boss sweeps the courtyard with breath | Frost elder freezes safe routes |
| Vampires | Duelist heals on contact | Countess disperses into bats and reforms behind you |
| Ghosts | Phase through cover, solidify to strike | Bell thief silences one marked area |
| Trolls | Club brute winds up a gate smash | Stoneback exposes its weak side after a miss |
| Serpents | Coil before a lunging bite | Spitter paints a venom arc |
| Spiders | Web patches slow movement | Brood carrier drops breakable egg sacs |
| Scorpions | Raised tail warns of a delayed strike | Burrower leaves a moving dirt ridge |
| Wyverns | Two-legged flier dives along a shadow line | Barbed tail fires a fan on takeoff |

Introduce one unfamiliar warning at a time. Increase pressure by pairing roles, staggering entrances and changing approach angles. Cap simultaneous heavy attacks. Every airborne or spectral enemy must give a melee keeper a reachable punish window.

## Visual and sound direction

Use flat colours and broad facets. One pale replacement stone or a crooked roof plane gives a house character. Keep grass and roads quiet. Repeat the bell shape on the gate, buckles and ward anchors.

An orthographic camera follows the keeper at a fixed angle about 60° above the ground. North stays up. Fade roofs and tree crowns that hide the keeper. Keep a contact shadow beneath every actor. Use sea-glass teal for the ward, amber for fire, violet for ghosts and madder red for the keeper. Mark hostile attacks with a broken outline. Duck music for the voice; give the bell a slightly cracked overtone.

**First studies:** [Gate](concept/gate.png) for the breach, [Defenders](concept/defenders.png) for gear, [Bestiary](concept/bestiary.png) for silhouettes. The [valley studies](VALLEY.md) supersede their surface detail and camera framing.

**Modeling workflow:** block out the valley and combat ranges in Bevy first. In Blender use metre scale, modular wall sections and shared flat materials. Export glTF binary (`.glb`) with named animation clips and gear attachment bones. Test one keeper, one goblin and one wall at actual play size. Check silhouettes in greyscale, weapon reach, foot contact, pivots and facing after import.

## First playable experiment

One valley, one human, sword, shield, fire oil and a shock wand. Include the shop, map, loot, repairs, ward restoration, a captioned voice cue, loss and instant restart. Use the five encounters in [The valley](VALLEY.md).

**Playtest question:** can a new player read the next breach, choose who to stop, and explain why the gate took damage? Expand the skills and roster once those answers are clear.

**Open decisions:** run-based or persistent character growth; how much fortification building to allow; whether the voice belongs to a distant enemy or something imprisoned inside the castle.
