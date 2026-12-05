use super::enemy::{EnemyField, ProjectileImpact};
use macroquad::prelude::Vec2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExtraWeapon {
    Pitchfork,
    Scythe,
    Boomerang,
}

impl ExtraWeapon {
    fn index(self) -> usize {
        match self {
            Self::Pitchfork => 0,
            Self::Scythe => 1,
            Self::Boomerang => 2,
        }
    }
}

#[derive(Debug)]
pub struct Arsenal {
    unlocked: [bool; 3],
    cooldown: [f32; 3],
    damage_bonus: u16,
    interval_scale: f32,
    pitchfork: Option<(Vec2, Vec2, f32)>,
    scythe: Option<(Vec2, f32)>,
    boomerang: Option<Boomerang>,
}

impl Default for Arsenal {
    fn default() -> Self {
        Self {
            unlocked: [false; 3],
            cooldown: [0.0; 3],
            damage_bonus: 0,
            interval_scale: 1.0,
            pitchfork: None,
            scythe: None,
            boomerang: None,
        }
    }
}

impl Arsenal {
    const INTERVALS: [f32; 3] = [0.65, 1.3, 1.6];

    pub fn is_unlocked(&self, weapon: ExtraWeapon) -> bool {
        self.unlocked[weapon.index()]
    }

    pub(super) fn unlock(&mut self, weapon: ExtraWeapon) -> bool {
        let index = weapon.index();
        if self.unlocked[index] {
            return false;
        }
        self.unlocked[index] = true;
        true
    }

    pub(super) fn upgrade_damage(&mut self) {
        self.damage_bonus = self.damage_bonus.saturating_add(1);
    }

    pub(super) fn upgrade_attack_speed(&mut self) {
        self.interval_scale = (self.interval_scale * 0.8).max(0.05);
        for index in 0..3 {
            self.cooldown[index] = self.cooldown[index].min(self.interval(index));
        }
    }

    fn interval(&self, index: usize) -> f32 {
        (Self::INTERVALS[index] * self.interval_scale).max(0.05)
    }

    fn ready(&self, index: usize) -> bool {
        self.unlocked[index] && self.cooldown[index] <= 0.0
    }

    pub fn names(&self) -> String {
        let mut names = vec!["Slingshot"];
        for (weapon, name) in [
            (ExtraWeapon::Pitchfork, "Pitchfork"),
            (ExtraWeapon::Scythe, "Scythe"),
            (ExtraWeapon::Boomerang, "Boomerang"),
        ] {
            if self.is_unlocked(weapon) {
                names.push(name);
            }
        }
        names.join(", ")
    }

    pub fn pitchfork_effect(&self) -> Option<(Vec2, Vec2)> {
        self.pitchfork.map(|(from, to, _)| (from, to))
    }

    pub fn scythe_effect(&self) -> Option<Vec2> {
        self.scythe.map(|(center, _)| center)
    }

    pub fn boomerang_position(&self) -> Option<Vec2> {
        self.boomerang.as_ref().map(|shot| shot.position)
    }

    pub(super) fn tick(&mut self, dt: f32, origin: Vec2, enemies: &mut EnemyField) -> u32 {
        let dt = dt.max(0.0);
        let mut defeated = 0;
        for cooldown in &mut self.cooldown {
            *cooldown = (*cooldown - dt).max(0.0);
        }
        self.pitchfork = self
            .pitchfork
            .and_then(|(a, b, t)| (t > dt).then_some((a, b, t - dt)));
        self.scythe = self
            .scythe
            .and_then(|(a, t)| (t > dt).then_some((a, t - dt)));
        if let Some(shot) = &mut self.boomerang {
            let (keep, kills) = shot.advance(dt, enemies);
            defeated += kills;
            if !keep {
                self.boomerang = None;
            }
        }
        if self.ready(0) {
            if let Some(target) = nearest(enemies, origin, 54.0) {
                let damage = 2u16.saturating_add(self.damage_bonus);
                if let ProjectileImpact::Hit { defeated: killed } =
                    enemies.hit_projectile(target, 0.0, damage)
                {
                    defeated += u32::from(killed);
                    self.pitchfork = Some((origin, target, 0.18));
                    self.cooldown[0] = self.interval(0);
                }
            }
        }
        if self.ready(1) && enemies.overlaps_circle(origin, 90.0) {
            defeated += enemies.damage_area(origin, 90.0, 2u16.saturating_add(self.damage_bonus));
            self.scythe = Some((origin, 0.24));
            self.cooldown[1] = self.interval(1);
        }
        if self.ready(2) && self.boomerang.is_none() {
            if let Some(target) = nearest(enemies, origin, Boomerang::RANGE) {
                self.boomerang = Some(Boomerang::new(
                    origin,
                    target,
                    1u16.saturating_add(self.damage_bonus),
                ));
                self.cooldown[2] = self.interval(2);
            }
        }
        defeated
    }
}

