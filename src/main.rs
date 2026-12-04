mod game;
mod ui;

use game::{FrameInput, Game};
use macroquad::prelude::*;

#[macroquad::main("Palouse Plunders")]
async fn main() {
    let mut game = Game::default();

    loop {
        let input = FrameInput {
            enter: is_key_pressed(KeyCode::Enter),
            escape: is_key_pressed(KeyCode::Escape),
            test_hit: is_key_pressed(KeyCode::Space),
        };
        let arena_size = vec2(screen_width(), screen_height());
        // Use the player's position here once the player module is integrated.
        let player_position = arena_size * 0.5;
        if !game.update(input, get_frame_time(), arena_size, player_position) {
            break;
        }

        ui::draw(&game, player_position);
        next_frame().await;
    }
}
