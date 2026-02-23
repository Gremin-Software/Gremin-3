use super::Lane;

/// Defines the type of obstacle and how to avoid it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObstacleType {
    Jump,
    Slide,
    Barrier,
}

/// Defines the height of an obstacle for collision purposes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObstacleHeight {
    Low,
    High,
    Full,
}

/// Represents an obstacle on the track.
#[derive(Debug, Clone, PartialEq)]
pub struct Obstacle {
    pub obstacle_type: ObstacleType,
    pub lane: Lane,
    pub distance: f32,
    pub height: ObstacleHeight,
}

impl Obstacle {
    /// Creates a new obstacle with the specified type, lane, and distance.
    #[must_use]
    pub fn new(obstacle_type: ObstacleType, lane: Lane, distance: f32) -> Self {
        let height = match obstacle_type {
            ObstacleType::Jump => ObstacleHeight::Low,
            ObstacleType::Slide => ObstacleHeight::High,
            ObstacleType::Barrier => ObstacleHeight::Full,
        };
        Self {
            obstacle_type,
            lane,
            distance,
            height,
        }
    }

    /// Returns true if this obstacle can be avoided by jumping.
    #[must_use]
    pub fn can_avoid_by_jumping(&self) -> bool {
        self.obstacle_type == ObstacleType::Jump
    }

    /// Returns true if this obstacle can be avoided by sliding.
    #[must_use]
    pub fn can_avoid_by_sliding(&self) -> bool {
        self.obstacle_type == ObstacleType::Slide
    }

    /// Returns true if this obstacle must be avoided by switching lanes.
    #[must_use]
    pub fn can_avoid_by_lane_switch(&self) -> bool {
        self.obstacle_type == ObstacleType::Barrier
    }
}
