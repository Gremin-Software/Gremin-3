use crate::application::use_cases::handle_collision::{
    check_all_collisions, handle_collision, CollisionOutcome,
};
use crate::domain::entities::{Lane, Obstacle, ObstacleType, Player};

#[test]
fn should_return_collision_result_when_player_hits_obstacle() {
    let player = Player::new();
    let obstacle = Obstacle::new(ObstacleType::Jump, Lane::Center, 0.0);
    let result = handle_collision(&player, &obstacle, 0.0, 1.0);
    assert!(matches!(result, CollisionOutcome::Hit));
}

#[test]
fn should_return_avoided_result_when_player_jumps_over_obstacle() {
    let mut player = Player::new();
    player.jump();
    let obstacle = Obstacle::new(ObstacleType::Jump, Lane::Center, 0.0);
    let result = handle_collision(&player, &obstacle, 0.0, 1.0);
    assert!(matches!(result, CollisionOutcome::Avoided));
}

#[test]
fn should_return_no_collision_when_different_lanes() {
    let player = Player::new();
    let obstacle = Obstacle::new(ObstacleType::Jump, Lane::Left, 0.0);
    let result = handle_collision(&player, &obstacle, 0.0, 1.0);
    assert!(matches!(result, CollisionOutcome::NoCollision));
}

#[test]
fn should_check_all_obstacles_and_return_first_collision() {
    let player = Player::new();
    let obstacles = vec![
        Obstacle::new(ObstacleType::Jump, Lane::Left, 10.0),
        Obstacle::new(ObstacleType::Jump, Lane::Center, 0.0),
    ];
    let result = check_all_collisions(&player, &obstacles, 0.0, 1.0);
    assert!(matches!(result, CollisionOutcome::Hit));
}
