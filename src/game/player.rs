use macroquad::prelude::Vec2;

#[derive(Debug)]
pub(super) struct Player {
    pub(super) position: Vec2,
    health: u16,
    speed: f32,
    speed_upgrades: u32,
    damage_cooldown: f32,
    slow_left: f32,
    max_dashes: u8,
    dash_slots: [bool; 4],
    charging_slot: Option<usize>,
    dashes_available: u8,
    dash_recharge_timer: f32,
    dash_timer: f32,
    dash_direction: Vec2,
    last_direction: Vec2,
}

impl Default for Player {
    fn default() -> Self {
        Self {
            position: Vec2::ZERO,
            health: Self::MAX_HEALTH,
            speed: Self::SPEED,
            speed_upgrades: 0,
            damage_cooldown: 0.0,
            slow_left: 0.0,
            max_dashes: 1,
            dash_slots: [true, false, false, false],
            charging_slot: None,
            dashes_available: 1,
            dash_recharge_timer: 0.0,
            dash_timer: 0.0,
            dash_direction: Vec2::X,
            last_direction: Vec2::X,
        }
    }
}

impl Player {
    const SPEED: f32 = 220.0;
    pub(super) const MAX_HEALTH: u16 = 100;
    const CONTACT_DAMAGE: u16 = 10;
    const DAMAGE_INTERVAL: f32 = 1.0;
    const INVINCIBLE: bool = false;
    const DASH_SPEED_MULTIPLIER: f32 = 3.1;
    const DASH_DURATION: f32 = 0.14;
    const DASH_RECHARGE: f32 = 2.2;
    pub(super) const MAX_DASHES: u8 = 4;

    pub(super) fn health(&self) -> u16 {
        self.health
    }

    pub(super) fn is_dashing(&self) -> bool {
        self.dash_timer > 0.0
    }

    pub(super) fn dash_status(&self) -> ([bool; 4], u8, Option<usize>, f32) {
        let progress = (self.dash_recharge_timer / Self::DASH_RECHARGE).clamp(0.0, 1.0);
        (
            self.dash_slots,
            self.max_dashes,
            self.charging_slot,
            progress,
        )
    }

    pub(super) fn upgrade_dash(&mut self) -> bool {
        if self.max_dashes >= Self::MAX_DASHES {
            return false;
        }
        self.dash_slots[usize::from(self.max_dashes)] = true;
        self.max_dashes += 1;
        true
    }

    pub(super) fn trigger_dash(&mut self, movement: Vec2) -> bool {
        if self.is_dashing() {
            return false;
        }
        let n = usize::from(self.max_dashes);
        let start = self.charging_slot.unwrap_or(0);
        let Some(slot) = (1..=n)
            .map(|offset| (start + n - offset) % n)
            .find(|&i| self.dash_slots[i])
        else {
            return false;
        };
        self.dash_slots[slot] = false;
        if self.charging_slot.is_none() {
            self.charging_slot = Some(slot);
            self.dash_recharge_timer = 0.0;
        }
        self.dash_timer = Self::DASH_DURATION;
        let dir = movement.normalize_or_zero();
        self.dash_direction = if dir.length_squared() > 0.0 {
            dir
        } else {
            self.last_direction
        };
        true
    }

    pub(super) fn tick_dash(&mut self, seconds: f32) {
        let dt = seconds.max(0.0);
        self.dash_timer = (self.dash_timer - dt).max(0.0);
        if self.charging_slot.is_some() {
            self.dash_recharge_timer += dt;
            while self.dash_recharge_timer >= Self::DASH_RECHARGE {
                let Some(slot) = self.charging_slot else {
                    break;
                };
                self.dash_recharge_timer -= Self::DASH_RECHARGE;
                self.dash_slots[slot] = true;
                let n = usize::from(self.max_dashes);
                self.charging_slot = (1..=n)
                    .map(|offset| (slot + n - offset) % n)
                    .find(|&i| !self.dash_slots[i]);
                if self.charging_slot.is_none() {
                    self.dash_recharge_timer = 0.0;
                    break;
                }
            }
        }
    }

    pub(super) fn update_contact(&mut self, touching_enemy: bool, seconds: f32) {
        self.damage_cooldown = (self.damage_cooldown - seconds).max(0.0);
        if touching_enemy && self.damage_cooldown == 0.0 && self.health > 0 && !self.is_dashing() {
            if !Self::INVINCIBLE {
                self.health = self.health.saturating_sub(Self::CONTACT_DAMAGE);
            }
            self.damage_cooldown = Self::DAMAGE_INTERVAL;
        }
    }

    pub(super) fn receive_special_hit(
        &mut self,
        hit: super::enemy_attacks::EnemyHit,
        arena: Vec2,
        scenery: &[super::environment::Scenery],
    ) {
        if self.damage_cooldown > 0.0 || self.health == 0 || self.is_dashing() {
            return;
        }
        if !Self::INVINCIBLE {
            self.health = self.health.saturating_sub(hit.damage);
        }
        self.damage_cooldown = Self::DAMAGE_INTERVAL;
        self.slow_left = self.slow_left.max(hit.slow);
        let inset = (arena * 0.5).min(Vec2::splat(super::PLAYER_RADIUS));
        let target = (self.position + hit.knockback).clamp(inset, arena - inset);
        self.position = super::collision::slide(
            self.position,
            target - self.position,
            super::PLAYER_RADIUS,
            scenery,
        );
    }

    pub(super) fn heal(&mut self, amount: u16) -> u16 {
        if self.health == 0 {
            return 0;
        }
        let before = self.health;
        self.health = self.health.saturating_add(amount).min(Self::MAX_HEALTH);
        self.health - before
    }

    pub fn speed_upgrades(&self) -> u32 {
        self.speed_upgrades
    }

    pub(super) fn upgrade_speed(&mut self) {
        self.speed = (self.speed * 1.1).min(320.0);
        self.speed_upgrades += 1;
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
        let norm = direction.normalize_or_zero();
        if norm.length_squared() > 0.0 {
            self.last_direction = norm;
        }
        let slowed = seconds.max(0.0).min(self.slow_left);
        self.slow_left = (self.slow_left - seconds.max(0.0)).max(0.0);
        let step = if self.is_dashing() {
            self.dash_direction
                * (self.speed.min(320.0) * Self::DASH_SPEED_MULTIPLIER)
                * seconds.max(0.0)
        } else {
            norm * self.speed.min(320.0) * (seconds - slowed * 0.35)
        };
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
    fn special_hit_applies_damage_slow_and_bounded_knockback() {
        let mut player = Player::default();
        player.position = Vec2::splat(50.0);
        let arena = Vec2::splat(200.0);
        let hit = super::super::enemy_attacks::EnemyHit {
            damage: 20,
            slow: 1.0,
            knockback: Vec2::new(-100.0, 0.0),
        };
        player.receive_special_hit(hit, arena, &[]);
        assert_eq!(player.health(), 80);
        assert_eq!(player.position.x, 13.0);
        player.receive_special_hit(hit, arena, &[]);
        assert_eq!(player.health(), 80);
        player.move_in(Vec2::X, 0.5, arena);
        assert!((player.position.x - 84.5).abs() < 0.001);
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

#[cfg(test)]
mod palouse_speed_cap_v014_tests {
    use super::*;
    #[test]
    fn player_speed_never_exceeds_320_from_upgrades() {
        let mut p = Player::default();
        for _ in 0..100 {
            p.upgrade_speed();
        }
        assert_eq!(p.speed, 320.0);
    }
}
