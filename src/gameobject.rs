use crate::enemy::Enemy;
use macroquad::prelude::Vec2;

pub struct PlayerUpdateContext<'a> {
    pub enemies: &'a mut [Enemy],
}

pub struct EnemyUpdateContext {
    pub player_pos: Vec2,
}

pub trait Updatable<Ctx> {
    fn update(&mut self, ctx: Ctx);
}

pub trait GameObject {
    fn draw(&self);
    fn get_pos(&self) -> Vec2;
}
