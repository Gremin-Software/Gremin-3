use crate::config::OBSTACLE_COLLISION_THRESHOLD;
use crate::domain::entities::Lane;
use crate::domain::services::{
    check_coin_collection, check_collision, CollectionResult, CollisionResult,
};
use bevy::prelude::*;

use super::debris::spawn_debris_particles;
use super::{CoinMarker, GameLoopResource, ObstacleMarker};

#[derive(Component)]
pub struct ObstacleInstance {
    pub lane: Lane,
    pub distance: f32,
}

#[derive(Component)]
pub struct CoinInstance {
    pub lane: Lane,
    pub distance: f32,
    pub collected: bool,
}

pub fn check_bevy_collisions(
    mut commands: Commands,
    mut game_loop: ResMut<GameLoopResource>,
    obstacle_query: Query<(Entity, &ObstacleInstance, &Transform), With<ObstacleMarker>>,
    mut coin_query: Query<(&mut CoinInstance, &mut Visibility), With<CoinMarker>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    if game_loop.0.player.is_dead || game_loop.0.is_invincible() {
        return;
    }

    let player_distance = game_loop.0.distance;
    let player_lane = game_loop.0.player.lane;
    let is_jumping = game_loop.0.player.is_jumping;
    let jump_timer = game_loop.0.player.jump_timer;

    for (entity, obstacle, transform) in obstacle_query.iter() {
        let collision_domain = crate::domain::entities::Obstacle::new(
            crate::domain::entities::ObstacleType::Jump,
            obstacle.lane,
            obstacle.distance,
        );

        let player_for_collision = crate::domain::entities::Player {
            lane: player_lane,
            is_jumping,
            is_sliding: false,
            jump_timer,
            is_dead: false,
            lives: 0,
        };

        let result = check_collision(
            &player_for_collision,
            &collision_domain,
            player_distance,
            OBSTACLE_COLLISION_THRESHOLD,
        );

        if result == CollisionResult::Collision {
            spawn_debris_particles(
                &mut commands,
                &mut meshes,
                &mut materials,
                transform.translation.x,
                transform.translation.y,
                transform.translation.z,
            );

            commands.entity(entity).despawn();
            game_loop.0.take_damage();
            return;
        }
    }

    for (mut coin, mut visibility) in coin_query.iter_mut() {
        if coin.collected {
            continue;
        }

        let coin_domain = crate::domain::entities::Coin::new(coin.lane, coin.distance);

        let player_for_coin = crate::domain::entities::Player {
            lane: player_lane,
            is_jumping,
            is_sliding: false,
            jump_timer,
            is_dead: false,
            lives: 0,
        };

        let result = check_coin_collection(&player_for_coin, &coin_domain, player_distance, 1.5);

        if result == CollectionResult::Collected {
            coin.collected = true;
            *visibility = Visibility::Hidden;
            game_loop.0.score.add_coin(1);
        }
    }
}
