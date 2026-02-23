use bevy::prelude::*;

use super::PlayerMarker;

pub fn update_camera_follow(
    mut camera_query: Query<&mut Transform, (With<Camera3d>, Without<PlayerMarker>)>,
    player_query: Query<&Transform, With<PlayerMarker>>,
) {
    if let Ok(player_transform) = player_query.get_single() {
        if let Ok(mut camera_transform) = camera_query.get_single_mut() {
            let target_pos = Vec3::new(
                player_transform.translation.x,
                player_transform.translation.y + 5.0,
                player_transform.translation.z + 10.0,
            );

            camera_transform.translation = camera_transform.translation.lerp(target_pos, 0.1);
        }
    }
}
