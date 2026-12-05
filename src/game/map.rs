use macroquad::prelude::{Rect, Vec2};

#[derive(Debug)]
pub struct WorldMap {
    size: Vec2,
}

impl Default for WorldMap {
    fn default() -> Self {
        Self {
            size: Vec2::new(1600.0, 1200.0),
        }
    }
}

impl WorldMap {
    pub fn size(&self) -> Vec2 {
        self.size
    }

    pub fn overview_rect(&self, viewport: Vec2) -> Rect {
        let viewport = viewport.max(Vec2::ONE);
        let scale = (self.size.x / viewport.x).max(self.size.y / viewport.y);
        let display = viewport * scale;
        let origin = (self.size - display) * 0.5;
        Rect::new(origin.x, origin.y, display.x, display.y)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_map_has_fixed_world_dimensions() {
        let map = WorldMap::default();
        assert_eq!(map.size(), Vec2::new(1600.0, 1200.0));
        let view = map.overview_rect(Vec2::new(800.0, 600.0));
        assert_eq!((view.x, view.y, view.w, view.h), (0.0, 0.0, 1600.0, 1200.0));
    }

    #[test]
    fn overview_fits_wide_and_tall_windows_without_stretching() {
        let map = WorldMap::default();
        for viewport in [Vec2::new(1200.0, 600.0), Vec2::new(400.0, 800.0)] {
            let view = map.overview_rect(viewport);
            assert!(view.x <= 0.0 && view.y <= 0.0);
            assert!(view.x + view.w >= map.size().x);
            assert!(view.y + view.h >= map.size().y);
            assert!((view.w / view.h - viewport.x / viewport.y).abs() < 0.001);
            assert!((view.x + view.w * 0.5 - map.size().x * 0.5).abs() < 0.001);
            assert!((view.y + view.h * 0.5 - map.size().y * 0.5).abs() < 0.001);
        }
    }

    #[test]
    fn overview_handles_zero_sized_viewport() {
        let map = WorldMap::default();
        let view = map.overview_rect(Vec2::ZERO);
        assert!(view.w.is_finite() && view.h.is_finite());
        assert!(view.w >= map.size().x && view.h >= map.size().y);
    }
}
