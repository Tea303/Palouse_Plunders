mod game;
mod ui;

use game::{FrameInput, Game, Upgrade};
use macroquad::prelude::*;

#[macroquad::main("Palouse Plunders")]
async fn main() {
    let mut game = Game::default();

    loop {
        let input = FrameInput {
            upgrade: if is_key_pressed(KeyCode::Key1) {
                Some(Upgrade::Damage)
            } else if is_key_pressed(KeyCode::Key2) {
                Some(Upgrade::AttackSpeed)
            } else if is_key_pressed(KeyCode::Key3) {
                Some(Upgrade::MovementSpeed)
            } else {
                None
            },
            enter: is_key_pressed(KeyCode::Enter),
            escape: is_key_pressed(KeyCode::Escape),
            movement: vec2(
                axis(KeyCode::D, KeyCode::Right) - axis(KeyCode::A, KeyCode::Left),
                axis(KeyCode::S, KeyCode::Down) - axis(KeyCode::W, KeyCode::Up),
            ),
        };
        let arena_size = vec2(screen_width(), screen_height());
        if !game.update(input, get_frame_time(), arena_size) {
            break;
        }

        ui::draw(&game);
        next_frame().await;
    }
}

fn axis(key: KeyCode, alternate: KeyCode) -> f32 {
    u8::from(is_key_down(key) || is_key_down(alternate)) as f32
}
