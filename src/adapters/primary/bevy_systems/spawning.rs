use crate::application::GameLoopState;
use crate::config::{LANE_WIDTH, SEGMENT_LENGTH};
use crate::domain::entities::Lane;
use crate::domain::services::track_generator::generate_segment_content;
use bevy::prelude::*;

use super::{CoinInstance, CoinMarker, GameLoopResource, ObstacleInstance, ObstacleMarker};

#[derive(Component)]
pub struct TrackSegment {
    pub start_distance: f32,
    pub length: f32,
}

#[derive(Resource)]
pub struct GameAssets {
    pub obstacle_mesh: Handle<Mesh>,
    pub coin_mesh: Handle<Mesh>,
    pub track_material: Handle<StandardMaterial>,
    pub obstacle_material: Handle<StandardMaterial>,
    pub coin_material: Handle<StandardMaterial>,
}

#[derive(Resource, Default)]
pub struct SpawnState {
    pub next_spawn_distance: f32,
}

pub fn spawn_initial_track(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut spawn_state: ResMut<SpawnState>,
) {
    commands.insert_resource(GameAssets {
        obstacle_mesh: meshes.add(Cuboid::new(2.0, 0.5, 0.5)),
        coin_mesh: meshes.add(Sphere::new(0.3)),
        track_material: materials.add(StandardMaterial {
            base_color: Color::srgb(0.3, 0.3, 0.3),
            ..default()
        }),
        obstacle_material: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.2, 0.2),
            ..default()
        }),
        coin_material: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.9, 0.0),
            ..default()
        }),
    });

    spawn_state.next_spawn_distance = 0.0;

    spawn_segment(&mut commands, 0.0, SEGMENT_LENGTH);
    spawn_segment(&mut commands, SEGMENT_LENGTH, SEGMENT_LENGTH);
}

fn spawn_segment(commands: &mut Commands, start_distance: f32, length: f32) {
    let content = generate_segment_content(start_distance, length, 0);

    commands.spawn((
        TrackSegment {
            start_distance,
            length,
        },
        Name::new(format!("TrackSegment_{}", start_distance)),
    ));

    for obstacle in content.obstacles {
        commands.spawn((
            ObstacleInstance {
                lane: obstacle.lane,
                distance: obstacle.distance,
            },
            ObstacleMarker,
            Name::new(format!("Obstacle_{}", obstacle.distance)),
        ));
    }

    for coin in content.coins {
        commands.spawn((
            CoinInstance {
                lane: coin.lane,
                distance: coin.distance,
                collected: false,
            },
            CoinMarker,
            Name::new(format!("Coin_{}", coin.distance)),
        ));
    }
}

pub fn spawn_track_segments(
    mut commands: Commands,
    game_loop: Res<GameLoopResource>,
    mut spawn_state: ResMut<SpawnState>,
    assets: Res<GameAssets>,
) {
    if game_loop.0.state != GameLoopState::Playing {
        return;
    }

    let player_distance = game_loop.0.distance;

    while spawn_state.next_spawn_distance < player_distance + SEGMENT_LENGTH * 2.0 {
        spawn_segment_with_visuals(
            &mut commands,
            spawn_state.next_spawn_distance,
            SEGMENT_LENGTH,
            &assets,
        );
        spawn_state.next_spawn_distance += SEGMENT_LENGTH;
    }
}

fn spawn_segment_with_visuals(
    commands: &mut Commands,
    start_distance: f32,
    length: f32,
    assets: &GameAssets,
) {
    let content = generate_segment_content(start_distance, length, 0);

    commands.spawn((
        TrackSegment {
            start_distance,
            length,
        },
        Name::new(format!("TrackSegment_{}", start_distance)),
    ));

    for obstacle in content.obstacles {
        let x_pos = match obstacle.lane {
            Lane::Left => -LANE_WIDTH,
            Lane::Center => 0.0,
            Lane::Right => LANE_WIDTH,
        };

        commands.spawn((
            Mesh3d(assets.obstacle_mesh.clone()),
            MeshMaterial3d(assets.obstacle_material.clone()),
            Transform::from_xyz(x_pos, 0.25, -obstacle.distance),
            ObstacleInstance {
                lane: obstacle.lane,
                distance: obstacle.distance,
            },
            ObstacleMarker,
            Name::new(format!("Obstacle_{}", obstacle.distance)),
        ));
    }

    for coin in content.coins {
        let x_pos = match coin.lane {
            Lane::Left => -LANE_WIDTH,
            Lane::Center => 0.0,
            Lane::Right => LANE_WIDTH,
        };

        commands.spawn((
            Mesh3d(assets.coin_mesh.clone()),
            MeshMaterial3d(assets.coin_material.clone()),
            Transform::from_xyz(x_pos, 1.0, -coin.distance),
            CoinInstance {
                lane: coin.lane,
                distance: coin.distance,
                collected: false,
            },
            CoinMarker,
            Name::new(format!("Coin_{}", coin.distance)),
        ));
    }
}
