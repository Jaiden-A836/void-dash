# Void Dash

Void Dash is a 2D arena survival game written in Rust with Macroquad. Slash through a crowd, pierce a line of enemies with a railgun, or land a point-blank scatter blast. Spend shards between waves to forge weapons and link upgrades. The Warden arrives on wave 5 and the Eye on wave 10. How long can you keep a combo alive?

## Play

With Rust and Cargo installed, run these commands in a desktop terminal.

```sh
git clone https://github.com/Jaiden-A836/void-dash.git
cd void-dash
cargo run --locked
```

Press **Enter** to start. Move with **A/D** and double-jump with **Space**. Aim with the mouse, hold **left click** to slash, and **right-click** to dash. After wave one, press **G** or **H** to buy a gun before taking your free card. Press **1** for Blade, **2** for Rail or **3** for Scatter in combat. **Tab** cycles owned weapons. Pause with **Esc** or **P** to resume, return to the title, or quit on desktop.

## Guides

- [Player guide](docs/gameplay.md) covers controls, scoring, and upgrade combinations.
- [Development guide](docs/development.md) covers the game loop, build commands, and playtesting.

Released under the [MIT License](LICENSE).
