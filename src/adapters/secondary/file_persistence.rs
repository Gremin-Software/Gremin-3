use std::fs;
use std::io;
use std::path::PathBuf;

use crate::domain::ports::{GameSettings, HighScore, PersistencePort};

/// File-based persistence adapter.
pub struct FilePersistenceAdapter {
    data_dir: PathBuf,
}

impl FilePersistenceAdapter {
    /// Creates a new file persistence adapter.
    pub fn new() -> io::Result<Self> {
        let data_dir = dirs::data_local_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("gremin-3");

        fs::create_dir_all(&data_dir)?;
        Ok(Self { data_dir })
    }

    fn high_scores_path(&self) -> PathBuf {
        self.data_dir.join("high_scores.json")
    }

    fn settings_path(&self) -> PathBuf {
        self.data_dir.join("settings.json")
    }
}

impl Default for FilePersistenceAdapter {
    fn default() -> Self {
        Self::new().expect("Failed to create persistence adapter")
    }
}

#[derive(Debug, thiserror::Error)]
pub enum PersistenceError {
    #[error("IO error: {0}")]
    Io(#[from] io::Error),
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
}

impl PersistencePort for FilePersistenceAdapter {
    type Error = PersistenceError;

    fn save_high_score(&mut self, _entry: &HighScore) -> Result<(), Self::Error> {
        // TODO: Implement high score saving
        Ok(())
    }

    fn load_high_scores(&self) -> Result<Vec<HighScore>, Self::Error> {
        let path = self.high_scores_path();
        if !path.exists() {
            return Ok(Vec::new());
        }
        let content = fs::read_to_string(path)?;
        let scores: Vec<HighScore> = serde_json::from_str(&content)?;
        Ok(scores)
    }

    fn save_settings(&mut self, settings: &GameSettings) -> Result<(), Self::Error> {
        let path = self.settings_path();
        let content = serde_json::to_string_pretty(settings)?;
        fs::write(path, content)?;
        Ok(())
    }

    fn load_settings(&self) -> Result<GameSettings, Self::Error> {
        let path = self.settings_path();
        if !path.exists() {
            return Ok(GameSettings::default());
        }
        let content = fs::read_to_string(path)?;
        let settings: GameSettings = serde_json::from_str(&content)?;
        Ok(settings)
    }
}
