use crate::domain::services::scoring::{calculate_score, Score};

#[test]
fn should_have_zero_score_when_created() {
    let score = Score::new();
    assert_eq!(score.total, 0);
    assert_eq!(score.distance_bonus, 0);
    assert_eq!(score.coins_collected, 0);
}

#[test]
fn should_add_coin_value_to_total_when_add_coin_called() {
    let mut score = Score::new();
    score.add_coin(5);
    assert_eq!(score.total, 5);
    assert_eq!(score.coins_collected, 5);
}

#[test]
fn should_accumulate_coins_when_multiple_coins_added() {
    let mut score = Score::new();
    score.add_coin(3);
    score.add_coin(7);
    assert_eq!(score.total, 10);
    assert_eq!(score.coins_collected, 10);
}

#[test]
fn should_add_distance_bonus_when_add_distance_called() {
    let mut score = Score::new();
    score.add_distance(100, 1);
    assert_eq!(score.distance_bonus, 100);
    assert_eq!(score.total, 100);
}

#[test]
fn should_calculate_score_with_multiplier() {
    let score = calculate_score(100.0, 50, 2.0);
    assert_eq!(score.total, 300);
}

#[test]
fn should_apply_score_multiplier_to_total() {
    let mut score = Score::new();
    score.set_multiplier(2.0);
    score.add_coin(10);
    assert_eq!(score.total, 20);
}

#[test]
fn should_reset_multiplier_to_one() {
    let mut score = Score::new();
    score.set_multiplier(3.0);
    score.reset_multiplier();
    assert_eq!(score.multiplier, 1.0);
}
