pub mod arsenal;
mod collision;
pub mod enemy;
pub mod environment;
pub mod map;
mod player;
mod projectile;
mod state;
mod weapon;

use player::Player;
use weapon::Weapon;

use enemy::{Enemy, EnemyField};
use macroquad::prelude::Vec2;

pub use projectile::Projectile;
pub use state::{FrameInput, Screen, Upgrade};

pub const PLAYER_RADIUS: f32 = 13.0;

#[derive(Debug, Default)]
pub struct Game {
    screen: Screen,
    elapsed: f32,
    enemies: EnemyField,
    defeated: u32,
    experience: u32,
    pending_upgrades: u32,
    projectiles: Vec<Projectile>,
    weapon: Weapon,
    arsenal: arsenal::Arsenal,
    player: Player,
}

impl Game {
    pub fn screen(&self) -> Screen {
        self.screen
    }

    pub fn player_position(&self) -> Vec2 {
        self.player.position
    }

    pub fn player_touching_enemy(&self) -> bool {
        self.enemies
            .overlaps_circle(self.player.position, PLAYER_RADIUS)
    }

    pub fn player_health(&self) -> u16 {
        self.player.health()
    }

    pub fn player_max_health(&self) -> u16 {
        Player::MAX_HEALTH
    }

    pub fn elapsed(&self) -> f32 {
        self.elapsed
    }

    pub fn wave(&self) -> u32 {
        self.enemies.wave()
    }

    pub fn bosses_alive(&self) -> usize {
        self.enemies.bosses_alive()
    }

    pub fn enemies(&self) -> &[Box<dyn Enemy>] {
        self.enemies.active()
    }

    pub fn projectiles(&self) -> &[Projectile] {
        &self.projectiles
    }

    pub fn experience_gems(&self) -> &[enemy::ExperienceGem] {
        self.enemies.experience_gems()
    }

    pub fn experience(&self) -> u32 {
        self.experience
    }

    pub fn level_progress(&self) -> (u32, u32, u32) {
        let mut level = 1;
        let mut remaining = self.experience;
        while remaining >= level * 5 {
            remaining -= level * 5;
            level += 1;
        }
        (level, remaining, level * 5)
    }

    pub fn pending_upgrades(&self) -> u32 {
        self.pending_upgrades
    }

    pub fn arsenal(&self) -> &arsenal::Arsenal {
        &self.arsenal
    }

    fn gain_experience(&mut self, collected: u32) {
        if collected == 0 {
            return;
        }
        let previous_level = self.level_progress().0;
        self.experience = self.experience.saturating_add(collected);
        let gained_levels = self.level_progress().0 - previous_level;
        if gained_levels > 0 {
            self.pending_upgrades += gained_levels;
            self.screen = Screen::UpgradeSelection;
        }
    }

    fn choose_upgrade(&mut self, upgrade: Upgrade) {
        if self.pending_upgrades == 0 {
            return;
        }
        match upgrade {
            Upgrade::Damage => {
                self.weapon.upgrade_damage();
                self.arsenal.upgrade_damage();
            }
            Upgrade::AttackSpeed => {
                self.weapon.upgrade_attack_speed();
                self.arsenal.upgrade_attack_speed();
            }
            Upgrade::MovementSpeed => self.player.upgrade_speed(),
            Upgrade::UnlockPitchfork => {
                if !self.arsenal.unlock(arsenal::ExtraWeapon::Pitchfork) {
                    return;
                }
            }
            Upgrade::UnlockScythe => {
                if !self.arsenal.unlock(arsenal::ExtraWeapon::Scythe) {
                    return;
                }
            }
            Upgrade::UnlockBoomerang => {
                if !self.arsenal.unlock(arsenal::ExtraWeapon::Boomerang) {
                    return;
                }
            }
        }
        self.pending_upgrades -= 1;
        if self.pending_upgrades == 0 {
            self.screen = Screen::Playing;
        }
    }

    pub fn defeated(&self) -> u32 {
        self.defeated
    }

    /// Returns false when the player exits from the menu.
    #[cfg(test)]
    pub fn update(&mut self, input: FrameInput, delta_time: f32, arena_size: Vec2) -> bool {
        self.update_with_scenery(input, delta_time, arena_size, &[])
    }

