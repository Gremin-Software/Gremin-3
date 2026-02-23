#[derive(Debug, Clone, PartialEq)]
pub struct TrackSegment {
    start_distance: f32,
    length: f32,
}

impl TrackSegment {
    #[must_use]
    pub fn new(start_distance: f32, length: f32) -> Self {
        Self {
            start_distance,
            length,
        }
    }

    #[must_use]
    pub fn start_distance(&self) -> f32 {
        self.start_distance
    }

    #[must_use]
    pub fn length(&self) -> f32 {
        self.length
    }

    #[must_use]
    pub fn end_distance(&self) -> f32 {
        self.start_distance + self.length
    }

    #[must_use]
    pub fn contains(&self, distance: f32) -> bool {
        distance >= self.start_distance && distance < self.end_distance()
    }
}
