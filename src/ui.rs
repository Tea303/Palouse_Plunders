use crate::game::map::WorldMap;
use crate::game::{Game, PLAYER_RADIUS, Projectile, Screen, enemy::EnemyKind};
use macroquad::prelude::*;

pub fn draw(game: &Game, world: &WorldMap) {
    clear_background(Color::from_rgba(28, 39, 34, 255));

    let center_y = screen_height() * 0.5;
    match game.screen() {
        Screen::Menu => {
            centered("Palouse Plunders", center_y - 10.0, 44, WHITE);
            centered(
                "Enter: Start   |   Esc: Quit",
                center_y + 30.0,
                22,
                LIGHTGRAY,
            );
        }
        Screen::Playing => {
            let view = world.follow_rect(
                game.player_position(),
                vec2(screen_width(), screen_height()),
            );
            let mut camera = Camera2D::from_display_rect(view);
            camera.zoom.y = camera.zoom.y.abs();
            set_camera(&camera);
            let size = world.size();
            draw_rectangle(0.0, 0.0, size.x, size.y, Color::from_rgba(47, 66, 48, 255));
            let grid_color = Color::from_rgba(58, 78, 57, 255);
            for x in (0..size.x as u32).step_by(100) {
                draw_line(x as f32, 0.0, x as f32, size.y, 1.0, grid_color);
            }
            for y in (0..size.y as u32).step_by(100) {
                draw_line(0.0, y as f32, size.x, y as f32, 1.0, grid_color);
            }
            draw_rectangle_lines(0.0, 0.0, size.x, size.y, 4.0, LIGHTGRAY);
            for gem in game.experience_gems() {
                let radius = crate::game::enemy::ExperienceGem::RADIUS;
                draw_poly(gem.position.x, gem.position.y, 4, radius, 0.0, BLUE);
                draw_poly_lines(gem.position.x, gem.position.y, 4, radius, 0.0, 1.0, SKYBLUE);
            }
            for enemy in game.enemies() {
                let pos = enemy.position();
                let radius = enemy.kind().radius();
                let color = match enemy.kind() {
                    EnemyKind::Crawler => ORANGE,
                    EnemyKind::Jackrabbit => PINK,
                };
                draw_circle(pos.x, pos.y, radius, color);
                let health = enemy.health().fraction();
                if health < 1.0 {
                    let x = pos.x - radius;
                    let y = pos.y - radius - 7.0;
                    let width = radius * 2.0;
                    draw_rectangle(x, y, width, 3.0, DARKGRAY);
                    draw_rectangle(x, y, width * health, 3.0, LIME);
                }
            }
            for shot in game.projectiles() {
                draw_circle(shot.position.x, shot.position.y, Projectile::RADIUS, YELLOW);
            }
            let player = game.player_position();
            let player_color = if game.player_touching_enemy() {
                RED
            } else {
                SKYBLUE
            };
            draw_circle_lines(player.x, player.y, PLAYER_RADIUS, 3.0, player_color);
            set_default_camera();
            let timer = format!("Survived: {:.1}s", game.elapsed());
            draw_text(&timer, 20.0, 32.0, 24.0, WHITE);
            let count = format!(
                "Enemies: {}   Defeated: {}",
                game.enemies().len(),
                game.defeated()
            );
            draw_text(&count, 20.0, 56.0, 20.0, WHITE);
            let hp = format!("HP: {}/{}", game.player_health(), game.player_max_health());
            draw_text(&hp, 20.0, 80.0, 20.0, WHITE);
            let fraction =
                (game.player_health() as f32 / game.player_max_health() as f32).clamp(0.0, 1.0);
            let health_color = if fraction > 0.5 {
                LIME
            } else if fraction > 0.25 {
                YELLOW
            } else {
                RED
            };
            draw_rectangle(20.0, 88.0, 180.0, 12.0, DARKGRAY);
            draw_rectangle(20.0, 88.0, 180.0 * fraction, 12.0, health_color);
            draw_rectangle_lines(20.0, 88.0, 180.0, 12.0, 1.0, WHITE);
            let dropped_xp: u32 = game.experience_gems().iter().map(|gem| gem.value).sum();
            let (level, progress, required) = game.level_progress();
            let level_text = format!("Level: {}   XP: {}/{}", level, progress, required);
            draw_text(&level_text, 20.0, 124.0, 20.0, WHITE);
            let xp_fraction = progress as f32 / required as f32;
            draw_rectangle(20.0, 132.0, 180.0, 12.0, DARKGRAY);
            draw_rectangle(20.0, 132.0, 180.0 * xp_fraction, 12.0, SKYBLUE);
            draw_rectangle_lines(20.0, 132.0, 180.0, 12.0, 1.0, WHITE);
            let gems = format!(
                "Total XP: {}   On ground: {}",
                game.experience(),
                dropped_xp
            );
            draw_text(&gems, 20.0, 164.0, 20.0, WHITE);
            centered(
                "WASD / Arrows: Move   |   Esc: Pause",
                screen_height() - 18.0,
                20,
                LIGHTGRAY,
            );
        }
        Screen::Paused => {
            centered("Paused", center_y - 10.0, 40, WHITE);
            let timer = format!("Survived: {:.1}s", game.elapsed());
            centered(&timer, center_y + 24.0, 22, WHITE);
            centered(
                "Esc: Resume   |   Enter: Main Menu",
                center_y + 55.0,
                20,
                LIGHTGRAY,
            );
        }
        Screen::UpgradeSelection => {
            centered("LEVEL UP!", center_y - 100.0, 44, YELLOW);
            let remaining = format!("Choose an upgrade ({} remaining)", game.pending_upgrades());
            centered(&remaining, center_y - 55.0, 24, WHITE);
            centered("1: Attack damage +1", center_y, 26, WHITE);
            centered("2: Attack interval -20%", center_y + 40.0, 26, WHITE);
            centered("3: Movement speed +10%", center_y + 80.0, 26, WHITE);
            centered("Press 1, 2 or 3", center_y + 130.0, 20, LIGHTGRAY);
        }
        Screen::GameOver => {
            centered("Game Over", center_y - 70.0, 48, RED);
            let timer = format!("Survived: {:.1}s", game.elapsed());
            centered(&timer, center_y - 20.0, 26, WHITE);
            let defeated = format!("Enemies defeated: {}", game.defeated());
            centered(&defeated, center_y + 15.0, 26, WHITE);
            centered("Enter: Restart", center_y + 65.0, 22, LIGHTGRAY);
            centered("Esc: Main Menu", center_y + 95.0, 22, LIGHTGRAY);
        }
    }
}

fn centered(text: &str, y: f32, size: u16, color: Color) {
    let width = measure_text(text, None, size, 1.0).width;
    draw_text(
        text,
        (screen_width() - width) * 0.5,
        y,
        f32::from(size),
        color,
    );
}
