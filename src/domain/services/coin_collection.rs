use crate::domain::entities::{Coin, Player};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CollectionResult {
    Collected,
    NotCollected,
}

#[must_use]
pub fn check_coin_collection(
    player: &Player,
    coin: &Coin,
    player_distance: f32,
    collection_threshold: f32,
) -> CollectionResult {
    if coin.is_collected {
        return CollectionResult::NotCollected;
    }

    let distance_diff = (coin.distance - player_distance).abs();
    if distance_diff > collection_threshold {
        return CollectionResult::NotCollected;
    }

    if player.lane != coin.lane {
        return CollectionResult::NotCollected;
    }

    CollectionResult::Collected
}
