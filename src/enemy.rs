use crate::entity::Entity;
use crate::gameobject::{EnemyUpdateContext, GameObject, Updatable};
use caves::sqr_distance;
use macroquad::prelude::{RED, Vec2, draw_text};

pub struct Enemy {
    base: Entity,
}

impl Enemy {
    pub fn new(max_health: i32, speed: f32, x: f32, y: f32, size: f32) -> Self {
        Self {
            base: Entity::new(max_health, speed, x, y, size),
        }
    }

    pub fn take_damage(&mut self, amount: i32) {
        self.base.health.damage(amount);
    }
}

impl Updatable<EnemyUpdateContext> for Enemy {
    fn update(&mut self, ctx: EnemyUpdateContext) {
        self.base.move_input = Vec2::ZERO;

        let target = ctx.player_pos;
        let dist_sqr = sqr_distance(&self.base.pos, &target);

        self.base.move_input = (target - self.base.pos).normalize_or_zero();
        if dist_sqr < 10000. {
            self.base.move_input *= Vec2::new(-1., -1.);
        }
        self.base.update_position();
    }
}

impl GameObject for Enemy {
    fn draw(&self) {
        draw_text(
            "E",
            self.base.pos.x,
            self.base.pos.y + self.base.size,
            self.base.size * 2.,
            RED,
        );
    }

    fn get_pos(&self) -> Vec2 {
        self.base.pos
    }
}
