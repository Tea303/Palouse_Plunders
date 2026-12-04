pub mod enemy;
mod projectile;
mod state;
mod weapon;

use weapon::Weapon;

use enemy::{Enemy, EnemyField};
use macroquad::prelude::Vec2;

pub use projectile::Projectile;
pub use state::{FrameInput, Screen};

#[derive(Debug, Default)]
pub struct Game {
    screen: Screen,
    elapsed: f32,
    enemies: EnemyField,
    defeated: u32,
    projectiles: Vec<Projectile>,
    weapon: Weapon,
}

impl Game {
    pub fn screen(&self) -> Screen {
        self.screen
    }

    pub fn elapsed(&self) -> f32 {
        self.elapsed
    }

    pub fn enemies(&self) -> &[Box<dyn Enemy>] {
        self.enemies.active()
    }

    pub fn projectiles(&self) -> &[Projectile] {
        &self.projectiles
    }

    pub fn defeated(&self) -> u32 {
        self.defeated
    }

    /// Returns false when the player exits from the menu.
    pub fn update(
        &mut self,
        input: FrameInput,
        delta_time: f32,
        arena_size: Vec2,
        player_position: Vec2,
    ) -> bool {
        match self.screen {
            Screen::Menu if input.enter => {
                self.elapsed = 0.0;
                self.enemies = EnemyField::default();
                self.defeated = 0;
                self.projectiles.clear();
                self.weapon = Weapon::default();
                self.screen = Screen::Playing;
            }
            Screen::Menu if input.escape => return false,
            Screen::Playing if input.escape => self.screen = Screen::Paused,
            Screen::Playing => {
                self.elapsed += delta_time;
                self.enemies.update(delta_time, arena_size, player_position);
                self.projectiles.retain_mut(|shot| {
                    let (keep, defeated) = shot.update(delta_time, arena_size, &mut self.enemies);
                    self.defeated += u32::from(defeated);
                    keep
                });
                self.weapon.tick(delta_time);
                if let Some(shot) = input
                    .fire_at
                    .and_then(|aim| self.weapon.try_fire(player_position, aim))
                {
                    self.projectiles.push(shot);
                }
            }
            Screen::Paused if input.escape => self.screen = Screen::Playing,
            Screen::Paused if input.enter => self.screen = Screen::Menu,
            _ => {}
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tick(game: &mut Game, input: FrameInput, seconds: f32) -> bool {
        let size = Vec2::new(800.0, 600.0);
        game.update(input, seconds, size, size / 2.0)
    }

    const ENTER: FrameInput = FrameInput {
        enter: true,
        escape: false,
        fire_at: None,
    };
    const ESCAPE: FrameInput = FrameInput {
        enter: false,
        escape: true,
        fire_at: None,
    };
    const NO_INPUT: FrameInput = FrameInput {
        enter: false,
        escape: false,
        fire_at: None,
    };

    #[test]
    fn timer_advances_only_during_play() {
        let mut game = Game::default();
        assert_eq!(game.screen(), Screen::Menu);
        tick(&mut game, NO_INPUT, 2.0);
        assert_eq!(game.elapsed(), 0.0);

        tick(&mut game, ENTER, 3.0);
        assert_eq!(game.screen(), Screen::Playing);
        tick(&mut game, NO_INPUT, 4.0);
        assert_eq!(game.elapsed(), 4.0);

        tick(&mut game, ESCAPE, 1.0);
        tick(&mut game, NO_INPUT, 10.0);
        assert_eq!(game.screen(), Screen::Paused);
        assert_eq!(game.elapsed(), 4.0);

        tick(&mut game, ESCAPE, 10.0);
        tick(&mut game, NO_INPUT, 1.0);
        assert_eq!(game.screen(), Screen::Playing);
        assert_eq!(game.elapsed(), 5.0);
    }

    #[test]
    fn leaving_a_run_starts_a_fresh_timer_and_menu_can_exit() {
        let mut game = Game::default();
        tick(&mut game, ENTER, 0.0);
        tick(&mut game, NO_INPUT, 5.0);
        tick(&mut game, ESCAPE, 0.0);
        tick(&mut game, ENTER, 0.0);
        assert_eq!(game.screen(), Screen::Menu);

        tick(&mut game, ENTER, 0.0);
        assert_eq!(game.screen(), Screen::Playing);
        assert_eq!(game.elapsed(), 0.0);
        tick(&mut game, ESCAPE, 0.0);
        tick(&mut game, ENTER, 0.0);
        assert!(!tick(&mut game, ESCAPE, 0.0));
    }

    #[test]
    fn pausing_freezes_enemies_and_new_runs_reset_the_spawn_clock() {
        let mut game = Game::default();
        tick(&mut game, ENTER, 0.0);
        tick(&mut game, NO_INPUT, 1.5);
        assert_eq!(game.enemies().len(), 1);
        let position = game.enemies()[0].position();

        tick(&mut game, ESCAPE, 0.0);
        tick(&mut game, NO_INPUT, 30.0);
        assert_eq!(game.enemies().len(), 1);
        assert_eq!(game.enemies()[0].position(), position);

        tick(&mut game, ESCAPE, 0.0);
        tick(&mut game, NO_INPUT, 0.5);
        assert_eq!(game.enemies().len(), 2);
        assert_ne!(game.enemies()[0].position(), position);

        tick(&mut game, ESCAPE, 0.0);
        tick(&mut game, ENTER, 0.0);
        tick(&mut game, ENTER, 0.0);
        assert!(game.enemies().is_empty());
        tick(&mut game, NO_INPUT, 0.75);
        assert!(game.enemies().is_empty());
        tick(&mut game, NO_INPUT, 0.25);
        assert_eq!(game.enemies().len(), 1);
    }

    #[test]
    fn shot_travels_hits_once_and_is_removed_on_impact() {
        let mut game = Game::default();
        tick(&mut game, ENTER, 0.0);
        tick(&mut game, NO_INPUT, 1.5);
        for hits in 1..=3 {
            let target = game.enemies()[0].position();
            tick(
                &mut game,
                FrameInput {
                    fire_at: Some(target),
                    ..NO_INPUT
                },
                0.0,
            );
            assert_eq!(game.projectiles().len(), 1);
            tick(&mut game, NO_INPUT, 1.0);
            assert!(game.projectiles().is_empty());
            assert_eq!(game.defeated(), u32::from(hits == 3));
        }
    }

    #[test]
    fn pausing_freezes_shots_and_starting_over_clears_them() {
        let mut game = Game::default();
        tick(&mut game, ENTER, 0.0);
        tick(
            &mut game,
            FrameInput {
                fire_at: Some(Vec2::new(700.0, 300.0)),
                ..NO_INPUT
            },
            0.0,
        );
        let initial = game.projectiles()[0].position;
        tick(&mut game, NO_INPUT, 0.25);
        let moved = game.projectiles()[0].position;
        assert!(moved.x > initial.x);
        tick(&mut game, ESCAPE, 0.0);
        tick(&mut game, NO_INPUT, 3.0);
        assert_eq!(game.projectiles()[0].position, moved);
        tick(&mut game, ENTER, 0.0);
        tick(&mut game, ENTER, 0.0);
        assert!(game.projectiles().is_empty());
    }
}
