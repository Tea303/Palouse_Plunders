# Programming paradigms in Palouse Plunders

CptS 355 — Team project

This document describes the merged `main` implementation, including PR #82 and the integration PR #83. It does not treat the unmerged v0.2.7 review branch as part of `main`.

## 1. Imperative and procedural programming

The game is organized around a frame loop in `src/main.rs`. Each iteration reads input, advances the game state, updates audio, renders the frame and yields until the next frame. Functions separate the major operations into smaller units. For example:

```rust
if !game.update_with_scenery(input, get_frame_time(), world.size(), &scenery) {
    break;
}
ui::draw(&game, &world);
next_frame().await;
```

This is imperative because it specifies a sequence of actions that mutate the game state. It is procedural because those actions are organized into reusable functions. Movement, collision, and weapon updates are other examples.

## 2. Object-oriented design through structs and traits

Rust does not use conventional class inheritance. Instead, the game combines structs, methods, composition, and trait-based polymorphism. `src/game/enemy.rs` defines the `Enemy` trait (selected declarations):

```rust
pub trait Enemy: std::fmt::Debug + Send {
    // Other methods omitted.
    fn kind(&self) -> EnemyKind;
    fn position(&self) -> Vec2;
    fn health(&self) -> &Health;
    fn take_damage(&mut self, amount: u16);
    // Other methods omitted.
}
```

`WaveEnemy` implements the trait and combines a `Health` value, an attack `Brain`, position, speed, and other state. `EnemyField` stores enemies as boxed trait objects (`Box<dyn Enemy>`), allowing common behavior to be called through the trait without depending on each concrete representation. The `Game` structure also owns the player, enemies and weapons, demonstrating composition. Encapsulation is achieved through private fields and methods rather than inheritance.

## 3. Functional programming techniques

Rust iterators and closures are used to select, transform and remove elements from collections. For instance, the enemy field removes expired damage numbers in `src/game/enemy.rs`:

```rust
self.damage_numbers.retain(|number| number.remaining > 0.0);
```

It also filters enemies by kind or wave and maps values into other collections. Closures reduce the need for explicit indexing and repeated loop logic. These are functional-style techniques inside a mutable, imperative game; the program is not purely functional.

## 4. Algebraic data types and state machines

`src/game/state.rs` defines the states as an enum:

```rust
pub enum Screen {
    Menu,
    Playing,
    Paused,
    GameOver,
    Victory,
    UpgradeSelection,
}
```

`Game::update_with_scenery` uses `match` to dispatch on these states. For example, pressing Escape while playing changes the state to `Paused`; pressing Escape again resumes play. The same approach is used for enemy kinds, stages and upgrade choices. Enums and pattern matching make the allowed states explicit and reduce invalid combinations of boolean flags.

## 5. Event-driven and asynchronous programming

Keyboard and mouse input are polled in the Macroquad frame loop, then represented in a `FrameInput` value. The state machine responds to events such as a key press, experience collection, player death and victory. Audio is event-driven as well: the main loop drains gameplay SFX events and dispatches them to the audio manager:

```rust
for sfx in game.drain_sfx() {
    audio.play_sfx(sfx);
}
```

The `async fn main()` uses `next_frame().await` to yield to the engine between frames. This is cooperative asynchronous control flow, not by itself CPU multithreading.

## 6. Concurrent and parallel programming

Travis's merged PR #82 adds Rayon on native targets. In `EnemyField`, each enemy update receives the player position, time step and shared scenery, and produces local hit and projectile results. The desktop and WebAssembly paths use the same update closure:

```rust
#[cfg(not(target_arch = "wasm32"))]
let results: Vec<_> = self.active.par_iter_mut().map(update_enemy).collect();

#[cfg(target_arch = "wasm32")]
let results: Vec<_> = self.active.iter_mut().map(update_enemy).collect();
```

Rayon distributes independent mutable enemy references across workers. The `Send` bound on `Enemy` permits moving mutable access across threads. Shared scenery is read-only. Each enemy uses a local hit and shot buffer, and the main thread combines results afterward, respecting the projectile cap and hit aggregation. The WebAssembly build uses sequential iteration. This design avoids concurrent mutation of the shared output buffers. It can improve throughput when the enemy workload is large enough to offset scheduling and collection overhead. Actual improvement must be measured rather than assumed.

## 7. Rust ownership and testing

The project uses owned `Vec` collections, boxed trait objects, shared references for scenery and exclusive mutable references for state changes. Rust's ownership and borrowing rules support safe memory management and help prevent data races. Unit tests exercise enemy behavior, camera boundaries, projectile collision, experience collection, state transitions and other mechanics.

## Conclusion

Palouse Plunders combines procedural game-loop control, trait-based object-oriented design, functional collection operations, algebraic state modeling, event-driven input and audio, and parallel enemy processing. These techniques work together: the main loop controls progression, the state machine selects behavior, trait objects represent game entities, and Rayon distributes independent enemy updates while shared results remain sequentially aggregated.

## Source references

- [`src/main.rs`](https://github.com/travoloney/Palouse_Plunders/blob/main/src/main.rs)
- [`src/game/mod.rs`](https://github.com/travoloney/Palouse_Plunders/blob/main/src/game/mod.rs)
- [`src/game/state.rs`](https://github.com/travoloney/Palouse_Plunders/blob/main/src/game/state.rs)
- [`src/game/enemy.rs`](https://github.com/travoloney/Palouse_Plunders/blob/main/src/game/enemy.rs)
- [PR #82: Multi thread enemies](https://github.com/travoloney/Palouse_Plunders/pull/82)
