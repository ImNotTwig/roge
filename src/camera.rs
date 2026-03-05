use std::time::{Duration, Instant};

use ggez::{glam::Vec2, graphics::Rect};

pub struct Camera {
    pub area: Rect,
    pub zoom: f32,
    target: Option<Rect>,
    delta: Option<Instant>,
}

impl Camera {
    pub fn new() -> Self {
        Self {
            area: Rect::new(0.0, 0.0, 1920.0, 1080.0),
            target: None,
            zoom: 1.0,
            delta: None,
        }
    }

    pub fn set_delta(&mut self) {
        self.delta = Some(Instant::now());
    }

    pub fn set_target(&mut self, target: Rect) {
        self.target = Some(target);
    }

    pub fn update_position(&mut self) {
        if let Some(delta) = self.delta
            && let Some(target) = self.target
        {
            let delta_diff = Instant::now() - delta;
            if delta_diff >= Duration::new(0, 16_600_000) {
                self.delta = Some(Instant::now());

                self.area.move_to(Vec2::new(
                    self.area.x + (target.x - self.area.x) * 0.15,
                    self.area.y + (target.y - self.area.y) * 0.15,
                ));
            }
        } else if let Some(target) = self.target {
            self.area = target;
        }
    }
}
