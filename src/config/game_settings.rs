/// Player configuration.
pub const PLAYER_SPEED: f32 = 10.0;
pub const PLAYER_JUMP_DURATION: f32 = 0.5;
pub const PLAYER_SLIDE_DURATION: f32 = 0.4;
pub const LANE_WIDTH: f32 = 2.0;

/// Obstacle configuration.
pub const OBSTACLE_COLLISION_THRESHOLD: f32 = 1.0;
pub const OBSTACLE_SPAWN_INTERVAL: f32 = 15.0;
pub const MIN_OBSTACLE_GAP: f32 = 10.0;

/// Coin configuration.
pub const COIN_VALUE: u32 = 1;
pub const COIN_SPAWN_DISTANCE: f32 = 8.0;

/// Track configuration.
pub const SEGMENT_LENGTH: f32 = 50.0;
pub const DESPAWN_DISTANCE: f32 = 10.0;
pub const TRACK_WIDTH: f32 = 6.0;

/// Power-up configuration.
pub const MAGNET_DURATION_SECS: f32 = 5.0;
pub const SHIELD_DURATION_SECS: f32 = 10.0;
pub const SCORE_MULTIPLIER_DURATION_SECS: f32 = 8.0;
pub const SCORE_MULTIPLIER_VALUE: f32 = 2.0;

/// Scoring configuration.
pub const POINTS_PER_DISTANCE_UNIT: u32 = 1;

/// Game difficulty scaling.
pub const BASE_SPEED: f32 = 10.0;
pub const MAX_SPEED_MULTIPLIER: f32 = 3.0;
pub const DIFFICULTY_INCREASE_RATE: f32 = 0.001;

/// Display configuration.
pub const WINDOW_WIDTH: f32 = 1280.0;
pub const WINDOW_HEIGHT: f32 = 720.0;
