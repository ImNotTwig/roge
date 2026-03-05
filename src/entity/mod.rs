use std::time::Instant;

use ggez::glam::{UVec2, Vec2};

use crate::item::Item;

pub mod player;

pub struct Visual {
    pub location: Vec2,
    pub frame_delta: Instant,
}

pub trait Entity {
    fn inventory(&self) -> [Option<Item>; 255];
    fn location(&self) -> Vec2;
    fn set_location(&mut self, l: Vec2);
}

pub trait VisualEntity {
    fn update_visual(&mut self);
    fn visual_location(&self) -> Vec2;
}
