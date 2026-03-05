use crate::components::Health;
use macroquad::prelude::Vec2;

pub struct Entity {
    pub health: Health,
    speed: f32,
    pub move_input: Vec2,
    pub pos: Vec2,
    next_pos: Vec2,
    pub size: f32,
}

impl Entity {
    pub fn new(max_health: i32, speed: f32, x: f32, y: f32, size: f32) -> Self {
        Self {
            health: Health::new(max_health),
            speed,
            move_input: Vec2::ZERO,
            pos: Vec2::new(x, y),
            next_pos: Vec2::new(x, y),
            size,
        }
    }

    // Shared movement logic
    pub fn update_position(&mut self) {
        self.next_pos = self.pos + self.move_input * self.speed;
        self.pos = self.next_pos;
    }
}
