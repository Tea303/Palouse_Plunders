use super::enemy::{EnemyField, ProjectileImpact};
use macroquad::prelude::Vec2;

#[derive(Debug)]
pub struct Projectile {
    pub position: Vec2,
    velocity: Vec2,
    damage: u16,
    time_left: f32,
}

impl Projectile {
    pub const RADIUS: f32 = 4.0;
    const LIFETIME: f32 = 2.0;

    pub fn new(position: Vec2, target: Vec2, speed: f32, damage: u16) -> Option<Self> {
        let direction = (target - position).try_normalize()?;
        Some(Self {
            position,
            velocity: direction * speed,
            damage,
            time_left: Self::LIFETIME,
        })
    }

    /// Returns whether to keep the projectile and whether it defeated an enemy.
    pub fn update(&mut self, dt: f32, arena_size: Vec2, enemies: &mut EnemyField) -> (bool, bool) {
        let travel_time = dt.min(self.time_left);
        self.time_left -= travel_time;
        let step_count =
            ((travel_time * self.velocity.length() / Self::RADIUS).ceil() as usize).max(1);
        let step = self.velocity * (travel_time / step_count as f32);

        for _ in 0..step_count {
            self.position += step;
            let margin = Vec2::splat(Self::RADIUS);
            if !self.position.cmpge(-margin).all()
                || !self.position.cmple(arena_size + margin).all()
            {
                return (false, false);
            }
            if let ProjectileImpact::Hit { defeated } =
                enemies.hit_projectile(self.position, Self::RADIUS, self.damage)
            {
                return (false, defeated);
            }
        }
        (self.time_left > 0.0, false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moves_toward_aim_and_expires_when_it_leaves_the_arena() {
        let mut shot =
            Projectile::new(Vec2::splat(100.0), Vec2::new(120.0, 100.0), 380.0, 1).unwrap();
        let mut enemies = EnemyField::default();
        let arena = Vec2::splat(300.0);
        assert_eq!(shot.update(0.25, arena, &mut enemies), (true, false));
        assert!(shot.position.distance(Vec2::new(195.0, 100.0)) < 0.01);
        assert_eq!(shot.update(0.5, arena, &mut enemies), (false, false));
    }

    #[test]
    fn expires_in_bounds_after_lifetime_and_rejects_zero_direction() {
        assert!(Projectile::new(Vec2::ZERO, Vec2::ZERO, 380.0, 1).is_none());
        let mut shot = Projectile::new(Vec2::ZERO, Vec2::X, 380.0, 1).unwrap();
        let mut enemies = EnemyField::default();
        assert_eq!(
            shot.update(3.0, Vec2::splat(2000.0), &mut enemies),
            (false, false)
        );
        assert!((shot.position.x - 760.0).abs() < 0.01);
    }
}
