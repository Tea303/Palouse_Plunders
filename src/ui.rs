use crate::game::environment::{
    FIELD_EDGES, ROAD_HALF_WIDTH, SCENERY, SceneryKind, field_edge, road_y,
};
use crate::game::map::WorldMap;
use crate::game::{Game, PLAYER_RADIUS, Projectile, Screen, enemy::EnemyKind};
use macroquad::prelude::*;

fn draw_environment(world: &WorldMap) {
    let size = world.size();
    let palettes = [
        ((94, 132, 60), (143, 165, 81), (67, 104, 45)),
        ((179, 148, 71), (215, 187, 103), (145, 116, 54)),
        ((75, 115, 57), (126, 151, 73), (54, 88, 43)),
        ((192, 158, 79), (226, 197, 111), (150, 123, 59)),
        ((105, 137, 64), (152, 169, 82), (75, 108, 46)),
    ];
    let rgb = |c: (u8, u8, u8)| Color::from_rgba(c.0, c.1, c.2, 255);
    draw_rectangle(0.0, 0.0, size.x, size.y, rgb(palettes[0].0));

    let segments = (size.x / 20.0).ceil() as u32;
    for (band, edges) in FIELD_EDGES.windows(2).enumerate() {
        let (base, light, shade) = palettes[band];
        let at = |x: f32, t: f32| {
            let top = field_edge(edges[0], x);
            let bottom = field_edge(edges[1], x);
            vec2(x, top + (bottom - top) * t)
        };
        for i in 0..segments {
            let x0 = i as f32 * 20.0;
            let x1 = ((i + 1) as f32 * 20.0).min(size.x);
            for (lo, hi, color) in [(0.0, 0.23, shade), (0.23, 0.76, base), (0.76, 1.0, light)] {
                let a = at(x0, lo);
                let b = at(x1, lo);
                let c = at(x1, hi);
                let d = at(x0, hi);
                draw_triangle(a, b, c, rgb(color));
                draw_triangle(a, c, d, rgb(color));
            }
            for row in 1..18 {
                let t = row as f32 / 18.0;
                let a = at(x0, t);
                let b = at(x1, t);
                draw_line(a.x, a.y, b.x, b.y, 1.1, Color::from_rgba(43, 57, 27, 55));
            }
        }
    }

    for i in 0..segments {
        let x0 = i as f32 * 20.0;
        let x1 = ((i + 1) as f32 * 20.0).min(size.x);
        let y0 = road_y(x0);
        let y1 = road_y(x1);
        let a = vec2(x0, y0 - ROAD_HALF_WIDTH);
        let b = vec2(x1, y1 - ROAD_HALF_WIDTH);
        let c = vec2(x1, y1 + ROAD_HALF_WIDTH);
        let d = vec2(x0, y0 + ROAD_HALF_WIDTH);
        let dirt = Color::from_rgba(150, 117, 79, 255);
        draw_triangle(a, b, c, dirt);
        draw_triangle(a, c, d, dirt);
        for offset in [-13.0, 13.0] {
            draw_line(
                x0,
                y0 + offset,
                x1,
                y1 + offset,
                3.0,
                Color::from_rgba(193, 161, 111, 255),
            );
        }
    }

    for object in SCENERY {
        let r = object.bounds;
        let x = r.x + r.w * 0.5;
        let y = r.y + r.h * 0.5;
        match object.kind {
            SceneryKind::Building => {
                draw_rectangle(r.x, r.y, r.w, r.h, Color::from_rgba(116, 43, 49, 255));
                draw_rectangle(
                    r.x + 5.0,
                    r.y + 5.0,
                    r.w - 10.0,
                    r.h * 0.5 - 5.0,
                    Color::from_rgba(160, 59, 63, 255),
                );
                draw_line(
                    r.x + 5.0,
                    y,
                    r.x + r.w - 5.0,
                    y,
                    3.0,
                    Color::from_rgba(79, 35, 39, 255),
                );
                draw_rectangle_lines(
                    r.x,
                    r.y,
                    r.w,
                    r.h,
                    4.0,
                    Color::from_rgba(220, 196, 161, 255),
                );
            }
            SceneryKind::Tree => {
                draw_circle(x, y, r.w * 0.5, Color::from_rgba(38, 70, 42, 255));
                draw_circle(
                    x - 5.0,
                    y - 5.0,
                    r.w * 0.34,
                    Color::from_rgba(65, 112, 54, 255),
                );
                draw_circle(
                    x - 9.0,
                    y - 9.0,
                    r.w * 0.16,
                    Color::from_rgba(93, 138, 66, 255),
                );
            }
            SceneryKind::Bush => {
                let radius = r.h * 0.5;
                draw_circle(r.x + radius, y, radius, Color::from_rgba(44, 86, 45, 255));
                draw_circle(
                    r.x + r.w - radius,
                    y,
                    radius,
                    Color::from_rgba(55, 99, 49, 255),
                );
            }
            SceneryKind::Rock => {
                draw_rectangle(r.x, r.y, r.w, r.h, Color::from_rgba(105, 112, 109, 255));
                draw_rectangle(
                    r.x + 4.0,
                    r.y + 4.0,
                    r.w - 8.0,
                    r.h * 0.45,
                    Color::from_rgba(149, 155, 148, 255),
                );
                draw_rectangle_lines(r.x, r.y, r.w, r.h, 2.0, Color::from_rgba(76, 81, 78, 255));
            }
        }
    }
    draw_rectangle_lines(0.0, 0.0, size.x, size.y, 4.0, LIGHTGRAY);
}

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
            centered(
                "Survive 15 minutes and defeat all bosses",
                center_y + 65.0,
                20,
                WHITE,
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
            draw_environment(world);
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
                    EnemyKind::Coyote => BROWN,
                    EnemyKind::Brute => PURPLE,
                    EnemyKind::Boss => RED,
                };
                draw_circle(pos.x, pos.y, radius, color);
                let health = enemy.health().fraction();
                if enemy.kind() == EnemyKind::Boss {
                    draw_circle_lines(pos.x, pos.y, radius, 3.0, GOLD);
                }
                if health < 1.0 || enemy.kind() == EnemyKind::Boss {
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
            if let Some((from, to)) = game.arsenal().pitchfork_effect() {
                draw_line(from.x, from.y, to.x, to.y, 4.0, WHITE);
                draw_circle(to.x, to.y, 5.0, GOLD);
            }
            if let Some(center) = game.arsenal().scythe_effect() {
                draw_circle_lines(center.x, center.y, 90.0, 4.0, LIME);
            }
            if let Some(pos) = game.arsenal().boomerang_position() {
                draw_poly(pos.x, pos.y, 3, 8.0, game.elapsed() * 720.0, ORANGE);
            }
            let player = game.player_position();
            let player_color = if game.player_touching_enemy() {
                RED
            } else {
                SKYBLUE
            };
            draw_circle_lines(player.x, player.y, PLAYER_RADIUS, 3.0, player_color);
            set_default_camera();
            let seconds = game.elapsed() as u32;
            let timer = format!("Survived: {:02}:{:02} / 15:00", seconds / 60, seconds % 60);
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
            let weapons = format!("Weapons: {}", game.arsenal().names());
            draw_text(&weapons, 20.0, 188.0, 18.0, WHITE);
            let wave = if game.elapsed() >= 900.0 {
                "Final battle - defeat remaining bosses".to_string()
            } else {
                format!("Wave: {}/15", game.wave())
            };
            draw_text(&wave, 20.0, 212.0, 20.0, WHITE);
            if game.bosses_alive() > 0 {
                let bosses = format!("BOSSES ACTIVE: {}", game.bosses_alive());
                centered(&bosses, 32.0, 26, RED);
            }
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
            use crate::game::arsenal::ExtraWeapon;
            centered("LEVEL UP!", center_y - 150.0, 40, YELLOW);
            let remaining = format!("Choose an upgrade ({} remaining)", game.pending_upgrades());
            centered(&remaining, center_y - 113.0, 22, WHITE);
            centered("1: Attack damage +1", center_y - 72.0, 24, WHITE);
            centered("2: Attack interval -20%", center_y - 40.0, 24, WHITE);
            centered("3: Movement speed +10%", center_y - 8.0, 24, WHITE);
            for (index, weapon, name) in [
                (4, ExtraWeapon::Pitchfork, "Pitchfork"),
                (5, ExtraWeapon::Scythe, "Scythe"),
                (6, ExtraWeapon::Boomerang, "Boomerang"),
            ] {
                let owned = game.arsenal().is_unlocked(weapon);
                let option = format!(
                    "{}: {}{}",
                    index,
                    name,
                    if owned { " (owned)" } else { " (unlock)" }
                );
                centered(
                    &option,
                    center_y + 24.0 + (index - 4) as f32 * 32.0,
                    24,
                    if owned { GRAY } else { WHITE },
                );
            }
            centered("Press 1-6 to choose", center_y + 124.0, 20, LIGHTGRAY);
        }
        Screen::GameOver | Screen::Victory => {
            if game.screen() == Screen::Victory {
                centered("VICTORY!", center_y - 70.0, 48, GOLD);
            } else {
                centered("Game Over", center_y - 70.0, 48, RED);
            }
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
