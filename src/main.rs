mod components;
mod enemy;
mod entity;
mod spacialgrid;
mod gameobject;
mod player;

use enemy::Enemy;
use gameobject::{EnemyUpdateContext, GameObject, PlayerUpdateContext, Updatable};
use macroquad::prelude::*;
use player::Player;

#[macroquad::main("Game")]
async fn main() {
    let mut player = Player::new(100, 3.0, 100., 100., 20., 100., 10);
    let mut enemies: Vec<Enemy> = vec![Enemy::new(50, 2.0, 30., 300., 20.),Enemy::new(50, 2.0, 100., 300., 20.),Enemy::new(50, 2.0, 300., 150., 20.),Enemy::new(50, 2.0, 350., 200., 20.),Enemy::new(50, 2.0, 30., 30., 20.)];

    loop {
        clear_background(BLACK);

        player.update(PlayerUpdateContext {
            enemies: enemies.as_mut_slice(),
        });

        let player_pos = player.get_pos();
        for enemy in enemies.iter_mut() {
            enemy.update(EnemyUpdateContext { player_pos });
        }

        player.draw();
        for enemy in enemies.iter() {
            enemy.draw();
        }

        next_frame().await;
    }
}
