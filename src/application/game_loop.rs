use crate::domain::entities::Player;
use crate::domain::ports::InputPort;
use crate::domain::services::Score;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GameLoopState {
    Menu,
    Playing,
    Paused,
    GameOver,
}

pub struct GameLoop {
    pub state: GameLoopState,
    pub player: Player,
    pub score: Score,
    pub distance: f32,
    pub is_running: bool,
}

impl GameLoop {
    #[must_use]
    pub fn new() -> Self {
        Self {
            state: GameLoopState::Menu,
            player: Player::new(),
            score: Score::new(),
            distance: 0.0,
            is_running: false,
        }
    }

    pub fn start_game(&mut self) {
        self.state = GameLoopState::Playing;
        self.player = Player::new();
        self.score = Score::new();
        self.distance = 0.0;
        self.is_running = true;
    }

    pub fn pause(&mut self) {
        if self.state == GameLoopState::Playing {
            self.state = GameLoopState::Paused;
        }
    }

    pub fn resume(&mut self) {
        if self.state == GameLoopState::Paused {
            self.state = GameLoopState::Playing;
        }
    }

    pub fn game_over(&mut self) {
        self.state = GameLoopState::GameOver;
        self.is_running = false;
    }

    pub fn update(&mut self, _input: &dyn InputPort, delta_time: f32) {
        if self.state == GameLoopState::Playing {
            self.distance += delta_time * 10.0;
        }
    }
}

impl Default for GameLoop {
    fn default() -> Self {
        Self::new()
    }
}
