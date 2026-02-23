use crate::domain::entities::Obstacle;
use crate::domain::services::{SpawnConfig, SpawnPattern};

/// Spawns a batch of obstacles based on config.
#[must_use]
pub fn spawn_next_batch(config: &SpawnConfig, start_distance: f32, count: usize) -> Vec<Obstacle> {
    let mut obstacles = Vec::new();
    let mut current_distance = start_distance + config.min_distance;

    for i in 0..count {
        let lane = match i % 3 {
            0 => crate::domain::entities::Lane::Center,
            1 => crate::domain::entities::Lane::Left,
            _ => crate::domain::entities::Lane::Right,
        };
        let obstacle_type = match i % 3 {
            0 => crate::domain::entities::ObstacleType::Jump,
            1 => crate::domain::entities::ObstacleType::Slide,
            _ => crate::domain::entities::ObstacleType::Barrier,
        };
        obstacles.push(Obstacle::new(obstacle_type, lane, current_distance));
        current_distance += config.min_distance;
    }

    obstacles
}

/// Spawns obstacles from a specific pattern.
#[must_use]
pub fn spawn_from_pattern(pattern: &SpawnPattern, distance: f32) -> Vec<Obstacle> {
    pattern.to_obstacles(distance)
}
