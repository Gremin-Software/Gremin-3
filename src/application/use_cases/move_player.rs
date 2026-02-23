use crate::domain::entities::Player;
use crate::domain::ports::{InputAction, InputPort};

/// Executes player movement based on input.
/// Returns true if an action was performed.
pub fn execute_move(player: &mut Player, input: &dyn InputPort) -> bool {
    if let Some(action) = input.get_action() {
        match action {
            InputAction::MoveLeft => player.move_left(),
            InputAction::MoveRight => player.move_right(),
            InputAction::Jump => player.jump(),
            InputAction::Slide => player.slide(),
            InputAction::Pause | InputAction::Resume => return false,
        }
        return true;
    }
    false
}
