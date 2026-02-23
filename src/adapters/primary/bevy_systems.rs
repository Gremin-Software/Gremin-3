use crate::application::{GameLoop, GameState};
use crate::domain::entities::Lane;
use crate::domain::ports::InputAction;
use bevy::prelude::*;

/// Marker component for the player entity.
#[derive(Component)]
pub struct PlayerMarker;

/// Marker component for obstacles.
#[derive(Component)]
pub struct ObstacleMarker;

/// Marker component for coins.
#[derive(Component)]
pub struct CoinMarker;

/// Resource holding the game loop state.
#[derive(Resource, Default)]
pub struct GameLoopResource(pub GameLoop);

/// Bevy system for processing player input.
pub fn process_input(keyboard: Res<ButtonInput<KeyCode>>, mut game_loop: ResMut<GameLoopResource>) {
    let action = if keyboard.just_pressed(KeyCode::ArrowLeft)
        || keyboard.just_pressed(KeyCode::KeyA)
    {
        Some(InputAction::MoveLeft)
    } else if keyboard.just_pressed(KeyCode::ArrowRight) || keyboard.just_pressed(KeyCode::KeyD) {
        Some(InputAction::MoveRight)
    } else if keyboard.just_pressed(KeyCode::Space) || keyboard.just_pressed(KeyCode::ArrowUp) {
        Some(InputAction::Jump)
    } else if keyboard.just_pressed(KeyCode::ArrowDown) || keyboard.just_pressed(KeyCode::KeyS) {
        Some(InputAction::Slide)
    } else if keyboard.just_pressed(KeyCode::Escape) {
        Some(InputAction::Pause)
    } else {
        None
    };

    if let Some(InputAction::Pause) = action {
        if game_loop.0.state == GameState::Playing {
            game_loop.0.pause();
        } else if game_loop.0.state == GameState::Paused {
            game_loop.0.resume();
        }
    }
}

/// Bevy system for updating player position based on lane.
pub fn update_player_position(
    mut player_query: Query<&mut Transform, With<PlayerMarker>>,
    game_loop: Res<GameLoopResource>,
) {
    if let Ok(mut transform) = player_query.get_single_mut() {
        let x_position = match game_loop.0.player.lane {
            Lane::Left => -2.0,
            Lane::Center => 0.0,
            Lane::Right => 2.0,
        };
        transform.translation.x = x_position;
    }
}

/// Bevy system for updating game state.
pub fn update_game_state(time: Res<Time>, mut game_loop: ResMut<GameLoopResource>) {
    if game_loop.0.state == GameState::Playing {
        game_loop.0.distance += time.delta_secs() * 10.0;
    }
}
