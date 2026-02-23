use crate::config::LANE_WIDTH;
use crate::domain::entities::Lane;
use crate::domain::ports::InputAction;
use bevy::prelude::*;

use super::{GameLoopResource, PlayerMarker};

pub fn process_input(keyboard: Res<ButtonInput<KeyCode>>, mut game_loop: ResMut<GameLoopResource>) {
    let game_loop = &mut game_loop.0;

    if game_loop.player.is_dead {
        return;
    }

    let action = if keyboard.just_pressed(KeyCode::ArrowLeft)
        || keyboard.just_pressed(KeyCode::KeyA)
    {
        Some(InputAction::MoveLeft)
    } else if keyboard.just_pressed(KeyCode::ArrowRight) || keyboard.just_pressed(KeyCode::KeyD) {
        Some(InputAction::MoveRight)
    } else if keyboard.just_pressed(KeyCode::Space) || keyboard.just_pressed(KeyCode::ArrowUp) {
        Some(InputAction::Jump)
    } else {
        None
    };

    match action {
        Some(InputAction::MoveLeft) => game_loop.player.move_left(),
        Some(InputAction::MoveRight) => game_loop.player.move_right(),
        Some(InputAction::Jump) => game_loop.player.jump(),
        _ => {}
    }
}

pub fn update_player_position(
    mut player_query: Query<&mut Transform, With<PlayerMarker>>,
    game_loop: Res<GameLoopResource>,
) {
    if let Ok(mut transform) = player_query.get_single_mut() {
        let x_position = match game_loop.0.player.lane {
            Lane::Left => -LANE_WIDTH,
            Lane::Center => 0.0,
            Lane::Right => LANE_WIDTH,
        };
        transform.translation.x = x_position;
        transform.translation.z = -game_loop.0.distance;
    }
}

pub fn update_jump_visual(
    mut player_query: Query<&mut Transform, With<PlayerMarker>>,
    game_loop: Res<GameLoopResource>,
) {
    if let Ok(mut transform) = player_query.get_single_mut() {
        let height = crate::domain::services::calculate_jump_height(
            game_loop.0.player.is_jumping,
            game_loop.0.player.jump_timer,
            crate::config::PLAYER_JUMP_DURATION,
        );
        transform.translation.y = 1.0 + height;
    }
}
