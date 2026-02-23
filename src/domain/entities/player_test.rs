use crate::domain::entities::{Lane, Player};

#[test]
fn should_be_in_center_lane_when_created() {
    let player = Player::new();
    assert_eq!(player.lane, Lane::Center);
}

#[test]
fn should_not_be_jumping_when_created() {
    let player = Player::new();
    assert!(!player.is_jumping);
}

#[test]
fn should_not_be_sliding_when_created() {
    let player = Player::new();
    assert!(!player.is_sliding);
}

#[test]
fn should_switch_to_left_lane_when_move_left_called_from_center() {
    let mut player = Player::new();
    player.move_left();
    assert_eq!(player.lane, Lane::Left);
}

#[test]
fn should_stay_in_left_lane_when_move_left_called_from_left() {
    let mut player = Player::new();
    player.move_left();
    player.move_left();
    assert_eq!(player.lane, Lane::Left);
}

#[test]
fn should_switch_to_right_lane_when_move_right_called_from_center() {
    let mut player = Player::new();
    player.move_right();
    assert_eq!(player.lane, Lane::Right);
}

#[test]
fn should_stay_in_right_lane_when_move_right_called_from_right() {
    let mut player = Player::new();
    player.move_right();
    player.move_right();
    assert_eq!(player.lane, Lane::Right);
}

#[test]
fn should_switch_to_center_lane_when_move_right_called_from_left() {
    let mut player = Player::new();
    player.move_left();
    player.move_right();
    assert_eq!(player.lane, Lane::Center);
}

#[test]
fn should_switch_to_center_lane_when_move_left_called_from_right() {
    let mut player = Player::new();
    player.move_right();
    player.move_left();
    assert_eq!(player.lane, Lane::Center);
}

#[test]
fn should_be_jumping_when_jump_called() {
    let mut player = Player::new();
    player.jump();
    assert!(player.is_jumping);
}

#[test]
fn should_not_be_sliding_when_jump_called() {
    let mut player = Player::new();
    player.slide();
    player.jump();
    assert!(!player.is_sliding);
}

#[test]
fn should_be_sliding_when_slide_called() {
    let mut player = Player::new();
    player.slide();
    assert!(player.is_sliding);
}

#[test]
fn should_not_be_jumping_when_slide_called() {
    let mut player = Player::new();
    player.jump();
    player.slide();
    assert!(!player.is_jumping);
}

#[test]
fn should_not_be_jumping_when_land_called() {
    let mut player = Player::new();
    player.jump();
    player.land();
    assert!(!player.is_jumping);
}

#[test]
fn should_not_be_sliding_when_stand_called() {
    let mut player = Player::new();
    player.slide();
    player.stand();
    assert!(!player.is_sliding);
}
