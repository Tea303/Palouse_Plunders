# Project layout

| Path | Purpose |
| --- | --- |
| `Cargo.toml`, `Cargo.lock` | Version, dependencies and reproducible resolution |
| `.cargo/config.toml` | WebAssembly linker configuration |
| `src/main.rs` | Frame loop, input, audio dispatch |
| `src/ui.rs` | Procedural artwork, menus, HUD and rendering |
| `src/game/mod.rs` | Game state, progression, companions and health |
| `src/game/state.rs` | Screen and upgrade enums, frame input |
| `src/game/player.rs` | Player motion, health and collision response |
| `src/game/enemy.rs` | Enemy trait, movement, waves, native parallel updates |
| `src/game/enemy_attacks.rs` | Attack patterns, hostile projectiles and hit aggregation |
| `src/game/arsenal.rs`, `weapon.rs`, `projectile.rs` | Weapons, loadout, attacks and projectile behavior |
| `src/game/map.rs`, `stage.rs` | Camera, stage geometry, themed rosters and spawn locations |
| `src/game/environment.rs`, `collision.rs` | Scenery, obstacle geometry and collision |
| `src/game/audio.rs` | Audio manager, music and sound events |
| `src/game/enemy_benchmark.rs` | Ignored native benchmark, compiled only for tests |
| `assets/audio/` | Native music and sound effects |
| `assets/maps/`, `assets/sprites/` | Reserved asset directories; current maps and sprites are procedural |
| `docs/` | Browser distribution and project documentation |
| `docs/assets/audio/` | Browser audio assets |
| `scripts/Install-Palouse-Plunders.cmd` | Windows installer included in release ZIP |
| `tests/README.md` | Test layout notes; most unit tests live alongside modules |

Run `cargo test --release --locked` from the repository root. The benchmark is intentionally ignored during normal test execution and run separately as described in the benchmark report.
