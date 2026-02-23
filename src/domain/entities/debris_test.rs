use crate::domain::entities::Debris;

#[test]
fn should_create_debris_with_position_and_velocity() {
    let debris = Debris::new(1.0, 2.0, 3.0, 0.5, -1.0, 0.2);
    assert!((debris.pos_x - 1.0).abs() < f32::EPSILON);
    assert!((debris.pos_y - 2.0).abs() < f32::EPSILON);
    assert!((debris.pos_z - 3.0).abs() < f32::EPSILON);
    assert!((debris.vel_x - 0.5).abs() < f32::EPSILON);
    assert!((debris.vel_y - (-1.0)).abs() < f32::EPSILON);
    assert!((debris.vel_z - 0.2).abs() < f32::EPSILON);
}

#[test]
fn should_have_lifetime_when_created() {
    let debris = Debris::new(0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
    assert!(debris.lifetime > 0.0);
}

#[test]
fn should_update_position_based_on_velocity() {
    let mut debris = Debris::new(0.0, 0.0, 0.0, 1.0, 2.0, 3.0);
    debris.update(0.5);
    assert!((debris.pos_x - 0.5).abs() < f32::EPSILON);
    assert!((debris.pos_y - 1.0).abs() < f32::EPSILON);
    assert!((debris.pos_z - 1.5).abs() < f32::EPSILON);
}

#[test]
fn should_apply_gravity_when_updating() {
    let mut debris = Debris::new(0.0, 10.0, 0.0, 0.0, 0.0, 0.0);
    let initial_vel_y = debris.vel_y;
    debris.update(0.5);
    assert!(debris.vel_y < initial_vel_y);
}

#[test]
fn should_decrease_lifetime_on_update() {
    let mut debris = Debris::new(0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
    let initial_lifetime = debris.lifetime;
    debris.update(0.1);
    assert!(debris.lifetime < initial_lifetime);
}

#[test]
fn should_be_expired_when_lifetime_reaches_zero() {
    let mut debris = Debris::new(0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
    debris.lifetime = 0.0;
    assert!(debris.is_expired());
}

#[test]
fn should_not_be_expired_when_lifetime_positive() {
    let debris = Debris::new(0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
    assert!(!debris.is_expired());
}
