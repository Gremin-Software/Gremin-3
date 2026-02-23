use crate::domain::services::jump::calculate_jump_height;

#[test]
fn should_return_zero_when_not_jumping() {
    let height = calculate_jump_height(false, 0.0, 0.5);
    assert!((height - 0.0).abs() < f32::EPSILON);
}

#[test]
fn should_return_zero_at_jump_start() {
    let height = calculate_jump_height(true, 0.5, 0.5);
    assert!((height - 0.0).abs() < f32::EPSILON);
}

#[test]
fn should_return_zero_at_jump_end() {
    let height = calculate_jump_height(true, 0.0, 0.5);
    assert!((height - 0.0).abs() < f32::EPSILON);
}

#[test]
fn should_return_max_height_at_jump_midpoint() {
    let height = calculate_jump_height(true, 0.25, 0.5);
    assert!(height > 1.0);
}

#[test]
fn should_follow_parabolic_arc() {
    use crate::config::PLAYER_JUMP_DURATION;

    let mid_timer = PLAYER_JUMP_DURATION / 2.0;
    let height_mid = calculate_jump_height(true, mid_timer, PLAYER_JUMP_DURATION);

    let quarter_timer = PLAYER_JUMP_DURATION / 4.0;
    let height_quarter = calculate_jump_height(true, quarter_timer, PLAYER_JUMP_DURATION);

    assert!(height_mid > height_quarter);
}
