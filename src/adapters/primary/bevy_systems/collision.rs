use crate::config::OBSTACLE_COLLISION_THRESHOLD;
use crate::domain::entities::Lane;
use crate::domain::services::{
    check_coin_collection, check_collision, CollectionResult, CollisionResult,
};
use bevy::prelude::*;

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
    mut game_loop: ResMut<GameLoopResource>,
    obstacle_query: Query<&ObstacleInstance, With<ObstacleMarker>>,
    mut coin_query: Query<(&mut CoinInstance, &mut Visibility), With<CoinMarker>>,
) {
    let game_loop = &mut game_loop.0;

    if game_loop.player.is_dead {
        return;
    }

    let player_distance = game_loop.distance;
    let player = &game_loop.player;

    for obstacle in obstacle_query.iter() {
        let collision_domain = crate::domain::entities::Obstacle::new(
            crate::domain::entities::ObstacleType::Jump,
            obstacle.lane,
            obstacle.distance,
        );

        let result = check_collision(
            player,
            &collision_domain,
            player_distance,
            OBSTACLE_COLLISION_THRESHOLD,
        );

        if result == CollisionResult::Collision {
            game_loop.player.is_dead = true;
            return;
        }
    }

    for (mut coin, mut visibility) in coin_query.iter_mut() {
        if coin.collected {
            continue;
        }

        let coin_domain = crate::domain::entities::Coin::new(coin.lane, coin.distance);
        let result = check_coin_collection(player, &coin_domain, player_distance, 1.5);

        if result == CollectionResult::Collected {
            coin.collected = true;
            *visibility = Visibility::Hidden;
            game_loop.score.add_coin(1);
        }
    }
}
