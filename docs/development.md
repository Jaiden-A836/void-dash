# Developing Void Dash

Use a Rust toolchain with Cargo and a desktop session for the game window. Run commands from the repository root. The project draws its artwork and generates sound effects in code, so a checkout contains the assets needed to play.

```sh
cargo build --locked
cargo test --locked
cargo run --release --locked
```

The repository tracks Cargo.lock to pin dependency versions. Run `cargo test --locked` to check platform collisions, boss rotation, damage, and retries without opening a window. The [gameplay tests](../src/tests.rs) use silent audio. Use the playtest below to check input, graphics, and sound.

## Following a frame

Start in [main.rs](../src/main.rs). The main loop calls `Game::update` and `Game::draw`. During play, `update_play` processes the player first, then spawning, enemies, projectiles, orbiting blades, pickups, and effects. It removes dead enemies before checking for a wave clear.

If the upgrade screen fails to appear, inspect both `to_spawn` and `enemies`. The spawn queue and the arena must both be empty. The free card starts the next wave. A bonus purchase refreshes the offers and keeps the shop open.

| To change | Start here |
| --- | --- |
| Combat input and melee | [main.rs](../src/main.rs) — `update_player`, `slash`, `parry` |
| Ranged hit detection, timing and mastery | [weapons.rs](../src/weapons.rs) — `attack`, `shoot`, `entry` |
| Card ranks, rarity, links and prices | [progression.rs](../src/progression.rs) — `catalog!`, `LINKS`, `pick_choices`, `forge` |
| Enemy selection and boss timing | [foes.rs](../src/foes.rs) — `start_wave` and `spawn` |
| Character poses and scenery | [art.rs](../src/art.rs) — `draw_figure` and `draw_backdrop` |
| Slash arcs and shockwaves | [vfx.rs](../src/vfx.rs) — `Fx` and `draw_fx` |
| Sound effects | [audio.rs](../src/audio.rs) — `Audio::new` and `Audio::play` |

## Balancing a build

Add each card once in the catalog. Its variant indexes the rank array, and a cap of zero permits unlimited ranks. Keep at least three uncapped, universally eligible cards so the shop can always fill a hand. Use `rank` at the combat hook and list pair bonuses in `LINKS` so cards can preview them. Weapons and cards reset with `Game::new`.

## Manual playtest

1. Start a run, jump twice, land on a platform, and hold S to drop through it.
2. Aim above the player and dash. Check that the dash follows the cursor and that the sound plays.
3. Pause with P. Confirm that enemies stop moving and resume with Esc. Reopen the menu and click Quit to Title. Start a fresh run and check that the score and loadout reset.
4. Clear wave 1 and buy a gun with G or H. Choose a free card and hold attack through the third shot. Use 1 for the blade, 2 for rail or 3 for scatter. Check that Tab skips locked slots and that cooldown bars advance while another weapon is active.
5. Click a reroll and buy an extra card. Verify that the shop stays open and that the remaining free pick starts the next wave.
6. Check the guaranteed top-tier offer after the first boss and the gold elite markers during wave 6.
7. After death, check the score, wave, and best combo. Press R and confirm that a fresh run begins on wave 1.

[All guides](README.md) · [Controls](gameplay.md#controls)
