/// Represents the three lanes in the game.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Lane {
    Left,
    #[default]
    Center,
    Right,
}

/// Represents the player character in the game.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Player {
    pub lane: Lane,
    pub is_jumping: bool,
    pub is_sliding: bool,
}

impl Player {
    /// Creates a new player in the center lane, not jumping or sliding.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Moves the player to the left lane if possible.
    pub fn move_left(&mut self) {
        self.lane = match self.lane {
            Lane::Left => Lane::Left,
            Lane::Center => Lane::Left,
            Lane::Right => Lane::Center,
        };
    }

    /// Moves the player to the right lane if possible.
    pub fn move_right(&mut self) {
        self.lane = match self.lane {
            Lane::Left => Lane::Center,
            Lane::Center => Lane::Right,
            Lane::Right => Lane::Right,
        };
    }

    /// Makes the player jump. Cancels sliding if active.
    pub fn jump(&mut self) {
        self.is_jumping = true;
        self.is_sliding = false;
    }

    /// Makes the player slide. Cancels jumping if active.
    pub fn slide(&mut self) {
        self.is_sliding = true;
        self.is_jumping = false;
    }

    /// Makes the player land from a jump.
    pub fn land(&mut self) {
        self.is_jumping = false;
    }

    /// Makes the player stand up from a slide.
    pub fn stand(&mut self) {
        self.is_sliding = false;
    }
}
