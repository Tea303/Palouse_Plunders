use macroquad::prelude::Vec2;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    #[default]
    Menu,
    Playing,
    Paused,
}

pub struct FrameInput {
    pub enter: bool,
    pub escape: bool,
    pub fire_at: Option<Vec2>,
}
