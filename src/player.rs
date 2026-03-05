use crate::enemy::Enemy;
use crate::entity::Entity;
use crate::gameobject::{GameObject, PlayerUpdateContext, Updatable};
use caves::sqr_distance;
use macroquad::prelude::{GREEN, KeyCode, Vec2, draw_text, is_key_down, is_key_pressed};

pub struct Player {
    base: Entity,
    melee_range: f32,
    melee_damage: i32,
    try_melee: bool,
}

impl Player {
    pub fn new(
        max_health: i32,
        speed: f32,
        x: f32,
        y: f32,
        size: f32,
        melee_range: f32,
        melee_damage: i32,
    ) -> Self {
        Self {
            base: Entity::new(max_health, speed, x, y, size),
            melee_range,
            melee_damage,
            try_melee: false,
        }
    }

    fn handle_input(&mut self) -> bool {
        self.base.move_input = Vec2::ZERO;
        self.try_melee = false;

        if is_key_down(KeyCode::Up) {
            self.base.move_input.y -= 1.;
        }
        if is_key_down(KeyCode::Down) {
            self.base.move_input.y += 1.;
        }
        if is_key_down(KeyCode::Left) {
            self.base.move_input.x -= 1.;
        }
        if is_key_down(KeyCode::Right) {
            self.base.move_input.x += 1.;
        }
        if is_key_pressed(KeyCode::F) {
            self.try_melee = true;
        }

        self.base.move_input = self.base.move_input.normalize_or_zero();

        self.base.move_input != Vec2::ZERO
    }

    fn try_melee_atk(&mut self, targets: &mut [Enemy]) {
        let melee_range_sqr = self.melee_range * self.melee_range;
        for target in targets.iter_mut() {
            if sqr_distance(&self.base.pos, &target.get_pos()) < melee_range_sqr {
                target.take_damage(self.melee_damage);
            }
        }
    }
}

impl Updatable<PlayerUpdateContext<'_>> for Player {
    fn update(&mut self, ctx: PlayerUpdateContext<'_>) {
        self.handle_input();
        if self.try_melee {
            self.try_melee_atk(ctx.enemies)
        }
        self.base.update_position();
    }
}

impl GameObject for Player {
    fn draw(&self) {
        draw_text(
            "@",
            self.base.pos.x,
            self.base.pos.y + self.base.size,
            self.base.size * 2.,
            GREEN,
        );
    }

    fn get_pos(&self) -> Vec2 {
        self.base.pos
    }
}