fn nearest(enemies: &EnemyField, origin: Vec2, range: f32) -> Option<Vec2> {
    enemies
        .active()
        .iter()
        .map(|enemy| enemy.position())
        .filter(|position| position.distance_squared(origin) <= range * range)
        .min_by(|a, b| {
            a.distance_squared(origin)
                .total_cmp(&b.distance_squared(origin))
        })
}

#[derive(Debug)]
struct Boomerang {
    origin: Vec2,
    position: Vec2,
    direction: Vec2,
    distance_left: f32,
    returning: bool,
    hit_this_leg: bool,
    damage: u16,
}

impl Boomerang {
    const RANGE: f32 = 180.0;
    const SPEED: f32 = 300.0;
    const RADIUS: f32 = 7.0;

    fn new(origin: Vec2, target: Vec2, damage: u16) -> Self {
        Self {
            origin,
            position: origin,
            direction: (target - origin).try_normalize().unwrap_or(Vec2::X),
            distance_left: Self::RANGE,
            returning: false,
            hit_this_leg: false,
            damage,
        }
    }

    fn advance(&mut self, dt: f32, enemies: &mut EnemyField) -> (bool, u32) {
        let mut travel = dt.max(0.0) * Self::SPEED;
        let mut defeated = 0;
        while travel > 0.0 {
            let step = travel.min(self.distance_left).min(4.0);
            self.position += self.direction * step;
            self.distance_left -= step;
            travel -= step;
            if !self.hit_this_leg {
                if let ProjectileImpact::Hit { defeated: killed } =
                    enemies.hit_projectile(self.position, Self::RADIUS, self.damage)
                {
                    defeated += u32::from(killed);
                    self.hit_this_leg = true;
                }
            }
            if self.distance_left <= 0.0001 {
                if self.returning {
                    self.position = self.origin;
                    return (false, defeated);
                }
                self.returning = true;
                self.direction = -self.direction;
                self.distance_left = Self::RANGE;
                self.hit_this_leg = false;
            }
        }
        (true, defeated)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unlocks_are_unique_and_default_is_empty() {
        let mut arsenal = Arsenal::default();
        assert_eq!(arsenal.names(), "Slingshot");
        assert!(arsenal.unlock(ExtraWeapon::Pitchfork));
        assert!(!arsenal.unlock(ExtraWeapon::Pitchfork));
        assert!(arsenal.unlock(ExtraWeapon::Scythe));
        assert!(arsenal.unlock(ExtraWeapon::Boomerang));
        assert_eq!(arsenal.names(), "Slingshot, Pitchfork, Scythe, Boomerang");
    }

    #[test]
    fn pitchfork_hits_nearby_enemy_and_respects_cooldown() {
        let mut enemies = EnemyField::default();
        let arena = Vec2::new(800.0, 600.0);
        enemies.update(1.5, arena, arena * 0.5);
        let origin = enemies.active()[0].position() + Vec2::new(30.0, 0.0);
        let mut arsenal = Arsenal::default();
        arsenal.unlock(ExtraWeapon::Pitchfork);
        assert_eq!(arsenal.tick(0.0, origin, &mut enemies), 0);
        assert!((enemies.active()[0].health().fraction() - 1.0 / 3.0).abs() < 0.001);
        assert_eq!(arsenal.tick(0.1, origin, &mut enemies), 0);
        assert_eq!(arsenal.tick(0.6, origin, &mut enemies), 1);
        assert_eq!(enemies.experience_gems().len(), 1);
    }

    #[test]
    fn scythe_hits_multiple_enemies_and_drops_experience() {
        let mut enemies = EnemyField::default();
        let arena = Vec2::splat(100.0);
        let center = arena * 0.5;
        enemies.update(3.0, arena, center);
        assert_eq!(enemies.active().len(), 3);
        let mut arsenal = Arsenal::default();
        arsenal.unlock(ExtraWeapon::Scythe);
        arsenal.upgrade_damage();
        assert_eq!(arsenal.tick(0.0, center, &mut enemies), 3);
        assert_eq!(enemies.experience_gems().len(), 3);
    }

    #[test]
    fn boomerang_travels_outward_then_returns_to_launch_point() {
        let mut enemies = EnemyField::default();
        let origin = Vec2::splat(100.0);
        let mut shot = Boomerang::new(origin, origin + Vec2::X, 1);
        assert_eq!(shot.advance(0.6, &mut enemies), (true, 0));
        assert!(shot.returning);
        assert!(shot.position.distance(origin + Vec2::new(180.0, 0.0)) < 0.001);
        assert_eq!(shot.advance(0.7, &mut enemies), (false, 0));
        assert_eq!(shot.position, origin);
    }

    #[test]
    fn global_upgrades_apply_to_extra_weapons() {
        let mut arsenal = Arsenal::default();
        arsenal.upgrade_damage();
        arsenal.upgrade_attack_speed();
        assert_eq!(arsenal.damage_bonus, 1);
        assert!((arsenal.interval(0) - 0.52).abs() < 0.001);
        for _ in 0..100 {
            arsenal.upgrade_attack_speed();
        }
        assert!(arsenal.interval(0) >= 0.05);
    }
}
