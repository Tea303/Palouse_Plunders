use macroquad::prelude::Vec2;

#[derive(Debug, Default)]
pub(super) struct Player {
    pub(super) position: Vec2,
}

impl Player {
    const SPEED: f32 = 220.0;

    pub(super) fn move_in(&mut self, direction: Vec2, seconds: f32, arena: Vec2) {
        let step = direction.normalize_or_zero() * Self::SPEED * seconds;
        let inset = (arena * 0.5).min(Vec2::splat(super::PLAYER_RADIUS));
        self.position = (self.position + step).clamp(inset, arena - inset);
    }
}