    pub fn update_with_scenery(
        &mut self,
        input: FrameInput,
        delta_time: f32,
        arena_size: Vec2,
        scenery: &[environment::Scenery],
    ) -> bool {
        match self.screen {
            Screen::Menu | Screen::GameOver | Screen::Victory if input.enter => {
                self.elapsed = 0.0;
                self.enemies = EnemyField::default();
                self.defeated = 0;
                self.experience = 0;
                self.pending_upgrades = 0;
                self.projectiles.clear();
                self.weapon = Weapon::default();
                self.arsenal = arsenal::Arsenal::default();
                self.player = Player::default();
                self.player.position = arena_size * 0.5;
                self.screen = Screen::Playing;
            }
            Screen::Menu if input.escape => return false,
            Screen::Playing if input.escape => self.screen = Screen::Paused,
            Screen::Playing => {
                self.player
                    .move_in_with_scenery(input.movement, delta_time, arena_size, scenery);
                let player_position = self.player.position;
                self.enemies
                    .update_with_scenery(delta_time, arena_size, player_position, scenery);
                self.elapsed = self.enemies.elapsed();
                self.projectiles.retain_mut(|shot| {
                    let (keep, defeated) = shot.update(delta_time, arena_size, &mut self.enemies);
                    self.defeated += u32::from(defeated);
                    keep
                });
                let touching_enemy = self.player_touching_enemy();
                self.player.update_contact(touching_enemy, delta_time);
                if self.player.health() == 0 {
                    self.screen = Screen::GameOver;
                    return true;
                }
                if self.enemies.victory_ready() {
                    self.screen = Screen::Victory;
                    return true;
                }
                let collected = self
                    .enemies
                    .collect_experience(player_position, PLAYER_RADIUS);
                self.gain_experience(collected);
                if self.screen == Screen::UpgradeSelection {
                    return true;
                }
                self.weapon.tick(delta_time);
                if let Some(shot) = self
                    .weapon
                    .auto_fire(player_position, self.enemies.active())
                {
                    self.projectiles.push(shot);
                }
                self.defeated += self
                    .arsenal
                    .tick(delta_time, player_position, &mut self.enemies);
                if self.enemies.victory_ready() {
                    self.screen = Screen::Victory;
                }
            }
            Screen::UpgradeSelection => {
                if let Some(upgrade) = input.upgrade {
                    self.choose_upgrade(upgrade);
                }
            }
            Screen::Paused if input.escape => self.screen = Screen::Playing,
            Screen::Paused if input.enter => self.screen = Screen::Menu,
            Screen::GameOver | Screen::Victory if input.escape => self.screen = Screen::Menu,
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
        game.update(input, seconds, size)
    }

    const ENTER: FrameInput = FrameInput {
        upgrade: None,
        enter: true,
        escape: false,
        movement: Vec2::ZERO,
    };
    const ESCAPE: FrameInput = FrameInput {
        upgrade: None,
        enter: false,
        escape: true,
        movement: Vec2::ZERO,
    };
    const NO_INPUT: FrameInput = FrameInput {
        upgrade: None,
        enter: false,
        escape: false,
        movement: Vec2::ZERO,
    };

    fn choose(game: &mut Game, upgrade: Upgrade) {
        tick(
            game,
            FrameInput {
                upgrade: Some(upgrade),
                ..NO_INPUT
            },
            0.0,
        );
    }

    #[test]
    fn victory_requires_fifteen_minutes_and_defeating_all_bosses() {
        let mut game = Game::default();
        let arena = Vec2::new(800.0, 600.0);
        game.update(ENTER, 0.0, arena);
        game.enemies.update(899.0, arena, arena * 0.5);
        game.enemies.damage_area(arena * 0.5, 2000.0, u16::MAX);
        game.enemies.collect_experience(arena * 0.5, 2000.0);
        game.update(NO_INPUT, 0.0, arena);
        assert_eq!(game.screen(), Screen::Playing);
        game.enemies.update(1.0, arena, arena * 0.5);
        game.update(NO_INPUT, 0.0, arena);
        assert_eq!(game.screen(), Screen::Playing);
        assert_eq!(game.bosses_alive(), 1);
        game.enemies.damage_area(arena * 0.5, 2000.0, u16::MAX);
        game.update(NO_INPUT, 0.0, arena);
        assert_eq!(game.screen(), Screen::Victory);
        game.update(NO_INPUT, 10.0, arena);
        assert_eq!(game.elapsed(), 900.0);
        game.update(ENTER, 0.0, arena);
        assert_eq!(game.screen(), Screen::Playing);
        assert_eq!(game.wave(), 1);
        assert_eq!(game.elapsed(), 0.0);
        assert_eq!(game.bosses_alive(), 0);
    }

    #[test]
    fn weapons_unlock_once_and_reset_on_new_run() {
        let mut game = Game::default();
        tick(&mut game, ENTER, 0.0);
        game.gain_experience(5);
        choose(&mut game, Upgrade::UnlockPitchfork);
        assert!(game.arsenal().is_unlocked(arsenal::ExtraWeapon::Pitchfork));
        game.gain_experience(10);
        choose(&mut game, Upgrade::UnlockPitchfork);
        assert_eq!(game.pending_upgrades(), 1);
        choose(&mut game, Upgrade::UnlockScythe);
        assert_eq!(game.pending_upgrades(), 0);
        tick(&mut game, ESCAPE, 0.0);
        tick(&mut game, ENTER, 0.0);
        tick(&mut game, ENTER, 0.0);
        assert_eq!(game.arsenal().names(), "Slingshot");
    }

    #[test]
    fn upgrade_selection_freezes_gameplay_and_resumes_after_choice() {
        let mut game = Game::default();
        tick(&mut game, ENTER, 0.0);
        tick(&mut game, NO_INPUT, 1.5);
        game.gain_experience(5);
        assert_eq!(game.screen(), Screen::UpgradeSelection);
        assert_eq!(game.pending_upgrades(), 1);
        let elapsed = game.elapsed();
        let position = game.player_position();
        let enemy_position = game.enemies()[0].position();
        tick(
            &mut game,
            FrameInput {
                movement: Vec2::X,
                ..NO_INPUT
            },
            10.0,
        );
        assert_eq!(game.elapsed(), elapsed);
        assert_eq!(game.player_position(), position);
        assert_eq!(game.enemies()[0].position(), enemy_position);
        choose(&mut game, Upgrade::MovementSpeed);
        assert_eq!(game.pending_upgrades(), 0);
        assert_eq!(game.screen(), Screen::Playing);
        assert_eq!(game.elapsed(), elapsed);
        tick(
            &mut game,
            FrameInput {
                movement: Vec2::X,
                ..NO_INPUT
            },
            0.5,
        );
        assert!((game.player_position().x - position.x - 121.0).abs() < 0.001);
    }

    #[test]
    fn multiple_levels_queue_choices_and_new_run_resets_upgrades() {
        let mut game = Game::default();
        tick(&mut game, ENTER, 0.0);
        game.gain_experience(15);
        assert_eq!(game.pending_upgrades(), 2);
        choose(&mut game, Upgrade::Damage);
        assert_eq!(game.screen(), Screen::UpgradeSelection);
        assert_eq!(game.pending_upgrades(), 1);
        choose(&mut game, Upgrade::AttackSpeed);
        assert_eq!(game.screen(), Screen::Playing);
        assert_eq!(game.pending_upgrades(), 0);
        game.gain_experience(15);
        choose(&mut game, Upgrade::MovementSpeed);
        tick(&mut game, ESCAPE, 0.0);
        tick(&mut game, ENTER, 0.0);
        tick(&mut game, ENTER, 0.0);
        assert_eq!(game.level_progress(), (1, 0, 5));
        assert_eq!(game.pending_upgrades(), 0);
        let center = game.player_position();
        tick(
            &mut game,
            FrameInput {
                movement: Vec2::X,
                ..NO_INPUT
            },
            0.5,
        );
        assert!((game.player_position().x - center.x - 110.0).abs() < 0.001);
    }

    fn finish_run(game: &mut Game) {
        let arena = Vec2::new(80.0, 80.0);
        game.update(ENTER, 0.0, arena);
        for _ in 0..9 {
            game.player.update_contact(true, 1.0);
        }
        assert_eq!(game.player_health(), 10);
        game.update(NO_INPUT, 2.0, arena);
        assert_eq!(game.player_health(), 0);
        assert_eq!(game.screen(), Screen::GameOver);
    }

    #[test]
    fn fatal_contact_ends_run_and_freezes_gameplay() {
        let mut game = Game::default();
        finish_run(&mut game);
        let elapsed = game.elapsed();
        let defeated = game.defeated();
        let position = game.player_position();
        let enemies: Vec<_> = game
            .enemies()
            .iter()
            .map(|enemy| enemy.position())
            .collect();
        let shots: Vec<_> = game
            .projectiles()
            .iter()
            .map(|shot| shot.position)
            .collect();
        tick(
            &mut game,
            FrameInput {
                movement: Vec2::ONE,
                ..NO_INPUT
            },
            10.0,
        );
        assert_eq!(game.screen(), Screen::GameOver);
        assert_eq!(game.elapsed(), elapsed);
        assert_eq!(game.defeated(), defeated);
        assert_eq!(game.player_position(), position);
        assert_eq!(game.player_health(), 0);
        assert_eq!(
            game.enemies()
                .iter()
                .map(|enemy| enemy.position())
                .collect::<Vec<_>>(),
            enemies
        );
        assert_eq!(
            game.projectiles()
                .iter()
                .map(|shot| shot.position)
                .collect::<Vec<_>>(),
            shots
        );
    }

    #[test]
    fn game_over_enter_restarts_with_fresh_state() {
        let mut game = Game::default();
        finish_run(&mut game);
        game.defeated = 5;
        tick(&mut game, ENTER, 0.0);
        assert_eq!(game.screen(), Screen::Playing);
        assert_eq!(game.player_health(), game.player_max_health());
        assert_eq!(game.elapsed(), 0.0);
        assert_eq!(game.defeated(), 0);
        assert_eq!(game.player_position(), Vec2::new(400.0, 300.0));
        assert!(game.enemies().is_empty());
        assert!(game.projectiles().is_empty());
        game.player.update_contact(true, 0.0);
        assert_eq!(game.player_health(), 90);
    }

    #[test]
    fn game_over_escape_returns_to_menu() {
        let mut game = Game::default();
        finish_run(&mut game);
        assert!(tick(&mut game, ESCAPE, 0.0));
        assert_eq!(game.screen(), Screen::Menu);
        assert!(tick(&mut game, ENTER, 0.0));
        assert_eq!(game.screen(), Screen::Playing);
        assert_eq!(game.player_health(), game.player_max_health());
    }

    #[test]
    fn contact_damages_player_and_new_run_resets_health() {
        let mut game = Game::default();
        let arena = Vec2::new(80.0, 80.0);
        game.update(ENTER, 0.0, arena);
        assert_eq!(game.player_health(), game.player_max_health());
        game.update(NO_INPUT, 2.0, arena);
        assert!(game.player_touching_enemy());
        assert_eq!(game.player_health(), 90);
        game.update(ESCAPE, 0.0, arena);
        game.update(NO_INPUT, 10.0, arena);
        assert_eq!(game.player_health(), 90);
        game.update(ESCAPE, 0.0, arena);
        game.update(NO_INPUT, 0.0, arena);
        assert_eq!(game.player_health(), 90);
        game.update(ESCAPE, 0.0, arena);
        game.update(ENTER, 0.0, arena);
        game.update(ENTER, 0.0, arena);
        assert_eq!(game.player_health(), 100);
        assert!(!game.player_touching_enemy());
    }

    #[test]
    fn movement_normalizes_diagonals_and_clamps_to_arena() {
        let mut game = Game::default();
        tick(&mut game, ENTER, 0.0);
        let center = game.player_position();
        let diagonal = || FrameInput {
            movement: Vec2::ONE,
            ..NO_INPUT
        };

        tick(&mut game, diagonal(), 0.5);
        assert!((game.player_position().distance(center) - 110.0).abs() < 0.001);
        tick(&mut game, diagonal(), 4.0);
        assert_eq!(game.player_position(), Vec2::new(787.0, 587.0));

        tick(&mut game, ESCAPE, 0.0);
        tick(
            &mut game,
            FrameInput {
                movement: -Vec2::ONE,
                ..NO_INPUT
            },
            1.0,
        );
        assert_eq!(game.player_position(), Vec2::new(787.0, 587.0));
        tick(&mut game, ENTER, 0.0);
        tick(&mut game, ENTER, 0.0);
        assert_eq!(game.player_position(), center);
    }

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
    fn automatic_shots_defeat_an_enemy_without_input() {
        let mut game = Game::default();
        tick(&mut game, ENTER, 0.0);
        tick(&mut game, NO_INPUT, 1.0);
        assert_eq!(game.enemies().len(), 1);
        assert!(game.projectiles().is_empty()); // First enemy is still out of range.

        for _ in 0..80 {
            tick(&mut game, NO_INPUT, 0.0625);
        }
        assert!(game.defeated() > 0);
    }

    #[test]
    fn leveling_uses_increasing_thresholds_and_carries_extra_experience() {
        let mut game = Game::default();
        for (total, expected) in [
            (0, (1, 0, 5)),
            (4, (1, 4, 5)),
            (5, (2, 0, 10)),
            (12, (2, 7, 10)),
            (15, (3, 0, 15)),
            (34, (4, 4, 20)),
            (50, (5, 0, 25)),
        ] {
            game.experience = total;
            assert_eq!(game.level_progress(), expected);
        }
    }

    #[test]
    fn collecting_a_gem_can_level_up_and_restart_resets_level() {
        let mut game = Game::default();
        let arena = Vec2::new(800.0, 600.0);
        tick(&mut game, ENTER, 0.0);
        game.experience = 4;
        game.enemies.update(2.0, arena, game.player.position);
        let position = game.enemies.active()[0].position();
        assert_eq!(
            game.enemies.hit_projectile(position, 4.0, 3),
            enemy::ProjectileImpact::Hit { defeated: true }
        );
        game.player.position = position;
        tick(&mut game, NO_INPUT, 0.0);
        assert_eq!(game.experience(), 5);
        assert_eq!(game.level_progress(), (2, 0, 10));
        assert_eq!(game.screen(), Screen::UpgradeSelection);
        choose(&mut game, Upgrade::Damage);
        tick(&mut game, ESCAPE, 0.0);
        tick(&mut game, ENTER, 0.0);
        tick(&mut game, ENTER, 0.0);
        assert_eq!(game.level_progress(), (1, 0, 5));
    }

    #[test]
    fn leveling_handles_maximum_total_experience() {
        let mut game = Game::default();
        game.experience = u32::MAX;
        let (level, progress, required) = game.level_progress();
        assert!(progress < required);
        assert_eq!(required, level * 5);
        assert_eq!(
            5 * u64::from(level - 1) * u64::from(level) / 2 + u64::from(progress),
            u64::from(u32::MAX)
        );
    }

    #[test]
    fn walking_over_gem_collects_once_and_restart_clears_experience() {
        let mut game = Game::default();
        let arena = Vec2::new(800.0, 600.0);
        tick(&mut game, ENTER, 0.0);
        assert_eq!(game.experience(), 0);
        game.enemies.update(2.0, arena, game.player.position);
        let position = game.enemies.active()[0].position();
        assert_eq!(
            game.enemies.hit_projectile(position, 4.0, 3),
            enemy::ProjectileImpact::Hit { defeated: true }
        );
        game.player.position = position;
        tick(&mut game, ESCAPE, 0.0);
        tick(&mut game, NO_INPUT, 1.0);
        assert_eq!(game.experience(), 0);
        assert_eq!(game.experience_gems().len(), 1);
        tick(&mut game, ESCAPE, 0.0);
        tick(&mut game, NO_INPUT, 0.0);
        assert_eq!(game.experience(), 1);
        assert!(game.experience_gems().is_empty());
        tick(&mut game, NO_INPUT, 0.0);
        assert_eq!(game.experience(), 1);
        tick(&mut game, ESCAPE, 0.0);
        tick(&mut game, ENTER, 0.0);
        tick(&mut game, ENTER, 0.0);
        assert_eq!(game.experience(), 0);
    }

    #[test]
    fn defeated_enemies_drop_gems_and_new_runs_clear_them() {
        let mut game = Game::default();
        tick(&mut game, ENTER, 0.0);
        assert!(game.experience_gems().is_empty());
        for _ in 0..96 {
            tick(&mut game, NO_INPUT, 0.0625);
        }
        assert!(game.defeated() > 0);
        assert_eq!(
            game.experience_gems().len() + game.experience() as usize,
            game.defeated() as usize
        );
        while game.screen() == Screen::UpgradeSelection {
            choose(&mut game, Upgrade::Damage);
        }
        let gems = game.experience_gems().to_vec();
        tick(&mut game, ESCAPE, 0.0);
        tick(&mut game, NO_INPUT, 10.0);
        assert_eq!(game.experience_gems(), gems.as_slice());
        tick(&mut game, ENTER, 0.0);
        tick(&mut game, ENTER, 0.0);
        assert!(game.experience_gems().is_empty());
    }

    #[test]
    fn pausing_freezes_shots_and_starting_over_clears_them() {
        let mut game = Game::default();
        tick(&mut game, ENTER, 0.0);
        tick(&mut game, NO_INPUT, 3.0);
        let initial = game.projectiles()[0].position;
        tick(&mut game, NO_INPUT, 0.125);
        let moved = game.projectiles()[0].position;
        assert_ne!(moved, initial);
        tick(&mut game, ESCAPE, 0.0);
        tick(&mut game, NO_INPUT, 3.0);
        assert_eq!(game.projectiles().len(), 1);
        assert_eq!(game.projectiles()[0].position, moved);
        tick(&mut game, ENTER, 0.0);
        tick(&mut game, ENTER, 0.0);
        assert!(game.projectiles().is_empty());
    }
}
