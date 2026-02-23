use serde::{Deserialize, Serialize};
use std::error::Error;

/// Represents a high score entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HighScore {
    pub score: u32,
    pub name: String,
}

/// Represents game settings.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GameSettings {
    pub music_volume: f32,
    pub sfx_volume: f32,
    pub is_muted: bool,
}

impl Default for GameSettings {
    fn default() -> Self {
        Self {
            music_volume: 0.7,
            sfx_volume: 0.8,
            is_muted: false,
        }
    }
}

/// Port for persisting game data.
pub trait PersistencePort {
    type Error: Error;

    /// Saves a high score.
    fn save_high_score(&mut self, entry: &HighScore) -> Result<(), Self::Error>;

    /// Loads all high scores.
    fn load_high_scores(&self) -> Result<Vec<HighScore>, Self::Error>;

    /// Saves game settings.
    fn save_settings(&mut self, settings: &GameSettings) -> Result<(), Self::Error>;

    /// Loads game settings.
    fn load_settings(&self) -> Result<GameSettings, Self::Error>;
}
