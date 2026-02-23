const GRAVITY: f32 = 9.8;
const DEFAULT_LIFETIME: f32 = 2.0;

#[derive(Debug, Clone, PartialEq)]
pub struct Debris {
    pub pos_x: f32,
    pub pos_y: f32,
    pub pos_z: f32,
    pub vel_x: f32,
    pub vel_y: f32,
    pub vel_z: f32,
    pub lifetime: f32,
}

impl Debris {
    #[must_use]
    pub fn new(pos_x: f32, pos_y: f32, pos_z: f32, vel_x: f32, vel_y: f32, vel_z: f32) -> Self {
        Self {
            pos_x,
            pos_y,
            pos_z,
            vel_x,
            vel_y,
            vel_z,
            lifetime: DEFAULT_LIFETIME,
        }
    }

    pub fn update(&mut self, delta_time: f32) {
        self.pos_x += self.vel_x * delta_time;
        self.pos_y += self.vel_y * delta_time;
        self.pos_z += self.vel_z * delta_time;

        self.vel_y -= GRAVITY * delta_time;

        self.lifetime = (self.lifetime - delta_time).max(0.0);
    }

    #[must_use]
    pub fn is_expired(&self) -> bool {
        self.lifetime <= 0.0
    }
}
