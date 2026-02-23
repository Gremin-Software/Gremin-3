use crate::domain::entities::{Coin, Lane, Player};
use crate::domain::services::coin_collection::{check_coin_collection, CollectionResult};

#[test]
fn should_return_collected_when_player_passes_same_lane() {
    let player = Player::new();
    let coin = Coin::new(Lane::Center, 0.0);
    let result = check_coin_collection(&player, &coin, 0.0, 1.0);
    assert_eq!(result, CollectionResult::Collected);
}

#[test]
fn should_return_not_collected_when_different_lane() {
    let player = Player::new();
    let coin = Coin::new(Lane::Left, 0.0);
    let result = check_coin_collection(&player, &coin, 0.0, 1.0);
    assert_eq!(result, CollectionResult::NotCollected);
}

#[test]
fn should_return_not_collected_when_already_collected() {
    let player = Player::new();
    let mut coin = Coin::new(Lane::Center, 0.0);
    coin.collect();
    let result = check_coin_collection(&player, &coin, 0.0, 1.0);
    assert_eq!(result, CollectionResult::NotCollected);
}

#[test]
fn should_return_not_collected_when_coin_far_away() {
    let player = Player::new();
    let coin = Coin::new(Lane::Center, 10.0);
    let result = check_coin_collection(&player, &coin, 0.0, 1.0);
    assert_eq!(result, CollectionResult::NotCollected);
}

#[test]
fn should_mark_coin_as_collected() {
    let mut coin = Coin::new(Lane::Center, 0.0);
    assert!(!coin.is_collected);
    coin.collect();
    assert!(coin.is_collected);
}

#[test]
fn should_collect_coins_while_jumping() {
    let mut player = Player::new();
    player.jump();
    let coin = Coin::new(Lane::Center, 0.0);
    let result = check_coin_collection(&player, &coin, 0.0, 1.0);
    assert_eq!(result, CollectionResult::Collected);
}

#[test]
fn should_collect_from_left_lane() {
    let mut player = Player::new();
    player.move_left();
    let coin = Coin::new(Lane::Left, 0.0);
    let result = check_coin_collection(&player, &coin, 0.0, 1.0);
    assert_eq!(result, CollectionResult::Collected);
}

#[test]
fn should_collect_from_right_lane() {
    let mut player = Player::new();
    player.move_right();
    let coin = Coin::new(Lane::Right, 0.0);
    let result = check_coin_collection(&player, &coin, 0.0, 1.0);
    assert_eq!(result, CollectionResult::Collected);
}
