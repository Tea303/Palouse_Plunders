use macroquad::prelude::{Vec2, vec2};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnemyKind {
    Crawler,
    Jackrabbit,
    Coyote,
    Brute,
    Boss,
}

impl EnemyKind {
    pub fn radius(self) -> f32 {
        match self {
            Self::Crawler => 11.0,
            Self::Jackrabbit => 7.0,
            Self::Coyote => 14.0,
            Self::Brute => 20.0,
            Self::Boss => 30.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExperienceGem {
    pub position: Vec2,
    pub value: u32,
}

impl ExperienceGem {
    pub const RADIUS: f32 = 5.0;
}

#[derive(Debug, PartialEq, Eq)]
pub enum ProjectileImpact {
    Miss,
    Hit { defeated: bool },
}

#[derive(Debug)]
pub struct Health {
    current: u16,
    max: u16,
}

impl Health {
    fn new(max: u16) -> Self {
        Self { current: max, max }
    }

    fn take_damage(&mut self, amount: u16) {
        self.current = self.current.saturating_sub(amount);
    }

    pub fn fraction(&self) -> f32 {
        f32::from(self.current) / f32::from(self.max)
    }

    fn is_dead(&self) -> bool {
        self.current == 0
    }
}

pub trait Enemy: std::fmt::Debug {
    fn kind(&self) -> EnemyKind;
    fn position(&self) -> Vec2;
    fn health(&self) -> &Health;
    fn take_damage(&mut self, amount: u16);
    #[cfg(test)]
    fn advance(&mut self, player_position: Vec2, seconds: f32) {
        self.advance_with_scenery(player_position, seconds, &[]);
    }
    fn advance_with_scenery(
        &mut self,
        player_position: Vec2,
        seconds: f32,
        scenery: &[super::environment::Scenery],
    );
}

#[derive(Debug)]
struct Crawler {
    position: Vec2,
    health: Health,
}

impl Crawler {
    fn new(position: Vec2) -> Self {
        Self {
            position,
            health: Health::new(3),
        }
    }
}

impl Enemy for Crawler {
    fn kind(&self) -> EnemyKind {
        EnemyKind::Crawler
    }

    fn position(&self) -> Vec2 {
        self.position
    }

    fn health(&self) -> &Health {
        &self.health
    }

    fn take_damage(&mut self, amount: u16) {
        self.health.take_damage(amount);
    }

    fn advance_with_scenery(
        &mut self,
        player_position: Vec2,
        seconds: f32,
        scenery: &[super::environment::Scenery],
    ) {
        self.position = super::collision::chase_with_scenery(
            self.position,
            player_position,
            58.0 * seconds,
            self.kind().radius(),
            scenery,
        );
    }
}

#[derive(Debug)]
struct Jackrabbit {
    position: Vec2,
    health: Health,
}

impl Jackrabbit {
    fn new(position: Vec2) -> Self {
        Self {
            position,
            health: Health::new(2),
        }
    }
}

impl Enemy for Jackrabbit {
    fn kind(&self) -> EnemyKind {
        EnemyKind::Jackrabbit
    }

    fn position(&self) -> Vec2 {
        self.position
    }

    fn health(&self) -> &Health {
        &self.health
    }

    fn take_damage(&mut self, amount: u16) {
        self.health.take_damage(amount);
    }

    fn advance_with_scenery(
        &mut self,
        player_position: Vec2,
        seconds: f32,
        scenery: &[super::environment::Scenery],
    ) {
        self.position = super::collision::chase_with_scenery(
            self.position,
            player_position,
            105.0 * seconds,
            self.kind().radius(),
            scenery,
        );
    }
}

#[derive(Debug)]
struct WaveEnemy {
    kind: EnemyKind,
    position: Vec2,
    health: Health,
    speed: f32,
}

impl WaveEnemy {
    fn new(kind: EnemyKind, position: Vec2, health: u16, speed: f32) -> Self {
        Self {
            kind,
            position,
            health: Health::new(health),
            speed,
        }
    }
}

impl Enemy for WaveEnemy {
    fn kind(&self) -> EnemyKind {
        self.kind
    }
    fn position(&self) -> Vec2 {
        self.position
    }
    fn health(&self) -> &Health {
        &self.health
    }
    fn take_damage(&mut self, amount: u16) {
        self.health.take_damage(amount);
    }
    fn advance_with_scenery(
        &mut self,
        player_position: Vec2,
        seconds: f32,
        scenery: &[super::environment::Scenery],
    ) {
        self.position = super::collision::chase_with_scenery(
            self.position,
            player_position,
            self.speed * seconds,
            self.kind.radius(),
            scenery,
        );
    }
}

const SPAWN_PADDING: f32 = 18.0;
const MAX_ENEMIES: usize = 120;
const WAVE_SECONDS: f64 = 60.0;
pub(super) const RUN_SECONDS: f64 = 900.0;

fn wave_number(elapsed: f64) -> u32 {
    ((elapsed / WAVE_SECONDS).floor() as u32 + 1).min(15)
}

fn spawn_interval(elapsed: f64) -> f64 {
    match wave_number(elapsed) {
        1 => 1.0,
        2 => 0.75,
        3..=5 => 0.5,
        6..=10 => 0.375,
        _ => 0.25,
    }
}

fn regular_kind(elapsed: f64, n: usize) -> EnemyKind {
    match wave_number(elapsed) {
        1 => EnemyKind::Crawler,
        2 => {
            if n % 2 == 0 {
                EnemyKind::Crawler
            } else {
                EnemyKind::Jackrabbit
            }
        }
        3..=5 => [EnemyKind::Crawler, EnemyKind::Jackrabbit, EnemyKind::Coyote][n % 3],
        6..=10 => [
            EnemyKind::Crawler,
            EnemyKind::Jackrabbit,
            EnemyKind::Coyote,
            EnemyKind::Brute,
        ][n % 4],
        _ => [
            EnemyKind::Coyote,
            EnemyKind::Jackrabbit,
            EnemyKind::Brute,
            EnemyKind::Coyote,
        ][n % 4],
    }
}

#[derive(Debug)]
pub struct EnemyField {
    active: Vec<Box<dyn Enemy>>,
    experience_gems: Vec<ExperienceGem>,
    elapsed: f64,
    next_spawn: f64,
    spawn_count: usize,
}

impl Default for EnemyField {
    fn default() -> Self {
        Self {
            active: Vec::new(),
            experience_gems: Vec::new(),
            elapsed: 0.0,
            next_spawn: 1.0,
            spawn_count: 0,
        }
    }
}

impl EnemyField {
    pub(super) fn elapsed(&self) -> f32 {
        self.elapsed as f32
    }

    pub(super) fn wave(&self) -> u32 {
        wave_number(self.elapsed)
    }

    pub(super) fn bosses_alive(&self) -> usize {
        self.active
            .iter()
            .filter(|enemy| enemy.kind() == EnemyKind::Boss)
            .count()
    }

    pub(super) fn victory_ready(&self) -> bool {
        self.elapsed >= RUN_SECONDS && self.bosses_alive() == 0
    }

    pub fn active(&self) -> &[Box<dyn Enemy>] {
        &self.active
    }

    pub fn experience_gems(&self) -> &[ExperienceGem] {
        &self.experience_gems
    }

    pub fn collect_experience(&mut self, position: Vec2, radius: f32) -> u32 {
        let reach = radius + ExperienceGem::RADIUS;
        let mut collected = 0u32;
        self.experience_gems.retain(|gem| {
            if position.distance_squared(gem.position) <= reach * reach {
                collected = collected.saturating_add(gem.value);
                false
            } else {
                true
            }
        });
        collected
    }

    pub fn overlaps_circle(&self, position: Vec2, radius: f32) -> bool {
        self.active.iter().any(|enemy| {
            let reach = radius + enemy.kind().radius();
            position.distance_squared(enemy.position()) <= reach * reach
        })
    }

    /// Applies a non-piercing hit to the closest overlapping enemy at a
    /// projectile's current position. A projectile system should discard the
    /// projectile on Hit and keep it on Miss.
    pub fn hit_projectile(&mut self, position: Vec2, radius: f32, damage: u16) -> ProjectileImpact {
        let target = self
            .active
            .iter()
            .enumerate()
            .filter_map(|(index, enemy)| {
                let distance_squared = position.distance_squared(enemy.position());
                let reach = radius + enemy.kind().radius();
                (distance_squared <= reach * reach).then_some((index, distance_squared))
            })
            .min_by(|(_, a), (_, b)| a.total_cmp(b));
        match target {
            Some((index, _)) => ProjectileImpact::Hit {
                defeated: self.damage_enemy(index, damage),
            },
            None => ProjectileImpact::Miss,
        }
    }

    pub(super) fn damage_area(&mut self, origin: Vec2, radius: f32, damage: u16) -> u32 {
        let mut defeated = 0;
        for index in (0..self.active.len()).rev() {
            let enemy = &self.active[index];
            let reach = radius + enemy.kind().radius();
            if origin.distance_squared(enemy.position()) <= reach * reach {
                defeated += u32::from(self.damage_enemy(index, damage));
            }
        }
        defeated
    }

    /// Damages the indexed enemy and removes it if its health reaches zero.
    fn damage_enemy(&mut self, index: usize, amount: u16) -> bool {
        let enemy = &mut self.active[index];
        enemy.take_damage(amount);
        if enemy.health().is_dead() {
            let position = enemy.position();
            let value = if enemy.kind() == EnemyKind::Boss {
                10
            } else {
                1
            };
            self.active.remove(index);
            self.experience_gems.push(ExperienceGem { position, value });
            true
        } else {
            false
        }
    }

    #[cfg(test)]
    pub fn update(&mut self, seconds: f32, arena_size: Vec2, player_position: Vec2) {
        self.update_with_scenery(seconds, arena_size, player_position, &[]);
    }

    pub fn update_with_scenery(
        &mut self,
        seconds: f32,
        arena_size: Vec2,
        player_position: Vec2,
        scenery: &[super::environment::Scenery],
    ) {
        let end = self.elapsed + f64::from(seconds.max(0.0));
        while self.elapsed < end {
            let boundary = ((self.elapsed / WAVE_SECONDS).floor() + 1.0) * WAVE_SECONDS;
            let next = end.min(self.next_spawn).min(boundary);
            self.advance_all(player_position, (next - self.elapsed) as f32, scenery);
            self.elapsed = next;
            if next == self.next_spawn {
                let regular = self.active.len() - self.bosses_alive();
                if regular < MAX_ENEMIES {
                    self.spawn(arena_size);
                }
                self.next_spawn = next + spawn_interval(next);
            }
            if next == boundary {
                let minute = (next / WAVE_SECONDS) as u32;
                if matches!(minute, 5 | 10 | 15) {
                    self.spawn_boss(arena_size, minute);
                }
            }
        }
    }

    fn advance_all(
        &mut self,
        player_position: Vec2,
        seconds: f32,
        scenery: &[super::environment::Scenery],
    ) {
        for enemy in &mut self.active {
            enemy.advance_with_scenery(player_position, seconds, scenery);
        }
    }

    fn spawn(&mut self, arena_size: Vec2) {
        let n = self.spawn_count;
        let lane = [0.50, 0.25, 0.75][(n / 4) % 3];
        let position = match n % 4 {
            0 => vec2(-SPAWN_PADDING, arena_size.y * lane),
            1 => vec2(arena_size.x * lane, -SPAWN_PADDING),
            2 => vec2(arena_size.x + SPAWN_PADDING, arena_size.y * lane),
            _ => vec2(arena_size.x * lane, arena_size.y + SPAWN_PADDING),
        };
        let kind = regular_kind(self.elapsed, n);
        let enemy: Box<dyn Enemy> = match kind {
            EnemyKind::Crawler => Box::new(Crawler::new(position)),
            EnemyKind::Jackrabbit => Box::new(Jackrabbit::new(position)),
            EnemyKind::Coyote => Box::new(WaveEnemy::new(kind, position, 6, 130.0)),
            EnemyKind::Brute => Box::new(WaveEnemy::new(kind, position, 14, 85.0)),
            EnemyKind::Boss => unreachable!(),
        };
        self.active.push(enemy);
        self.spawn_count += 1;
    }

    fn spawn_boss(&mut self, arena_size: Vec2, minute: u32) {
        let (position, health, speed) = match minute {
            5 => (vec2(-40.0, arena_size.y * 0.5), 80, 75.0),
            10 => (vec2(arena_size.x + 40.0, arena_size.y * 0.5), 160, 90.0),
            15 => (vec2(arena_size.x * 0.5, -40.0), 300, 110.0),
            _ => return,
        };
        self.active.push(Box::new(WaveEnemy::new(
            EnemyKind::Boss,
            position,
            health,
            speed,
        )));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn experience_collection_removes_only_overlapping_gems() {
        let mut field = EnemyField::default();
        field.experience_gems.extend([
            ExperienceGem {
                position: Vec2::ZERO,
                value: 1,
            },
            ExperienceGem {
                position: vec2(18.0, 0.0),
                value: 2,
            },
            ExperienceGem {
                position: vec2(18.1, 0.0),
                value: 1,
            },
        ]);
        assert_eq!(field.collect_experience(Vec2::ZERO, 13.0), 3);
        assert_eq!(field.experience_gems().len(), 1);
        assert_eq!(field.collect_experience(Vec2::ZERO, 13.0), 0);
        assert_eq!(field.collect_experience(vec2(18.1, 0.0), 13.0), 1);
        assert!(field.experience_gems().is_empty());
    }

    #[test]
    fn player_collision_handles_empty_field_and_crawler_contact() {
        let mut field = EnemyField::default();
        let radius = crate::game::PLAYER_RADIUS;
        assert!(!field.overlaps_circle(Vec2::ZERO, radius));
        field.active.push(Box::new(Crawler::new(Vec2::ZERO)));
        assert!(field.overlaps_circle(Vec2::ZERO, radius));
        assert!(field.overlaps_circle(vec2(24.0, 0.0), radius));
        assert!(!field.overlaps_circle(vec2(24.1, 0.0), radius));
    }

    #[test]
    fn player_collision_uses_each_enemy_radius_and_checks_all_enemies() {
        let mut field = EnemyField::default();
        let radius = crate::game::PLAYER_RADIUS;
        field.active.push(Box::new(Crawler::new(vec2(100.0, 0.0))));
        field.active.push(Box::new(Jackrabbit::new(Vec2::ZERO)));
        assert!(field.overlaps_circle(vec2(20.0, 0.0), radius));
        assert!(!field.overlaps_circle(vec2(20.1, 0.0), radius));
        assert!(field.overlaps_circle(vec2(100.0, 0.0), radius));
    }

    #[test]
    fn spawns_at_intervals_outside_each_edge() {
        let size = vec2(800.0, 600.0);
        let mut field = EnemyField::default();

        field.update(0.75, size, size / 2.0);
        assert!(field.active().is_empty());
        field.update(0.25, size, size / 2.0);
        assert_eq!(field.active().len(), 1);
        assert!(field.active()[0].position().x < 0.0);
        field.update(1.0, size, size / 2.0);
        assert_eq!(field.active().len(), 2);
        assert!(field.active()[1].position().y < 0.0);
        field.update(1.0, size, size / 2.0);
        assert_eq!(field.active()[2].kind(), EnemyKind::Crawler);
        assert!(field.active()[2].position().x > size.x);
        field.update(1.0, size, size / 2.0);
        assert_eq!(field.active().len(), 4);
        assert!(field.active()[3].position().y > size.y);
    }

    #[test]
    fn movement_scales_with_time_and_tracks_latest_player_position() {
        let mut enemy = Crawler::new(Vec2::ZERO);
        enemy.advance(vec2(100.0, 0.0), 0.5);
        assert_eq!(enemy.position(), vec2(29.0, 0.0));
        enemy.advance(vec2(29.0, 100.0), 0.25);
        assert_eq!(enemy.position(), vec2(29.0, 14.5));
    }

    #[test]
    fn enemy_types_move_at_different_speeds_and_stop_at_target() {
        let mut enemies: Vec<Box<dyn Enemy>> = vec![
            Box::new(Crawler::new(Vec2::ZERO)),
            Box::new(Jackrabbit::new(Vec2::ZERO)),
        ];
        let target = vec2(100.0, 0.0);
        for enemy in &mut enemies {
            enemy.advance(target, 0.5);
        }
        assert!(enemies[1].position().x > enemies[0].position().x);
        for enemy in &mut enemies {
            enemy.advance(target, 2.0);
            enemy.advance(target, 0.0);
            assert_eq!(enemy.position(), target);
        }
    }

    #[test]
    fn catch_up_moves_new_enemies_only_after_their_spawn_time() {
        let size = vec2(800.0, 600.0);
        let mut field = EnemyField::default();
        field.update(1.5, size, size / 2.0);
        assert_eq!(field.active().len(), 1);
        assert_eq!(field.active()[0].position(), vec2(11.0, 300.0));
        field.update(0.5, size, size / 2.0);
        assert_eq!(field.active().len(), 2);
    }

    #[test]
    fn spawns_speed_up_in_tiers_and_reset_with_a_new_field() {
        let size = vec2(800.0, 600.0);
        let center = size / 2.0;
        let mut field = EnemyField::default();
        field.update(59.0, size, center);
        assert_eq!(field.wave(), 1);
        assert_eq!(field.active().len(), 59);
        assert!(
            field
                .active()
                .iter()
                .all(|e| e.kind() == EnemyKind::Crawler)
        );
        field.update(1.0, size, center);
        assert_eq!(field.wave(), 2);
        assert_eq!(field.active().len(), 60);
        assert_eq!(field.active()[59].kind(), EnemyKind::Jackrabbit);
        field.update(0.5, size, center);
        assert_eq!(field.active().len(), 60);
        field.update(0.25, size, center);
        assert_eq!(field.active().len(), 61);
        assert_eq!(regular_kind(120.0, 2), EnemyKind::Coyote);
        assert_eq!(regular_kind(300.0, 3), EnemyKind::Brute);
        assert_eq!(spawn_interval(600.0), 0.25);
        let mut fresh = EnemyField::default();
        fresh.update(0.75, size, center);
        assert!(fresh.active().is_empty());
        fresh.update(0.25, size, center);
        assert_eq!(fresh.active().len(), 1);
        assert_eq!(fresh.wave(), 1);
    }

    #[test]
    fn caps_active_enemies_after_a_long_run() {
        let size = vec2(800.0, 600.0);
        let mut field = EnemyField::default();
        field.update(300.0, size, size / 2.0);
        assert_eq!(field.active().len() - field.bosses_alive(), MAX_ENEMIES);
        assert_eq!(field.bosses_alive(), 1);
    }

    #[test]
    fn bosses_spawn_once_at_exact_milestones() {
        let size = vec2(800.0, 600.0);
        let center = size * 0.5;
        let mut field = EnemyField::default();
        field.update(299.0, size, center);
        assert_eq!(field.bosses_alive(), 0);
        field.update(1.0, size, center);
        assert_eq!(field.bosses_alive(), 1);
        field.update(300.0, size, center);
        assert_eq!(field.bosses_alive(), 2);
        field.update(300.0, size, center);
        assert_eq!(field.bosses_alive(), 3);
        field.update(1.0, size, center);
        assert_eq!(field.bosses_alive(), 3);
        assert!(!field.victory_ready());
        field.damage_area(center, 2000.0, u16::MAX);
        assert!(field.victory_ready());
        field.update(60.0, size, center);
        assert_eq!(field.bosses_alive(), 0);
    }

    #[test]
    fn bosses_have_more_health_and_drop_bonus_experience() {
        let mut field = EnemyField::default();
        field.spawn_boss(vec2(800.0, 600.0), 5);
        let position = field.active()[0].position();
        assert_eq!(
            field.hit_projectile(position, 4.0, 3),
            ProjectileImpact::Hit { defeated: false }
        );
        assert_eq!(
            field.hit_projectile(position, 4.0, 77),
            ProjectileImpact::Hit { defeated: true }
        );
        assert_eq!(field.experience_gems()[0].value, 10);
        assert!(!field.victory_ready());
    }

    #[test]
    fn experience_drops_only_on_death_at_enemy_position() {
        let mut field = EnemyField::default();
        let position = vec2(40.0, 50.0);
        field.active.push(Box::new(Crawler::new(position)));
        assert_eq!(
            field.hit_projectile(Vec2::ZERO, 2.0, 1),
            ProjectileImpact::Miss
        );
        assert!(field.experience_gems().is_empty());
        assert_eq!(
            field.hit_projectile(position, 2.0, 1),
            ProjectileImpact::Hit { defeated: false }
        );
        assert!(field.experience_gems().is_empty());
        assert_eq!(
            field.hit_projectile(position, 2.0, 2),
            ProjectileImpact::Hit { defeated: true }
        );
        assert_eq!(
            field.experience_gems(),
            &[ExperienceGem { position, value: 1 }]
        );
        assert_eq!(
            field.hit_projectile(position, 2.0, 5),
            ProjectileImpact::Miss
        );
        assert_eq!(field.experience_gems().len(), 1);
        field
            .active
            .push(Box::new(Jackrabbit::new(position + Vec2::X)));
        assert_eq!(
            field.hit_projectile(position + Vec2::X, 2.0, 2),
            ProjectileImpact::Hit { defeated: true }
        );
        assert_eq!(field.experience_gems().len(), 2);
        assert_eq!(field.experience_gems()[1].position, position + Vec2::X);
    }

    #[test]
    fn projectile_miss_leaves_health_unchanged_and_edge_contact_hits() {
        let mut field = EnemyField::default();
        field.active.push(Box::new(Crawler::new(Vec2::ZERO)));
        assert_eq!(
            field.hit_projectile(vec2(14.0, 0.0), 2.0, 1),
            ProjectileImpact::Miss
        );
        assert_eq!(field.active()[0].health().fraction(), 1.0);
        assert_eq!(
            field.hit_projectile(vec2(13.0, 0.0), 2.0, 1),
            ProjectileImpact::Hit { defeated: false }
        );
        assert_eq!(field.active()[0].health().fraction(), 2.0 / 3.0);
    }

    #[test]
    fn one_projectile_damages_only_the_closest_enemy_and_removes_it_on_death() {
        let mut field = EnemyField::default();
        field.active.push(Box::new(Crawler::new(vec2(5.0, 0.0))));
        field.active.push(Box::new(Jackrabbit::new(Vec2::ZERO)));
        assert_eq!(
            field.hit_projectile(Vec2::ZERO, 2.0, 2),
            ProjectileImpact::Hit { defeated: true }
        );
        assert_eq!(field.active().len(), 1);
        assert_eq!(field.active()[0].kind(), EnemyKind::Crawler);
        assert_eq!(field.active()[0].health().fraction(), 1.0);
    }
}
