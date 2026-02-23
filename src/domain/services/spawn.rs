use crate::domain::entities::{Lane, Obstacle, ObstacleType};

/// Configuration for spawning obstacles.
#[derive(Debug, Clone)]
pub struct SpawnConfig {
    pub min_distance: f32,
    pub max_distance: f32,
    pub difficulty: f32,
}

impl SpawnConfig {
    /// Creates a spawn config adjusted for the given score/difficulty level.
    #[must_use]
    pub fn for_difficulty(score: f32) -> Self {
        let difficulty = 1.0 + (score / 1000.0).min(3.0);
        let min_distance = 15.0 - (difficulty - 1.0) * 2.0;
        Self {
            min_distance: min_distance.max(8.0),
            max_distance: 50.0,
            difficulty,
        }
    }
}

/// Defines patterns for spawning obstacles.
#[derive(Debug, Clone)]
pub enum SpawnPattern {
    Single {
        obstacle_type: ObstacleType,
        lane: Lane,
    },
    Double {
        obstacle_type: ObstacleType,
        lanes: [Lane; 2],
    },
    Triple {
        obstacle_type: ObstacleType,
    },
}

impl SpawnPattern {
    /// Converts the pattern to actual obstacles at the given distance.
    #[must_use]
    pub fn to_obstacles(&self, distance: f32) -> Vec<Obstacle> {
        match self {
            SpawnPattern::Single {
                obstacle_type,
                lane,
            } => {
                vec![Obstacle::new(*obstacle_type, *lane, distance)]
            }
            SpawnPattern::Double {
                obstacle_type,
                lanes,
            } => vec![
                Obstacle::new(*obstacle_type, lanes[0], distance),
                Obstacle::new(*obstacle_type, lanes[1], distance),
            ],
            SpawnPattern::Triple { obstacle_type } => {
                vec![
                    Obstacle::new(*obstacle_type, Lane::Left, distance),
                    Obstacle::new(*obstacle_type, Lane::Right, distance),
                ]
            }
        }
    }
}

/// Generates a series of obstacles based on config.
#[must_use]
pub fn generate_obstacles(config: &SpawnConfig, start_distance: f32) -> Vec<Obstacle> {
    let mut obstacles = Vec::new();
    let mut current_distance = start_distance + config.min_distance;

    for i in 0..3 {
        let lane = match i % 3 {
            0 => Lane::Center,
            1 => Lane::Left,
            _ => Lane::Right,
        };
        let obstacle_type = match i % 3 {
            0 => ObstacleType::Jump,
            1 => ObstacleType::Slide,
            _ => ObstacleType::Barrier,
        };
        obstacles.push(Obstacle::new(obstacle_type, lane, current_distance));
        current_distance += config.min_distance;
    }

    obstacles
}
