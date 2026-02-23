use crate::domain::entities::{Obstacle, Player};

/// Result of a collision check between player and obstacle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CollisionResult {
    NoCollision,
    Collision,
    Avoided,
}

/// Checks if a player collides with an obstacle.
#[must_use]
pub fn check_collision(
    player: &Player,
    obstacle: &Obstacle,
    player_distance: f32,
    collision_threshold: f32,
) -> CollisionResult {
    let distance_diff = (obstacle.distance - player_distance).abs();

    if distance_diff > collision_threshold {
        return CollisionResult::NoCollision;
    }

    if player.lane != obstacle.lane {
        return CollisionResult::NoCollision;
    }

    match obstacle.obstacle_type {
        crate::domain::entities::ObstacleType::Jump => {
            if player.is_jumping {
                CollisionResult::Avoided
            } else {
                CollisionResult::Collision
            }
        }
        crate::domain::entities::ObstacleType::Slide => {
            if player.is_sliding {
                CollisionResult::Avoided
            } else {
                CollisionResult::Collision
            }
        }
        crate::domain::entities::ObstacleType::Barrier => CollisionResult::Collision,
    }
}
