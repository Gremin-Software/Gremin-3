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

#[test]
fn should_have_zero_jump_timer_when_created() {
    let player = Player::new();
    assert_eq!(player.jump_timer, 0.0);
}

#[test]
fn should_not_be_dead_when_created() {
    let player = Player::new();
    assert!(!player.is_dead);
}

#[test]
fn should_start_jump_timer_when_jump_called() {
    let mut player = Player::new();
    player.jump();
    assert!(player.jump_timer > 0.0);
}

#[test]
fn should_decrement_jump_timer_on_update() {
    let mut player = Player::new();
    player.jump();
    let initial_timer = player.jump_timer;
    player.update_jump(0.1);
    assert!(player.jump_timer < initial_timer);
}

#[test]
fn should_land_when_jump_timer_reaches_zero() {
    let mut player = Player::new();
    player.jump();
    player.update_jump(player.jump_timer + 0.1);
    assert!(!player.is_jumping);
    assert_eq!(player.jump_timer, 0.0);
}

#[test]
fn should_be_in_air_during_jump() {
    let mut player = Player::new();
    player.jump();
    player.update_jump(0.1);
    assert!(player.is_jumping);
}

#[test]
fn should_die_when_lives_reach_zero() {
    let mut player = Player::new();
    for _ in 0..5 {
        player.take_damage();
    }
    assert!(player.is_dead);
}

#[test]
fn should_have_five_lives_when_created() {
    let player = Player::new();
    assert_eq!(player.lives, 5);
}

#[test]
fn should_lose_a_life_when_take_damage_called() {
    let mut player = Player::new();
    player.take_damage();
    assert_eq!(player.lives, 4);
}

#[test]
fn should_not_be_dead_when_has_remaining_lives() {
    let mut player = Player::new();
    player.take_damage();
    assert!(!player.is_dead);
}

#[test]
fn should_be_dead_when_lives_reach_zero() {
    let mut player = Player::new();
    for _ in 0..5 {
        player.take_damage();
    }
    assert!(player.is_dead);
    assert_eq!(player.lives, 0);
}

#[test]
fn should_not_go_below_zero_lives() {
    let mut player = Player::new();
    for _ in 0..10 {
        player.take_damage();
    }
    assert_eq!(player.lives, 0);
}

#[test]
fn should_be_able_to_respawn_when_has_lives() {
    let mut player = Player::new();
    player.take_damage();
    player.respawn();
    assert!(!player.is_dead);
    assert_eq!(player.lives, 4);
}

#[test]
fn should_reset_position_on_respawn() {
    let mut player = Player::new();
    player.move_left();
    player.jump();
    player.take_damage();
    player.respawn();
    assert_eq!(player.lane, Lane::Center);
    assert!(!player.is_jumping);
}

#[test]
fn should_not_respawn_when_no_lives_remaining() {
    let mut player = Player::new();
    for _ in 0..5 {
        player.take_damage();
    }
    assert!(!player.respawn());
    assert!(player.is_dead);
}
