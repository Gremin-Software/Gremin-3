use crate::domain::entities::Debris;

#[must_use]
pub fn generate_debris(x: f32, y: f32, z: f32) -> Vec<Debris> {
    let mut debris = Vec::new();

    let pieces = 8;
    for i in 0..pieces {
        let angle = (i as f32 / pieces as f32) * std::f32::consts::TAU;
        let speed = 2.0 + (i % 3) as f32;

        let vel_x = angle.cos() * speed;
        let vel_y = 3.0 + (i % 2) as f32 * 2.0;
        let vel_z = angle.sin() * speed * 0.5;

        let offset_x = ((i % 3) as f32 - 1.0) * 0.3;
        let offset_y = (i % 2) as f32 * 0.2;
        let offset_z = (((i + 1) % 3) as f32 - 1.0) * 0.3;

        debris.push(Debris::new(
            x + offset_x,
            y + offset_y,
            z + offset_z,
            vel_x,
            vel_y,
            vel_z,
        ));
    }

    debris
}
