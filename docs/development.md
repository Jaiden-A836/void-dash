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

If the upgrade screen fails to appear, inspect both `to_spawn` and `enemies`. The spawn queue and the arena must both be empty. Selecting a card applies the upgrade and starts the next wave.

| To change | Start here |
| --- | --- |
| Movement, attacks, upgrades, or HUD | [main.rs](../src/main.rs) — `update_player`, `slash`, `UPGRADES`, `draw_hud` |
| Enemy selection and boss timing | [foes.rs](../src/foes.rs) — `start_wave` and `spawn` |
| Character poses and scenery | [art.rs](../src/art.rs) — `draw_figure` and `draw_backdrop` |
| Slash arcs and shockwaves | [vfx.rs](../src/vfx.rs) — `Fx` and `draw_fx` |
| Sound effects | [audio.rs](../src/audio.rs) — `Audio::new` and `Audio::play` |

## Manual playtest

1. Start a run, jump twice, land on a platform, and hold S to drop through it.
2. Aim above the player and dash. Check that the dash follows the cursor and that the sound plays.
3. Pause with P. Confirm that enemies stop moving and resume with Esc.
4. Clear wave 1. Choose a card with a number key and check that wave 2 begins. Try the mouse on the next upgrade screen.
5. After death, check the score, wave, and best combo. Press R and confirm that a fresh run begins on wave 1.

[All guides](README.md) · [Controls](gameplay.md#controls)
