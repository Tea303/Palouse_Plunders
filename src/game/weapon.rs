use super::Projectile;
use macroquad::prelude::Vec2;

#[derive(Debug)]
pub struct Weapon {
    damage: u16,
    projectile_speed: f32,
    fire_interval: f32,
    cooldown: f32,
}

impl Default for Weapon {
    fn default() -> Self {
        Self {
            damage: 1,
            projectile_speed: 380.0,
            fire_interval: 0.25,
            cooldown: 0.0,
        }
    }
}

impl Weapon {
    pub fn tick(&mut self, dt: f32) {
        self.cooldown = (self.cooldown - dt).max(0.0);
    }

    pub fn try_fire(&mut self, origin: Vec2, target: Vec2) -> Option<Projectile> {
        if self.cooldown > 0.0 {
            return None;
        }

        let projectile = Projectile::new(origin, target, self.projectile_speed, self.damage)?;
        self.cooldown = self.fire_interval;
        Some(projectile)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cooldown_blocks_early_shots_and_invalid_aim_does_not_spend_it() {
        let mut weapon = Weapon::default();
        assert!(weapon.try_fire(Vec2::ZERO, Vec2::ZERO).is_none());
        assert!(weapon.try_fire(Vec2::ZERO, Vec2::X).is_some());
        weapon.tick(0.125);
        assert!(weapon.try_fire(Vec2::ZERO, Vec2::X).is_none());
        weapon.tick(0.125);
        assert!(weapon.try_fire(Vec2::ZERO, Vec2::X).is_some());
    }
}
