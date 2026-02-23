use crate::domain::entities::GameState;

#[test]
fn should_start_with_zero_score_and_distance() {
    let state = GameState::new();
    assert_eq!(state.score, 0);
    assert!((state.distance - 0.0).abs() < f32::EPSILON);
}

#[test]
fn should_not_be_game_over_when_created() {
    let state = GameState::new();
    assert!(!state.is_game_over);
}

#[test]
fn should_set_game_over_on_player_death() {
    let mut state = GameState::new();
    state.set_game_over();
    assert!(state.is_game_over);
}

#[test]
fn should_reset_to_initial_state_on_restart() {
    let mut state = GameState::new();
    state.score = 100;
    state.distance = 50.0;
    state.set_game_over();
    state.restart();
    assert_eq!(state.score, 0);
    assert!((state.distance - 0.0).abs() < f32::EPSILON);
    assert!(!state.is_game_over);
}

#[test]
fn should_update_distance_correctly() {
    let mut state = GameState::new();
    state.update_distance(10.0);
    assert!((state.distance - 10.0).abs() < f32::EPSILON);
}

#[test]
fn should_add_coins_to_score() {
    let mut state = GameState::new();
    state.add_coins(5);
    assert_eq!(state.score, 5);
}

#[test]
fn should_add_distance_to_score() {
    let mut state = GameState::new();
    state.update_distance(100.0);
    assert!(state.score > 0);
}
