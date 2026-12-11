mod game;
mod ui;

use game::{
    FrameInput, Game, Screen, Upgrade,
    audio::{AudioManager, BgmTrack},
    map::WorldMap,
};
use macroquad::prelude::*;

#[macroquad::main("Palouse Plunders")]
async fn main() {
    next_frame().await;
    #[cfg(target_os = "windows")]
    ui::load_palouse_fonts().await;
    let mut game = Game::default();
    game.select_companion(game::CompanionKind::Fox);
    let mut world = WorldMap::new(game::stage::Stage::Fields);
    let mut scenery = world.obstacles();
    game.select_stage(world.stage());
    let mut audio = AudioManager::load().await;
    audio.set_bgm(BgmTrack::Menu);

    loop {
        #[cfg(not(target_arch = "wasm32"))]
        let frame_start = std::time::Instant::now();
        if is_key_pressed(KeyCode::M) {
            audio.toggle_bgm_mute();
        }
        if game.screen() == game::Screen::Menu {
            if let Some(kind) = if is_key_pressed(KeyCode::F) {
                Some(game::CompanionKind::Fox)
            } else if is_key_pressed(KeyCode::B) {
                Some(game::CompanionKind::Butch)
            } else {
                ui::menu_companion_click()
            } {
                game.select_companion(kind);
            }
            if let Some(minutes) = if is_key_pressed(KeyCode::Key4) {
                Some(5)
            } else if is_key_pressed(KeyCode::Key5) {
                Some(10)
            } else if is_key_pressed(KeyCode::Key6) {
                Some(15)
            } else {
                ui::menu_duration_click()
            } {
                game.select_minutes(minutes);
            }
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
        // Continue from victory without taking the normal restart transition.
        if game.can_continue()
            && (is_key_pressed(KeyCode::C) || ui::victory_continue_clicked(&game))
        {
            game.continue_five_minutes();
            ui::draw(&game, &world);
            next_frame().await;
            continue;
        }
        let input = FrameInput {
            upgrade: if is_key_pressed(KeyCode::R) {
                Some(Upgrade::Regeneration)
            } else if is_key_pressed(KeyCode::F) {
                Some(Upgrade::ExtraDash)
            } else if is_key_pressed(KeyCode::Key1) {
                Some(Upgrade::Damage)
            } else if is_key_pressed(KeyCode::Key2) {
                Some(Upgrade::AttackSpeed)
            } else if is_key_pressed(KeyCode::Key3) {
                Some(Upgrade::MovementSpeed)
            } else if is_key_pressed(KeyCode::Key4) {
                Some(Upgrade::PalouseAbility(0))
            } else if is_key_pressed(KeyCode::Key5) {
                Some(Upgrade::PalouseAbility(1))
            } else if is_key_pressed(KeyCode::Key6) {
                Some(Upgrade::PalouseAbility(2))
            } else if is_key_pressed(KeyCode::Key7) {
                Some(Upgrade::PalouseAbility(3))
            } else if is_key_pressed(KeyCode::Key8) {
                Some(Upgrade::PalouseAbility(4))
            } else if is_key_pressed(KeyCode::Key9) {
                Some(Upgrade::PalouseAbility(5))
            } else if is_key_pressed(KeyCode::Key0) {
                Some(Upgrade::PalouseAbility(6))
            } else if is_key_pressed(KeyCode::Q) {
                Some(Upgrade::PalouseAbility(7))
            } else if is_key_pressed(KeyCode::E) {
                Some(Upgrade::PalouseAbility(8))
            } else if is_key_pressed(KeyCode::Z) {
                Some(Upgrade::PalouseAbility(9))
            } else if is_key_pressed(KeyCode::X) {
                Some(Upgrade::PalouseAbility(10))
            } else if is_key_pressed(KeyCode::C) {
                Some(Upgrade::PalouseAbility(11))
            } else if is_key_pressed(KeyCode::V) {
                Some(Upgrade::PalouseAbility(12))
            } else if is_key_pressed(KeyCode::T) {
                Some(Upgrade::PalouseAbility(13))
            } else if is_key_pressed(KeyCode::Y) {
                Some(Upgrade::PalouseAbility(14))
            } else if is_key_pressed(KeyCode::U) {
                Some(Upgrade::PalouseAbility(15))
            } else if game.screen() == game::Screen::UpgradeSelection {
                ui::palouse_upgrade_click(&game)
            } else {
                None
            },
            enter: is_key_pressed(KeyCode::Enter)
                || (game.screen() == game::Screen::Menu && ui::menu_start_clicked())
                || (game.screen() == game::Screen::UpgradeSelection && ui::palouse_skip_click()),
            escape: is_key_pressed(KeyCode::Escape)
                || (game.screen() == game::Screen::GameOver && ui::death_menu_clicked(&game))
                || (game.screen() == game::Screen::Victory && ui::victory_menu_clicked()),
            dash: is_key_pressed(KeyCode::Space),
            movement: vec2(
                axis(KeyCode::D, KeyCode::Right) - axis(KeyCode::A, KeyCode::Left),
                axis(KeyCode::S, KeyCode::Down) - axis(KeyCode::W, KeyCode::Up),
            ),
        };
        let aim =
            if game.screen() == game::Screen::Playing && is_mouse_button_down(MouseButton::Left) {
                let view_size = (vec2(screen_width(), screen_height()) * game.camera_zoom_scale())
                    .min(world.size());
                let view = world.follow_rect(game.player_position(), view_size);
                let mut camera = Camera2D::from_display_rect(view);
                camera.zoom.y = camera.zoom.y.abs();
                camera.target += game.shake_offset() + ui::palouse_landing_shake(&game);
                let (x, y) = mouse_position();
                Some(camera.screen_to_world(vec2(x, y)))
            } else {
                None
            };
        game.set_manual_aim(aim);
        let was = game.screen();
        if !game.update_with_scenery(input, get_frame_time(), world.size(), &scenery) {
            break;
        }

        if matches!(
            was,
            game::Screen::Menu | game::Screen::GameOver | game::Screen::Victory
        ) && game.screen() == game::Screen::Playing
        {
            ui::palouse_new_lighting();
        }
        if game.screen() == game::Screen::GameOver {
            game.death_cinematic(get_frame_time(), &scenery);
        }
        let desired_bgm = match game.screen() {
            Screen::Menu => BgmTrack::Menu,
            Screen::GameOver => BgmTrack::GameOver,
            _ => BgmTrack::Stage(world.stage()),
        };
        audio.set_bgm(desired_bgm);
        audio.set_bgm_ducked(matches!(
            game.screen(),
            Screen::Paused | Screen::UpgradeSelection
        ));
        for sfx in game.drain_sfx() {
            audio.play_sfx(sfx);
        }
        ui::draw(&game, &world);
        #[cfg(not(target_arch = "wasm32"))]
        {
            let cap = std::time::Duration::from_secs_f64(1.0 / 240.0);
            if let Some(left) = cap.checked_sub(frame_start.elapsed()) {
                std::thread::sleep(left);
            }
        }
        next_frame().await;
    }
}

fn axis(key: KeyCode, alternate: KeyCode) -> f32 {
    u8::from(is_key_down(key) || is_key_down(alternate)) as f32
}
