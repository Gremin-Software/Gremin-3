use crate::domain::entities::{Lane, PowerUp, PowerUpType};

#[test]
fn should_be_in_specified_lane_when_created() {
    let power_up = PowerUp::new(PowerUpType::Magnet, Lane::Left, 10.0);
    assert_eq!(power_up.lane, Lane::Left);
}

#[test]
fn should_have_specified_distance_when_created() {
    let power_up = PowerUp::new(PowerUpType::Shield, Lane::Center, 42.5);
    assert_eq!(power_up.distance, 42.5);
}

#[test]
fn should_have_specified_type_when_created() {
    let power_up = PowerUp::new(PowerUpType::ScoreMultiplier, Lane::Center, 10.0);
    assert_eq!(power_up.power_up_type, PowerUpType::ScoreMultiplier);
}

#[test]
fn should_not_be_collected_when_created() {
    let power_up = PowerUp::new(PowerUpType::Magnet, Lane::Center, 10.0);
    assert!(!power_up.is_collected);
}

#[test]
fn should_be_collected_when_collect_called() {
    let mut power_up = PowerUp::new(PowerUpType::Magnet, Lane::Center, 10.0);
    power_up.collect();
    assert!(power_up.is_collected);
}

#[test]
fn should_have_default_duration_for_magnet() {
    let power_up = PowerUp::new(PowerUpType::Magnet, Lane::Center, 10.0);
    assert_eq!(power_up.duration_secs, 5.0);
}

#[test]
fn should_have_default_duration_for_shield() {
    let power_up = PowerUp::new(PowerUpType::Shield, Lane::Center, 10.0);
    assert_eq!(power_up.duration_secs, 10.0);
}

#[test]
fn should_have_default_duration_for_score_multiplier() {
    let power_up = PowerUp::new(PowerUpType::ScoreMultiplier, Lane::Center, 10.0);
    assert_eq!(power_up.duration_secs, 8.0);
}
