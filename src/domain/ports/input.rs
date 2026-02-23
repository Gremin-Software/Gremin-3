/// Represents player input actions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputAction {
    MoveLeft,
    MoveRight,
    Jump,
    Slide,
    Pause,
    Resume,
}

/// Port for handling player input.
pub trait InputPort {
    /// Returns the current input action, if any.
    fn get_action(&self) -> Option<InputAction>;

    /// Resets input state.
    fn reset(&mut self);
}
