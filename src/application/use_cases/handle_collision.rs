use crate::domain::entities::{Obstacle, Player};
use crate::domain::services::{check_collision, CollisionResult};

/// Outcome of a collision check.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CollisionOutcome {
    NoCollision,
    Hit,
    Avoided,
}

/// Handles collision between player and a single obstacle.
#[must_use]
pub fn handle_collision(
    player: &Player,
    obstacle: &Obstacle,
    player_distance: f32,
    collision_threshold: f32,
) -> CollisionOutcome {
    match check_collision(player, obstacle, player_distance, collision_threshold) {
        CollisionResult::NoCollision => CollisionOutcome::NoCollision,
        CollisionResult::Collision => CollisionOutcome::Hit,
        CollisionResult::Avoided => CollisionOutcome::Avoided,
    }
}

/// Checks all obstacles and returns the first collision outcome.
#[must_use]
pub fn check_all_collisions(
    player: &Player,
    obstacles: &[Obstacle],
    player_distance: f32,
    collision_threshold: f32,
) -> CollisionOutcome {
    for obstacle in obstacles {
        let result = handle_collision(player, obstacle, player_distance, collision_threshold);
        if result != CollisionOutcome::NoCollision {
            return result;
        }
    }
    CollisionOutcome::NoCollision
}
