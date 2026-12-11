# Palouse Plunders

A Rust and Macroquad top-down survival game inspired by the Palouse.

Run from the project root with:

```sh
cargo run
```

- Main menu: **Enter** starts a run; **Esc** exits.
- Playing: **WASD** or **arrow keys** move; **Esc** pauses. The survival timer advances during play.
- Paused: **Esc** resumes; **Enter** returns to the main menu. Starting again resets the timer.

`src/main.rs` reads input and runs the frame loop. `src/game/` owns the
screen state and survival timer. `src/ui.rs` draws the current screen.
Run the game-state and enemy tests with `cargo test`.

## Enemy demo

Press **Enter** and watch for orange crawlers and faster pink jackrabbits.
Enemies spawn outside alternating screen edges and chase the blue player marker. Spawns start one second apart. After every 10 enemies spawned, the
interval drops to 0.75 seconds, then 0.5, then 0.25. Pausing freezes the spawner,
and starting a new run resets the pace. At most 120 enemies can be active.

`src/game/enemy.rs` defines the two enemy types and their spawn and movement
logic. The game owns them as `Box<dyn Enemy>` values and calls their behavior
through the shared trait. Enemies follow the moving player, and automatic
shots fire from the player’s current position.

The starter weapon automatically fires at the nearest enemy within 320 pixels.
It can fire once every quarter second. A hit subtracts the damage stored on the
projectile, which comes from the weapon when it fires. The starter weapon deals
one damage per shot. Shots disappear after hitting an enemy,
leaving the arena, or traveling for two seconds. A damaged enemy shows a health bar. Crawlers take
three hits and jackrabbits take two. When an enemy runs out of health, it
disappears and the **Defeated** counter increases.


## Web-site Demo

### Audio/Dash impl Version (Yuta's Branch)
https://tea303.github.io/Palouse_Plunders/
Planned to merge this into Michael's version with substantial upgrades
