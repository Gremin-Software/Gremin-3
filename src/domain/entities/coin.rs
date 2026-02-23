use super::Lane;

/// Represents a collectible coin in the game.
#[derive(Debug, Clone, PartialEq)]
pub struct Coin {
    pub lane: Lane,
    pub distance: f32,
    pub value: u32,
    pub is_collected: bool,
}

impl Coin {
    /// Creates a new coin with default value of 1.
    #[must_use]
    pub fn new(lane: Lane, distance: f32) -> Self {
        Self {
            lane,
            distance,
            value: 1,
            is_collected: false,
        }
    }

    /// Creates a new coin with a specified value.
    #[must_use]
    pub fn with_value(lane: Lane, distance: f32, value: u32) -> Self {
        Self {
            lane,
            distance,
            value,
            is_collected: false,
        }
    }

    /// Marks the coin as collected.
    pub fn collect(&mut self) {
        self.is_collected = true;
    }
}
