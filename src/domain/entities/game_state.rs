use crate::config::POINTS_PER_DISTANCE_UNIT;

#[derive(Debug, Clone, PartialEq)]
pub struct GameState {
    pub score: u32,
    pub distance: f32,
    pub is_game_over: bool,
    pub last_distance_score: f32,
}

impl Default for GameState {
    fn default() -> Self {
        Self::new()
    }
}

impl GameState {
    #[must_use]
    pub fn new() -> Self {
        Self {
            score: 0,
            distance: 0.0,
            is_game_over: false,
            last_distance_score: 0.0,
        }
    }

    pub fn set_game_over(&mut self) {
        self.is_game_over = true;
    }

    pub fn restart(&mut self) {
        self.score = 0;
        self.distance = 0.0;
        self.is_game_over = false;
        self.last_distance_score = 0.0;
    }

    pub fn update_distance(&mut self, distance: f32) {
        self.distance = distance;
        let distance_delta = distance - self.last_distance_score;
        if distance_delta >= 1.0 {
            let distance_units = distance_delta.floor() as u32;
            self.score += distance_units * POINTS_PER_DISTANCE_UNIT;
            self.last_distance_score += distance_units as f32;
        }
    }

    pub fn add_coins(&mut self, count: u32) {
        self.score += count;
    }
}
