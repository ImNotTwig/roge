use std::time::{Duration, Instant};

use crate::{
    entity::{Entity, Visual, VisualEntity},
    item::Item,
};
use ggez::glam::{UVec2, Vec2};

pub struct Player {
    pub inventory: [Option<Item>; 255],
    pub location: Vec2,
    pub visual: Visual,
}

impl VisualEntity for Player {
    fn update_visual(&mut self) {
        let delta_diff = Instant::now() - self.visual.frame_delta;
        if delta_diff >= Duration::new(0, 16_600_000) {
            self.visual.frame_delta = Instant::now();

            self.visual.location += Vec2::new(
                (self.location.x - self.visual.location.x) * 0.2,
                (self.location.y - self.visual.location.y) * 0.2,
            );
        }
    }
    fn visual_location(&self) -> Vec2 {
        self.visual.location
    }
}

impl Entity for Player {
    fn inventory(&self) -> [Option<Item>; 255] {
        self.inventory.clone()
    }
    fn location(&self) -> Vec2 {
        self.location
    }
    fn set_location(&mut self, l: Vec2) {
        self.location = l;
    }
}
