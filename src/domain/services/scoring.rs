/// Represents the player's score in the game.
#[derive(Debug, Clone, PartialEq)]
pub struct Score {
    pub total: u32,
    pub distance_bonus: u32,
    pub coins_collected: u32,
    pub multiplier: f32,
}

impl Score {
    /// Creates a new score with zero values.
    #[must_use]
    pub fn new() -> Self {
        Self {
            total: 0,
            distance_bonus: 0,
            coins_collected: 0,
            multiplier: 1.0,
        }
    }

    /// Adds a coin's value to the score.
    pub fn add_coin(&mut self, value: u32) {
        self.coins_collected += value;
        self.total += (value as f32 * self.multiplier) as u32;
    }

    /// Adds distance bonus to the score.
    pub fn add_distance(&mut self, distance: u32, points_per_unit: u32) {
        let bonus = distance * points_per_unit;
        self.distance_bonus += bonus;
        self.total += (bonus as f32 * self.multiplier) as u32;
    }

    /// Sets the score multiplier.
    pub fn set_multiplier(&mut self, multiplier: f32) {
        self.multiplier = multiplier;
    }

    /// Resets the multiplier to 1.0.
    pub fn reset_multiplier(&mut self) {
        self.multiplier = 1.0;
    }
}

impl Default for Score {
    fn default() -> Self {
        Self::new()
    }
}

/// Calculates a score based on distance and coins with a multiplier.
#[must_use]
pub fn calculate_score(distance: f32, coins: u32, multiplier: f32) -> Score {
    let distance_points = distance as u32;
    let coin_points = coins;
    let total = ((distance_points + coin_points) as f32 * multiplier) as u32;
    Score {
        total,
        distance_bonus: distance_points,
        coins_collected: coins,
        multiplier,
    }
}
