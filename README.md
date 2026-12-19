# Bellward

Defend a castle alone or with up to two teammates on your local network. Double jump over a raider. Cast a fireball in midair. Dive back into the crowd. A blast can open a path through a cliff or knock a hole in your own wall.

Each wave starts with a voice that breaks the ward. Raiders attack four walls and the houses along their routes. The watch ends when the keep falls or no keeper stands.

[Watch the motion preview](docs/motion.mp4) · [Choose a keeper](docs/bellward.jpg) · [Equipment](docs/equipment.jpg) · [Co-op](docs/coop.jpg) · [Valley map](docs/valley.jpg) · [Bell & Brass](docs/shop.jpg)

The preview uses the game renderer, scripted encounters, close camera angles, a hidden HUD and slow motion. The soundtrack mixes the game’s music and effects. The screenshots show the normal interface.

## Play

[Download Bellward for Windows or Linux](https://github.com/rfhold/bellward/releases/latest).

To build and run from source:

```sh
cargo run --locked -j 6
```

The first build compiles Bevy. Later launches reuse that build. The executable includes the models, fonts, music and sound effects.

Bellward supports Linux and 64-bit Windows. Both versions use a keyboard and mouse. You can play without an audio device. The game captions the voice.

- **Linux:** Extract the `.tar.gz`. Run `./bellward` from the extracted directory. The x86-64 build uses glibc 2.39 or later, ALSA, Wayland or X11, and a Vulkan graphics driver. A source build needs recent stable Rust, Cargo, a C toolchain, `pkg-config`, ALSA, Wayland and xkbcommon development files.
- **Arch Linux:** Install the x86-64 package with `sudo pacman -U bellward-0.2.0-1-x86_64.pkg.tar.zst`. Run `bellward`.
- **Windows:** Extract the ZIP. Open `Bellward.exe`. Use 64-bit Windows 10 or 11 with a current DirectX 12 or Vulkan graphics driver. The game saves settings and your best wave in `%LOCALAPPDATA%\bellward`.

### Your first watch

1. Choose a keeper with left/right. Choose a patron with up/down. Press **Enter** for solo play. Try the Watch veteran and Hearth Mother first.
2. Press **K**. The veteran starts with Melee 2. Press **Enter** for a full-circle Cleave. Press **K** again to return.
3. Walk east to the blue chest. Press **F**. The yellow-striped stall west of the gate sells supplies, equipment and repairs.
4. Press **M** to find the red route from the southern breach. You have unlimited time to explore. **T** recalls you to the courtyard between waves.
5. Press **B** to ring the bell. Intercept the goblins on Mill Road, or guard the gate. Hold **B** while idle to speed up a distant approach. Normal speed returns near danger.
6. Aim down the road. Press **G** to hit the first goblin with a fireball. Keep clear of the flames.
7. Press **Space** twice to jump over the group. Aim into the crowd. Left-click in midair to dive. When the survivors close in, press **Q**.

After the last kill, the ward returns, loose loot goes into your pack and empty chests refill. Damage to structures and terrain persists.

### LAN co-op

Use v0.2.0 on every computer. LAN co-op supports up to three players, one slot for each playable keeper in the roster. Everyone chooses a keeper and patron at the title, then presses **L**.

1. **Host:** Press **H**. Use left/right to select your LAN or Tailscale IPv4 address. Press **Enter**. Give each guest that address and the same six-digit invite code.
2. **Guest:** Press **J**. Type the host address. Press **Tab**. Type the invite code. Press **Enter** to join the host’s valley.
3. **Everyone:** Wait for your whole team to arrive before you start wave one. Press **B** when ready for each wave. For a faster approach, everyone holds **B** while idle. Any player can pause the watch. After defeat, everyone presses **Enter** to retry.

The host wears red, the first guest teal and the second violet. Matching silhouettes help you spot the keepers behind large enemies. Everyone receives loot and spends their own gold, salvage and skill points.

**Full friendly fire applies even between waves.** Armour, guard, parries and dodges still work. Stay out of your teammates’ lines of fire and dive radius. Lightning can jump from enemies to teammates. A powder keg can down the whole team.

To revive a teammate, stand within 3.2 metres with a clear path. Hold **F** for 1.35 seconds to revive the nearest downed teammate. Damage interrupts the rescue. **Grace** at Devotion 2 revives a teammate at the cursor from up to 15 metres away. A revive restores 55% health and grants 2.4 seconds of protection. When the team clears a wave, the ward revives every downed keeper.

Use a trusted LAN. The game sends the code and game traffic without encryption. The host listens on TCP **38246** at the selected address until the party fills, wave one starts, or six consecutive join attempts fail. `127.0.0.1` works only on the same computer. If a connection fails, check the host firewall and Wi-Fi client isolation. Keep the port private. A brief network interruption pauses the fight. A disconnect or any player’s departure ends the shared run.

**Tailscale:** Connect each device to Tailscale. Select the host's IPv4 address from `tailscale ip -4` or the Tailscale app. Enter that numeric address on the guest. The tailnet policy and host firewall need to allow TCP **38246** from the guest to the host. No router port forward is required.

## Default controls

| Input | Action |
| --- | --- |
| WASD, Shift, C | Move, sprint, dodge |
| Space | Jump. Press again in midair to jump a second time. |
| Mouse, wheel | Aim, zoom |
| Left mouse button | Hold to attack on foot. Click in midair to dive toward the cursor. |
| Right mouse button | Guard toward the cursor. Guard just before impact to parry. |
| Ctrl or middle mouse button | Hold to charge a weapon. Release to strike. Guard to cancel. |
| G or mouse forward | Cast a fireball. Hold to repeat. |
| Z or mouse back | Hold to fire the Sun lance laser. |
| Q / E / R / X / V | Use the five actions you assign in Skills |
| 1 / 2 / 3 | Red draught, fire oil, storm flask |
| 4 / 5 | Sky tonic for mana and stamina, powder keg for a blast |
| F | Open a chest, break a pot, trade or ring a nearby bell |
| Hold F | Revive a partner or repair a structure |
| B / T | Start a wave or accelerate a distant march / recall between waves |
| K / Tab | Skills / equipment. Select a row with the arrows or Page Up / Down. Press Enter to learn or equip. |
| M | Valley map. Click to place a waypoint. Right-click to clear it. |
| Esc / F1 | Pause or go back / help |
| F3 / F10 / F11 | Frame rate and seed / mute / fullscreen |

Scroll in to see the keeper’s footwork. In Equipment or the shop, drag across the keeper to turn them. Right-click to reset the view.

The map, equipment, shop and skill screens pause combat for everyone. Open **Key bindings** on the title or pause screen to change 23 gameplay keys. Older profiles keep their saved keys, including the old defaults of **Space** for dodge and **C** for jump. The pause menu also controls music, volume, camera shake and damage numbers. New profiles hide damage numbers.

## Attacks and skills

All three keepers start with both spells. They cost mana and leave your five skill slots free. You can cast either spell in midair before a dive.

- **Sword.** Hold attack for a cut, a backhand and a slam. Every third hit deals 65% extra damage. A full weapon charge takes 0.84 seconds.
- **Jump.** Sprint for a longer first leap. Use WASD to redirect the second jump. The first jump costs 10 stamina, the second 14. A dive after a double jump hits harder across a wider area. If you held attack at takeoff, release it before you click to dive.
- **Fireball.** Each cast costs 16 mana. The fireball bursts on first contact, throws enemies back and sets dry ground alight. The next cast takes 0.88 seconds to recharge.
- **Sun lance.** Each pulse costs 3 mana. The beam gains power as you hold it. It stops at the first target, even a fence or chest. Once that target falls or breaks, the next pulse can reach the next target. Aim at bare bridge planks to shatter the deck. Aim past the bridge to fire across it.

Each keeper starts with three actions and two skill points. A new action takes the first free slot. In **K**, choose a skill with up/down. Press **Enter** to train. Use left/right to select an action. Press a slot key to assign it.

| Skill | Rank 1 | Rank 2 |
| --- | --- | --- |
| Melee | Cleave sweeps a wide arc. | Lunge cuts a path and slams the ground. |
| Alchemy | Pitch traps enemies. | Hold Spray for a cone of fire. Aim with the mouse. |
| Arcane | Bolt chains through nearby targets. | Blink crosses obstacles and leaves a seal. |
| Enchanting | Seal slows and wounds targets. | Nova hits around you and every active seal. |
| Defence | Bash interrupts attacks. | Rally draws enemies and protects all keepers. |
| Devotion | Prayer calls on your patron. | Grace heals or revives at the cursor. |

The veteran starts with Lunge on **R**, the apothecary with Spray and the scholar with Blink. Rank 3 improves the first action in each skill.

## Survive the valley

- **Explore.** Each seed creates a 224 × 224 metre valley with four approaches, hill paths, villages and a river. The light shifts with each siege. Watch for rain at the ford and fireflies at night. Spiders scale roofs and leap at you.
- **Break through.** Aim a fireball or the Sun lance at a tree, cliff, house or fence to clear a path. Raiders can use the same gap. Heavy blows, dives and blasts leave craters. Direct hits on your own walls expose the keep. The map marks damaged houses in brass and ruins in red.
- **Repair.** Hold **F** near a wall, house or the keep’s front gate. Each repair costs one salvage, or four gold if you lack salvage. It restores 36 wall or house health, or 18 keep health. Keep creatures and jump destinations clear of the foundations. **Mason’s labour** costs 15 gold at the stall. It restores 35 keep health, or 55 to the weakest wall at full keep health.
- **Search the ruins.** Between waves, the merchant still trades at the ruined stall. Tap **F** to trade. Hold **F** to rebuild. Bell shrines also work after collapse. A smashed chest gives up its contents once per wave.
- **Lead your shots.** Arrows take time to reach the target. A keeper can intercept one. Wand, censer and Tidefork shots burst on contact and splash nearby targets. Throw flasks and powder kegs in an arc over low cover.
- **Use the terrain.** Lightning electrifies nearby water after half a second. Intact bridge decks stay dry. If a blast shatters the planks, jump across or wade through the river. Fire spreads between trees. Both hazards hurt you too. Broken bridges, pots and charred trunks last until the next run.
- **Trade.** At Bell & Brass, left/right switches between Buy, Sell and Runes. Highlight gear to preview it. **Enter** confirms the transaction. Purchases equip gear immediately. **U** reverses the last sale if you have enough gold and lack a duplicate.
- **Choose a weapon.** Cinderheart ignites a line on the second slam. Tidefork pulls wet targets. Moonspool roots a target every third shot. Pilgrim’s Bell turns a parry into a shockwave. Gear has fixed stats. Duplicate gear yields salvage, which pays for weapon runes.
- **Hold out.** The first ten waves introduce twelve enemy families. A boss arrives every fifth wave. The watch continues with harder combinations until defeat. Press **Enter** to retry the valley after defeat.

## Seeds and records

Press **N** at the title to roll another valley. To revisit a seed from the pause screen:

```sh
BELLWARD_SEED=738492 cargo run --locked -j 6
```

Bellward saves settings and your best wave in `$XDG_STATE_HOME/bellward/profile.txt`, or `~/.local/state/bellward/profile.txt` by default. `BELLWARD_HOME` overrides the profile directory. Each run starts fresh. If you close the game, the run ends.

## Development

```sh
cargo fmt --check
cargo clippy --locked --all-targets -j 6 -- -D warnings
cargo test --locked -j 6 -- --include-ignored
```

The tests run without a display. LAN tests use local loopback sockets. `--include-ignored` adds the extended valley seed check.

[Game rules](src/game.rs), [equipment](src/gear.rs) and [waves](src/siege.rs) drive the simulation. [Valley generation](src/valley.rs) supplies the terrain, routes and navigation grid. [The interface](src/ui.rs) includes the map and shop.

[Bevy](src/art.rs) loads the Blender meshes and [builds weighted skeletons](src/art/rig/bind.rs). The [pose solver](src/art/rig/motion/stance.rs) coordinates the hips, spine, shoulders and limbs. A [ragdoll](src/art/rig/ragdoll.rs) takes over on a fall. Each client draws its own [weapon trails](src/art/effects/action.rs) and [chain links](src/art/ordnance.rs). It also simulates [debris](src/art/rubble.rs) and applies the [weather](src/art/weather.rs) and [HDR effects](src/art/lens.wgsl).

The [LAN host](src/lan.rs) simulates all keepers, [jumps and dives](src/game/aerial.rs), [projectile impacts](src/game/flight.rs) and [destruction](src/game/destruction.rs). Guests send controls and menu choices. All games generate the same valley from the host seed. [Snapshots](src/lan/world.rs) update each guest’s actors, inventory, terrain damage and effects. This build uses protocol `BW05`; it cannot join a v0.1.0 game.

The source tree includes the exported assets. To regenerate them, run these commands from the repository root. Each command overwrites its own exports. The Blender scripts clear their scene, so use separate background processes as shown.

```sh
blender --background --factory-startup --python-exit-code 1 --python tools/actors.py
blender --background --factory-startup --python-exit-code 1 --python tools/village.py
blender --background --factory-startup --python-exit-code 1 --python tools/flora.py
uv run --no-project tools/sound.py
```

The model scripts target Blender 5.3. The audio script uses Python 3.13+, FFmpeg with libvorbis and offline eSpeak NG speech synthesis. Rebuild the game after asset changes.

The [head shapes](tools/heads.json.gz) adapt base mesh and morph data from [MakeHuman / MPFB](https://github.com/makehumancommunity/mpfb2/tree/232321450cb8f1090efb30dd70465c6749dc94d6) under [CC0](tools/heads-CC0.md). The [portrait helper](tools/portrait.py) reads these shapes locally.

Fonts: [Cinzel](assets/fonts/Cinzel-OFL.txt) and [Lato](assets/fonts/Lato-OFL.txt) under the SIL Open Font License. The original [concept](CONCEPT.md), [valley](VALLEY.md) and [shop](SHOP.md) studies preserve early designs.
