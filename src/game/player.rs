use macroquad::prelude::Vec2;

#[derive(Debug)]
pub(super) struct Player {
    pub(super) position: Vec2,
    health: u16,
    speed: f32,
    damage_cooldown: f32,
}

impl Default for Player {
    fn default() -> Self {
        Self {
            position: Vec2::ZERO,
            health: Self::MAX_HEALTH,
            speed: Self::SPEED,
            damage_cooldown: 0.0,
        }
    }
}

impl Player {
    const SPEED: f32 = 220.0;
    pub(super) const MAX_HEALTH: u16 = 100;
    const CONTACT_DAMAGE: u16 = 10;
    const DAMAGE_INTERVAL: f32 = 1.0;

    pub(super) fn health(&self) -> u16 {
        self.health
    }

    pub(super) fn update_contact(&mut self, touching_enemy: bool, seconds: f32) {
        self.damage_cooldown = (self.damage_cooldown - seconds).max(0.0);
        if touching_enemy && self.damage_cooldown == 0.0 && self.health > 0 {
            self.health = self.health.saturating_sub(Self::CONTACT_DAMAGE);
            self.damage_cooldown = Self::DAMAGE_INTERVAL;
        }
    }

    pub(super) fn upgrade_speed(&mut self) {
        self.speed = (self.speed * 1.1).min(1000.0);
    }

    #[cfg(test)]
    pub(super) fn move_in(&mut self, direction: Vec2, seconds: f32, arena: Vec2) {
        self.move_in_with_scenery(direction, seconds, arena, &[]);
    }

    pub(super) fn move_in_with_scenery(
        &mut self,
        direction: Vec2,
        seconds: f32,
        arena: Vec2,
        scenery: &[super::environment::Scenery],
    ) {
        let step = direction.normalize_or_zero() * self.speed * seconds;
        let inset = (arena * 0.5).min(Vec2::splat(super::PLAYER_RADIUS));
        let target = (self.position + step).clamp(inset, arena - inset);
        self.position = if scenery.is_empty() {
            target
        } else {
            super::collision::slide(
                self.position,
                target - self.position,
                super::PLAYER_RADIUS,
                scenery,
            )
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn speed_upgrades_stack_and_default_resets_speed() {
        let mut player = Player::default();
        player.upgrade_speed();
        player.upgrade_speed();
        assert!((player.speed - 266.2).abs() < 0.001);
        player.position = Vec2::splat(100.0);
        player.move_in(Vec2::X, 1.0, Vec2::splat(1000.0));
        assert!((player.position.x - 366.2).abs() < 0.001);
        assert_eq!(Player::default().speed, 220.0);
    }

    #[test]
    fn contact_damage_respects_cooldown() {
        let mut player = Player::default();
        assert_eq!(player.health(), 100);
        player.update_contact(false, 2.0);
        assert_eq!(player.health(), 100);
        player.update_contact(true, 0.0);
        assert_eq!(player.health(), 90);
        player.update_contact(true, 0.5);
        assert_eq!(player.health(), 90);
        player.update_contact(true, 0.5);
        assert_eq!(player.health(), 80);
    }

    #[test]
    fn cooldown_expires_while_away_from_enemies() {
        let mut player = Player::default();
        player.update_contact(true, 0.0);
        player.update_contact(false, 1.0);
        assert_eq!(player.health(), 90);
        player.update_contact(true, 0.0);
        assert_eq!(player.health(), 80);
    }

    #[test]
    fn damage_saturates_at_zero() {
        let mut player = Player::default();
        player.health = 5;
        player.update_contact(true, 0.0);
        assert_eq!(player.health(), 0);
        player.update_contact(true, 1.0);
        assert_eq!(player.health(), 0);
    }
}
