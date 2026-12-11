use macroquad::prelude::Vec2;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    #[default]
    Menu,
    Playing,
    Paused,
    GameOver,
    Victory,
    UpgradeSelection,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Upgrade {
    PalouseAbility(u8),

    PalouseFrostPulse,

    Damage,
    AttackSpeed,
    MovementSpeed,
    Regeneration,
    ExtraDash,
    UnlockPitchfork,
    UnlockScythe,
    UnlockBoomerang,
}

pub struct FrameInput {
    pub upgrade: Option<Upgrade>,
    pub enter: bool,
    pub escape: bool,
    pub dash: bool,
    pub movement: Vec2,
}
