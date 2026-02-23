use super::Lane;

/// Defines the type of power-up available in the game.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PowerUpType {
    Magnet,
    Shield,
    ScoreMultiplier,
}

/// Represents a collectible power-up in the game.
#[derive(Debug, Clone, PartialEq)]
pub struct PowerUp {
    pub power_up_type: PowerUpType,
    pub lane: Lane,
    pub distance: f32,
    pub duration_secs: f32,
    pub is_collected: bool,
}

impl PowerUp {
    /// Creates a new power-up with the specified type, lane, and distance.
    #[must_use]
    pub fn new(power_up_type: PowerUpType, lane: Lane, distance: f32) -> Self {
        let duration_secs = match power_up_type {
            PowerUpType::Magnet => 5.0,
            PowerUpType::Shield => 10.0,
            PowerUpType::ScoreMultiplier => 8.0,
        };
        Self {
            power_up_type,
            lane,
            distance,
            duration_secs,
            is_collected: false,
        }
    }

    /// Marks the power-up as collected.
    pub fn collect(&mut self) {
        self.is_collected = true;
    }
}
