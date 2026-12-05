use macroquad::prelude::Vec2;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    #[default]
    Menu,
    Playing,
    Paused,
    GameOver,
}

pub struct FrameInput {
    pub enter: bool,
    pub escape: bool,
    pub movement: Vec2,
}
