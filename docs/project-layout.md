# Palouse Plunders project layout

| Path | Purpose |
| --- | --- |
| `Cargo.toml`, `Cargo.lock` | Project configuration and pinned dependencies |
| `src/main.rs` | Window startup and main frame loop |
| `src/game/` | Gameplay state, player, enemies, and combat |
| `src/ui.rs` | Drawing and screens; already on the enemy-systems branch |
| `assets/sprites/` | Character, enemy, environment, and interface artwork |
| `assets/audio/` | Music and sound effects |
| `assets/maps/` | Level and map data |
| `tests/` | Integration tests |
| `docs/` | Project notes and design documentation |

Run `cargo run --locked` and `cargo test --locked` from the repository root.
The asset subfolders start empty; their `.gitkeep` files let Git track them.
