use crate::config::DESPAWN_DISTANCE;
use bevy::prelude::*;

use super::{BevyTrackSegment, CoinMarker, GameLoopResource, ObstacleMarker};

pub fn despawn_behind_player(
    mut commands: Commands,
    game_loop: Res<GameLoopResource>,
    segment_query: Query<(Entity, &BevyTrackSegment)>,
    obstacle_query: Query<(Entity, &super::ObstacleInstance), With<ObstacleMarker>>,
    coin_query: Query<(Entity, &super::CoinInstance), With<CoinMarker>>,
) {
    let player_distance = game_loop.0.distance;
    let despawn_threshold = player_distance - DESPAWN_DISTANCE;

    for (entity, segment) in segment_query.iter() {
        if segment.start_distance + segment.length < despawn_threshold {
            commands.entity(entity).despawn();
        }
    }

    for (entity, obstacle) in obstacle_query.iter() {
        if obstacle.distance < despawn_threshold {
            commands.entity(entity).despawn();
        }
    }

    for (entity, coin) in coin_query.iter() {
        if coin.distance < despawn_threshold {
            commands.entity(entity).despawn();
        }
    }
}
