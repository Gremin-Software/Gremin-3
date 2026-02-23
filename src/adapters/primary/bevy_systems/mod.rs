mod camera;
mod cleanup;
mod collision;
mod debris;
mod player;
mod spawning;
mod ui;

pub use camera::update_camera_follow;
pub use cleanup::despawn_behind_player;
pub use collision::{check_bevy_collisions, CoinInstance, ObstacleInstance};
pub use debris::update_debris;
pub use player::{process_input, update_jump_visual, update_player_position};
pub use spawning::{
    spawn_initial_track, spawn_track_segments, GameAssets, SpawnState,
    TrackSegment as BevyTrackSegment,
};
pub use ui::{setup_ui, update_ui, GameOverText, LivesText};

use crate::application::GameLoop;
use bevy::prelude::*;

#[derive(Component)]
pub struct PlayerMarker;

#[derive(Component)]
pub struct ObstacleMarker;

#[derive(Component)]
pub struct CoinMarker;

#[derive(Resource, Default)]
pub struct GameLoopResource(pub GameLoop);
