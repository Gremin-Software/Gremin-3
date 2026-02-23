use crate::domain::entities::{Coin, Lane};

#[test]
fn should_be_in_specified_lane_when_created() {
    let coin = Coin::new(Lane::Left, 10.0);
    assert_eq!(coin.lane, Lane::Left);
}

#[test]
fn should_have_specified_distance_when_created() {
    let coin = Coin::new(Lane::Center, 42.5);
    assert_eq!(coin.distance, 42.5);
}

#[test]
fn should_have_default_value_of_one_when_created() {
    let coin = Coin::new(Lane::Center, 10.0);
    assert_eq!(coin.value, 1);
}

#[test]
fn should_have_specified_value_when_created_with_value() {
    let coin = Coin::with_value(Lane::Center, 10.0, 5);
    assert_eq!(coin.value, 5);
}

#[test]
fn should_not_be_collected_when_created() {
    let coin = Coin::new(Lane::Center, 10.0);
    assert!(!coin.is_collected);
}

#[test]
fn should_be_collected_when_collect_called() {
    let mut coin = Coin::new(Lane::Center, 10.0);
    coin.collect();
    assert!(coin.is_collected);
}
