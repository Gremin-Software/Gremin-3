use crate::domain::ports::{InputAction, InputPort};
use bevy::input::ButtonInput;
use bevy::prelude::{KeyCode, Res};

/// Bevy-based input adapter.
pub struct BevyInputAdapter {
    pending_action: Option<InputAction>,
}

impl BevyInputAdapter {
    /// Creates a new Bevy input adapter.
    #[must_use]
    pub fn new() -> Self {
        Self {
            pending_action: None,
        }
    }

    /// Reads keyboard input and stores the action.
    pub fn read_input(&mut self, keyboard: &Res<ButtonInput<KeyCode>>) {
        if keyboard.just_pressed(KeyCode::ArrowLeft) || keyboard.just_pressed(KeyCode::KeyA) {
            self.pending_action = Some(InputAction::MoveLeft);
        } else if keyboard.just_pressed(KeyCode::ArrowRight) || keyboard.just_pressed(KeyCode::KeyD)
        {
            self.pending_action = Some(InputAction::MoveRight);
        } else if keyboard.just_pressed(KeyCode::Space) || keyboard.just_pressed(KeyCode::ArrowUp) {
            self.pending_action = Some(InputAction::Jump);
        } else if keyboard.just_pressed(KeyCode::ArrowDown) || keyboard.just_pressed(KeyCode::KeyS)
        {
            self.pending_action = Some(InputAction::Slide);
        } else if keyboard.just_pressed(KeyCode::Escape) {
            self.pending_action = Some(InputAction::Pause);
        }
    }
}

impl Default for BevyInputAdapter {
    fn default() -> Self {
        Self::new()
    }
}

impl InputPort for BevyInputAdapter {
    fn get_action(&self) -> Option<InputAction> {
        self.pending_action
    }

    fn reset(&mut self) {
        self.pending_action = None;
    }
}
