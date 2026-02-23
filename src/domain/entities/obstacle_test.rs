use crate::domain::entities::{Lane, Obstacle, ObstacleHeight, ObstacleType};

#[test]
fn should_have_low_height_when_type_is_jump() {
    let obstacle = Obstacle::new(ObstacleType::Jump, Lane::Center, 10.0);
    assert_eq!(obstacle.height, ObstacleHeight::Low);
}

#[test]
fn should_have_high_height_when_type_is_slide() {
    let obstacle = Obstacle::new(ObstacleType::Slide, Lane::Center, 10.0);
    assert_eq!(obstacle.height, ObstacleHeight::High);
}

#[test]
fn should_have_full_height_when_type_is_barrier() {
    let obstacle = Obstacle::new(ObstacleType::Barrier, Lane::Center, 10.0);
    assert_eq!(obstacle.height, ObstacleHeight::Full);
}

#[test]
fn should_be_in_specified_lane_when_created() {
    let obstacle = Obstacle::new(ObstacleType::Jump, Lane::Left, 10.0);
    assert_eq!(obstacle.lane, Lane::Left);
}

#[test]
fn should_have_specified_distance_when_created() {
    let obstacle = Obstacle::new(ObstacleType::Jump, Lane::Center, 42.5);
    assert_eq!(obstacle.distance, 42.5);
}

#[test]
fn should_return_true_for_can_avoid_by_jumping_when_jump_type() {
    let obstacle = Obstacle::new(ObstacleType::Jump, Lane::Center, 10.0);
    assert!(obstacle.can_avoid_by_jumping());
}

#[test]
fn should_return_false_for_can_avoid_by_jumping_when_slide_type() {
    let obstacle = Obstacle::new(ObstacleType::Slide, Lane::Center, 10.0);
    assert!(!obstacle.can_avoid_by_jumping());
}

#[test]
fn should_return_false_for_can_avoid_by_jumping_when_barrier_type() {
    let obstacle = Obstacle::new(ObstacleType::Barrier, Lane::Center, 10.0);
    assert!(!obstacle.can_avoid_by_jumping());
}

#[test]
fn should_return_true_for_can_avoid_by_sliding_when_slide_type() {
    let obstacle = Obstacle::new(ObstacleType::Slide, Lane::Center, 10.0);
    assert!(obstacle.can_avoid_by_sliding());
}

#[test]
fn should_return_false_for_can_avoid_by_sliding_when_jump_type() {
    let obstacle = Obstacle::new(ObstacleType::Jump, Lane::Center, 10.0);
    assert!(!obstacle.can_avoid_by_sliding());
}

#[test]
fn should_return_false_for_can_avoid_by_sliding_when_barrier_type() {
    let obstacle = Obstacle::new(ObstacleType::Barrier, Lane::Center, 10.0);
    assert!(!obstacle.can_avoid_by_sliding());
}

#[test]
fn should_return_true_for_can_avoid_by_lane_switch_when_barrier_type() {
    let obstacle = Obstacle::new(ObstacleType::Barrier, Lane::Center, 10.0);
    assert!(obstacle.can_avoid_by_lane_switch());
}

#[test]
fn should_return_false_for_can_avoid_by_lane_switch_when_jump_type() {
    let obstacle = Obstacle::new(ObstacleType::Jump, Lane::Center, 10.0);
    assert!(!obstacle.can_avoid_by_lane_switch());
}

#[test]
fn should_return_false_for_can_avoid_by_lane_switch_when_slide_type() {
    let obstacle = Obstacle::new(ObstacleType::Slide, Lane::Center, 10.0);
    assert!(!obstacle.can_avoid_by_lane_switch());
}
