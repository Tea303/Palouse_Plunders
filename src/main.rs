mod game;
mod ui;

use macroquad::audio::*;
use game::{FrameInput, Game, Upgrade, map::WorldMap};
use macroquad::prelude::*;

#[macroquad::main("Palouse Plunders")]
async fn main() {
    let mut game = Game::default();
    let world = WorldMap::default();

     // Game Music
     let music = load_sound("assets/audio/song.ogg").await.unwrap();

     play_sound(&music, PlaySoundParams {
     looped: true,
     volume: 0.5,
     });

    loop {
        let input = FrameInput {
            upgrade: if is_key_pressed(KeyCode::Key1) {
                Some(Upgrade::Damage)
            } else if is_key_pressed(KeyCode::Key2) {
                Some(Upgrade::AttackSpeed)
            } else if is_key_pressed(KeyCode::Key3) {
                Some(Upgrade::MovementSpeed)
            } else if is_key_pressed(KeyCode::Key4) {
                Some(Upgrade::UnlockPitchfork)
            } else if is_key_pressed(KeyCode::Key5) {
                Some(Upgrade::UnlockScythe)
            } else if is_key_pressed(KeyCode::Key6) {
                Some(Upgrade::UnlockBoomerang)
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
        if !game.update_with_scenery(
            input,
            get_frame_time(),
            world.size(),
            &game::environment::SCENERY,
        ) {
            break;
        }

        ui::draw(&game, &world);
        next_frame().await;
    }
}

fn axis(key: KeyCode, alternate: KeyCode) -> f32 {
    u8::from(is_key_down(key) || is_key_down(alternate)) as f32
}
