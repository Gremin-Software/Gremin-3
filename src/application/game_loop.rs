use crate::domain::entities::Player;
use crate::domain::ports::InputPort;
use crate::domain::services::Score;

/// Represents the current state of the game.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GameState {
    Menu,
    Playing,
    Paused,
    GameOver,
}

/// Main game loop orchestrator.
pub struct GameLoop {
    pub state: GameState,
    pub player: Player,
    pub score: Score,
    pub distance: f32,
    pub is_running: bool,
}

impl GameLoop {
    /// Creates a new game loop instance.
    #[must_use]
    pub fn new() -> Self {
        Self {
            state: GameState::Menu,
            player: Player::new(),
            score: Score::new(),
            distance: 0.0,
            is_running: false,
        }
    }

    /// Starts a new game.
    pub fn start_game(&mut self) {
        self.state = GameState::Playing;
        self.player = Player::new();
        self.score = Score::new();
        self.distance = 0.0;
        self.is_running = true;
    }

    /// Pauses the game.
    pub fn pause(&mut self) {
        if self.state == GameState::Playing {
            self.state = GameState::Paused;
        }
    }

    /// Resumes the game.
    pub fn resume(&mut self) {
        if self.state == GameState::Paused {
            self.state = GameState::Playing;
        }
    }

    /// Ends the game.
    pub fn game_over(&mut self) {
        self.state = GameState::GameOver;
        self.is_running = false;
    }

    /// Updates the game state.
    pub fn update(&mut self, _input: &dyn InputPort, delta_time: f32) {
        if self.state == GameState::Playing {
            self.distance += delta_time * 10.0;
        }
    }
}

impl Default for GameLoop {
    fn default() -> Self {
        Self::new()
    }
}
