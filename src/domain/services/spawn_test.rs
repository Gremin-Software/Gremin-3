use crate::domain::entities::{Lane, ObstacleType};
use crate::domain::services::spawn::{generate_obstacles, SpawnConfig, SpawnPattern};

#[test]
fn should_generate_obstacles_according_to_pattern() {
    let config = SpawnConfig {
        min_distance: 10.0,
        max_distance: 50.0,
        difficulty: 1.0,
    };
    let obstacles = generate_obstacles(&config, 0.0);
    assert!(!obstacles.is_empty());
}

#[test]
fn should_respect_minimum_distance_between_obstacles() {
    let config = SpawnConfig {
        min_distance: 10.0,
        max_distance: 100.0,
        difficulty: 1.0,
    };
    let obstacles = generate_obstacles(&config, 0.0);
    for i in 1..obstacles.len() {
        let dist_diff = obstacles[i].distance - obstacles[i - 1].distance;
        assert!(dist_diff >= config.min_distance);
    }
}

#[test]
fn should_generate_single_obstacle_pattern() {
    let pattern = SpawnPattern::Single {
        obstacle_type: ObstacleType::Jump,
        lane: Lane::Center,
    };
    let obstacles = pattern.to_obstacles(50.0);
    assert_eq!(obstacles.len(), 1);
    assert_eq!(obstacles[0].obstacle_type, ObstacleType::Jump);
    assert_eq!(obstacles[0].lane, Lane::Center);
    assert_eq!(obstacles[0].distance, 50.0);
}

#[test]
fn should_generate_double_obstacle_pattern() {
    let pattern = SpawnPattern::Double {
        obstacle_type: ObstacleType::Jump,
        lanes: [Lane::Left, Lane::Right],
    };
    let obstacles = pattern.to_obstacles(50.0);
    assert_eq!(obstacles.len(), 2);
    assert_eq!(obstacles[0].lane, Lane::Left);
    assert_eq!(obstacles[1].lane, Lane::Right);
}

#[test]
fn should_generate_triple_obstacle_pattern() {
    let pattern = SpawnPattern::Triple {
        obstacle_type: ObstacleType::Barrier,
    };
    let obstacles = pattern.to_obstacles(50.0);
    assert_eq!(obstacles.len(), 2);
}

#[test]
fn should_increase_difficulty_with_score() {
    let config1 = SpawnConfig::for_difficulty(0.0);
    let config2 = SpawnConfig::for_difficulty(1000.0);
    assert!(config2.difficulty > config1.difficulty);
}
