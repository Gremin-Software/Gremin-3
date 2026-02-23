use crate::domain::entities::{Lane, Obstacle, ObstacleType, Player};
use crate::domain::services::collision::{check_collision, CollisionResult};

#[test]
fn should_return_no_collision_when_player_and_obstacle_in_different_lanes() {
    let player = Player::new();
    let obstacle = Obstacle::new(ObstacleType::Jump, Lane::Left, 0.0);
    let result = check_collision(&player, &obstacle, 0.0, 1.0);
    assert_eq!(result, CollisionResult::NoCollision);
}

#[test]
fn should_return_avoided_by_jump_when_player_jumps_over_jump_obstacle() {
    let mut player = Player::new();
    player.jump();
    let obstacle = Obstacle::new(ObstacleType::Jump, Lane::Center, 0.0);
    let result = check_collision(&player, &obstacle, 0.0, 1.0);
    assert_eq!(result, CollisionResult::Avoided);
}

#[test]
fn should_return_collision_when_player_runs_into_jump_obstacle() {
    let player = Player::new();
    let obstacle = Obstacle::new(ObstacleType::Jump, Lane::Center, 0.0);
    let result = check_collision(&player, &obstacle, 0.0, 1.0);
    assert_eq!(result, CollisionResult::Collision);
}

#[test]
fn should_return_avoided_by_slide_when_player_slides_under_slide_obstacle() {
    let mut player = Player::new();
    player.slide();
    let obstacle = Obstacle::new(ObstacleType::Slide, Lane::Center, 0.0);
    let result = check_collision(&player, &obstacle, 0.0, 1.0);
    assert_eq!(result, CollisionResult::Avoided);
}

#[test]
fn should_return_collision_when_player_runs_into_slide_obstacle() {
    let player = Player::new();
    let obstacle = Obstacle::new(ObstacleType::Slide, Lane::Center, 0.0);
    let result = check_collision(&player, &obstacle, 0.0, 1.0);
    assert_eq!(result, CollisionResult::Collision);
}

#[test]
fn should_return_collision_when_player_jumps_into_slide_obstacle() {
    let mut player = Player::new();
    player.jump();
    let obstacle = Obstacle::new(ObstacleType::Slide, Lane::Center, 0.0);
    let result = check_collision(&player, &obstacle, 0.0, 1.0);
    assert_eq!(result, CollisionResult::Collision);
}

#[test]
fn should_return_collision_when_player_hits_barrier_obstacle() {
    let player = Player::new();
    let obstacle = Obstacle::new(ObstacleType::Barrier, Lane::Center, 0.0);
    let result = check_collision(&player, &obstacle, 0.0, 1.0);
    assert_eq!(result, CollisionResult::Collision);
}

#[test]
fn should_return_collision_when_player_jumps_into_barrier() {
    let mut player = Player::new();
    player.jump();
    let obstacle = Obstacle::new(ObstacleType::Barrier, Lane::Center, 0.0);
    let result = check_collision(&player, &obstacle, 0.0, 1.0);
    assert_eq!(result, CollisionResult::Collision);
}

#[test]
fn should_return_collision_when_player_slides_into_barrier() {
    let mut player = Player::new();
    player.slide();
    let obstacle = Obstacle::new(ObstacleType::Barrier, Lane::Center, 0.0);
    let result = check_collision(&player, &obstacle, 0.0, 1.0);
    assert_eq!(result, CollisionResult::Collision);
}

#[test]
fn should_return_no_collision_when_obstacle_is_far_away() {
    let player = Player::new();
    let obstacle = Obstacle::new(ObstacleType::Jump, Lane::Center, 10.0);
    let result = check_collision(&player, &obstacle, 0.0, 1.0);
    assert_eq!(result, CollisionResult::NoCollision);
}
