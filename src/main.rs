mod game;
mod ui;

use game::{
    audio::{AudioManager, BgmTrack},
    map::WorldMap,
    FrameInput, Game, Screen, Upgrade,
};
use macroquad::prelude::*;

#[macroquad::main("Palouse Plunders")]
async fn main() {
    next_frame().await;
    
    let mut game = Game::default();
    let mut world = WorldMap::new(game::stage::Stage::Fields);
    let mut scenery = world.obstacles();
    game.select_stage(world.stage());

    // Load audio assets once before the main loop starts
    let mut audio = AudioManager::load().await;
    audio.set_bgm(BgmTrack::Menu);

    loop {

        if is_key_pressed(KeyCode::M) {
            audio.toggle_bgm_mute();
        }

        if game.screen() == game::Screen::Menu {
            use game::stage::Stage;
            let selected = if is_key_pressed(KeyCode::Key1) {
                Some(Stage::Fields)
            } else if is_key_pressed(KeyCode::Key2) {
                Some(Stage::Campus)
            } else if is_key_pressed(KeyCode::Key3) {
                Some(Stage::Downtown)
            } else {
                ui::menu_stage_click()
            };
            if let Some(stage) = selected {
                world = WorldMap::new(stage);
                scenery = world.obstacles();
                game.select_stage(stage);
            }
        }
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
            } else if is_key_pressed(KeyCode::Key7) {
                Some(Upgrade::ExtraDash)
            } else {
                None
            },
            enter: is_key_pressed(KeyCode::Enter)
                || (game.screen() == game::Screen::Menu && ui::menu_start_clicked()),
            escape: is_key_pressed(KeyCode::Escape),
            dash: is_key_pressed(KeyCode::Space),
            movement: vec2(
                axis(KeyCode::D, KeyCode::Right) - axis(KeyCode::A, KeyCode::Left),
                axis(KeyCode::S, KeyCode::Down) - axis(KeyCode::W, KeyCode::Up),
            ),
        };
        if !game.update_with_scenery(input, get_frame_time(), world.size(), &scenery) {
            break;
        }

        // Keep BGM synchronized with Menu vs. current Stage
        let desired_bgm = match game.screen() {
            Screen::Menu => BgmTrack::Menu,
            Screen::GameOver => BgmTrack::GameOver,
            _ => BgmTrack::Stage(world.stage()),
        };
        audio.set_bgm(desired_bgm);
        audio.set_bgm_ducked(matches!(game.screen(), Screen::Paused));

        for sfx in game.drain_sfx() {
            audio.play_sfx(sfx);
        }

        ui::draw(&game, &world);
        next_frame().await;
    }
}

fn axis(key: KeyCode, alternate: KeyCode) -> f32 {
    u8::from(is_key_down(key) || is_key_down(alternate)) as f32
}
