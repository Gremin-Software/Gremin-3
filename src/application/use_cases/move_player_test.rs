use crate::application::use_cases::move_player::execute_move;
use crate::domain::entities::Player;
use crate::domain::ports::{InputAction, InputPort};

#[test]
fn should_return_player_moved_left_when_input_is_move_left() {
    let mut player = Player::new();
    let input = MockInputPort {
        action: Some(InputAction::MoveLeft),
    };
    let result = execute_move(&mut player, &input);
    assert!(result);
    assert_eq!(player.lane, crate::domain::entities::Lane::Left);
}

#[test]
fn should_return_player_moved_right_when_input_is_move_right() {
    let mut player = Player::new();
    let input = MockInputPort {
        action: Some(InputAction::MoveRight),
    };
    let result = execute_move(&mut player, &input);
    assert!(result);
    assert_eq!(player.lane, crate::domain::entities::Lane::Right);
}

#[test]
fn should_return_player_jumped_when_input_is_jump() {
    let mut player = Player::new();
    let input = MockInputPort {
        action: Some(InputAction::Jump),
    };
    let result = execute_move(&mut player, &input);
    assert!(result);
    assert!(player.is_jumping);
}

#[test]
fn should_return_player_slid_when_input_is_slide() {
    let mut player = Player::new();
    let input = MockInputPort {
        action: Some(InputAction::Slide),
    };
    let result = execute_move(&mut player, &input);
    assert!(result);
    assert!(player.is_sliding);
}

#[test]
fn should_return_false_when_no_input() {
    let mut player = Player::new();
    let input = MockInputPort { action: None };
    let result = execute_move(&mut player, &input);
    assert!(!result);
}

struct MockInputPort {
    action: Option<InputAction>,
}

impl InputPort for MockInputPort {
    fn get_action(&self) -> Option<InputAction> {
        self.action
    }

    fn reset(&mut self) {}
}
