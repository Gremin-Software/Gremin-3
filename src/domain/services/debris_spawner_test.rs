use crate::domain::entities::Debris;
use crate::domain::services::debris_spawner::generate_debris;

#[test]
fn should_generate_multiple_debris_pieces() {
    let debris = generate_debris(0.0, 0.5, -10.0);
    assert!(debris.len() >= 4);
}

#[test]
fn should_generate_debris_near_obstacle_position() {
    let debris = generate_debris(1.0, 0.5, -20.0);
    for d in &debris {
        assert!((d.pos_x - 1.0).abs() < 2.0);
        assert!((d.pos_z - (-20.0)).abs() < 2.0);
    }
}

#[test]
fn should_generate_debris_with_varied_velocities() {
    let debris = generate_debris(0.0, 0.5, -10.0);
    let velocities: Vec<(f32, f32, f32)> =
        debris.iter().map(|d| (d.vel_x, d.vel_y, d.vel_z)).collect();

    let all_same = velocities.windows(2).all(|w| w[0] == w[1]);
    assert!(!all_same, "All debris should not have identical velocities");
}

#[test]
fn should_generate_debris_with_upward_velocity() {
    let debris = generate_debris(0.0, 0.5, -10.0);
    let has_upward = debris.iter().any(|d| d.vel_y > 0.0);
    assert!(
        has_upward,
        "At least some debris should have upward velocity"
    );
}

#[test]
fn should_generate_debris_with_outward_spread() {
    let debris = generate_debris(0.0, 0.5, -10.0);
    let has_left = debris.iter().any(|d| d.vel_x < 0.0);
    let has_right = debris.iter().any(|d| d.vel_x > 0.0);
    assert!(
        has_left && has_right,
        "Debris should spread in both X directions"
    );
}
