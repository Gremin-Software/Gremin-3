use crate::application::use_cases::spawn_obstacles::{spawn_from_pattern, spawn_next_batch};
use crate::domain::entities::ObstacleType;
use crate::domain::services::{SpawnConfig, SpawnPattern};

#[test]
fn should_spawn_obstacles_at_correct_distance() {
    let config = SpawnConfig::for_difficulty(0.0);
    let obstacles = spawn_next_batch(&config, 0.0, 5);
    assert!(!obstacles.is_empty());
    for obstacle in &obstacles {
        assert!(obstacle.distance >= 0.0);
    }
}

#[test]
fn should_respect_count_parameter() {
    let config = SpawnConfig::for_difficulty(0.0);
    let obstacles = spawn_next_batch(&config, 0.0, 3);
    assert_eq!(obstacles.len(), 3);
}

#[test]
fn should_use_spawn_pattern() {
    let pattern = SpawnPattern::Single {
        obstacle_type: ObstacleType::Jump,
        lane: crate::domain::entities::Lane::Center,
    };
    let obstacles = spawn_from_pattern(&pattern, 100.0);
    assert_eq!(obstacles.len(), 1);
    assert_eq!(obstacles[0].distance, 100.0);
}
