use crate::domain::entities::{Lane, ObstacleType};
use crate::domain::services::track_generator::{generate_segment_content, SegmentContent};

#[test]
fn should_generate_obstacles_in_random_lanes() {
    let content = generate_segment_content(0.0, 50.0, 0);

    for obstacle in &content.obstacles {
        assert!(matches!(
            obstacle.lane,
            Lane::Left | Lane::Center | Lane::Right
        ));
    }
}

#[test]
fn should_generate_coins_in_random_lanes() {
    let content = generate_segment_content(0.0, 50.0, 0);

    for coin in &content.coins {
        assert!(matches!(coin.lane, Lane::Left | Lane::Center | Lane::Right));
    }
}

#[test]
fn should_maintain_minimum_gap_between_obstacles() {
    use crate::config::MIN_OBSTACLE_GAP;

    let content = generate_segment_content(0.0, 100.0, 0);

    let mut sorted_obstacles = content.obstacles.clone();
    sorted_obstacles.sort_by(|a, b| a.distance.partial_cmp(&b.distance).unwrap());

    for window in sorted_obstacles.windows(2) {
        let gap = window[1].distance - window[0].distance;
        assert!(gap >= MIN_OBSTACLE_GAP);
    }
}

#[test]
fn should_not_place_obstacle_and_coin_at_same_position() {
    let content = generate_segment_content(0.0, 50.0, 0);

    for obstacle in &content.obstacles {
        for coin in &content.coins {
            if obstacle.lane == coin.lane {
                let distance_diff = (obstacle.distance - coin.distance).abs();
                assert!(
                    distance_diff > 2.0,
                    "Obstacle and coin too close at distance {}",
                    distance_diff
                );
            }
        }
    }
}

#[test]
fn should_generate_jump_obstacles_only() {
    let content = generate_segment_content(0.0, 50.0, 0);

    for obstacle in &content.obstacles {
        assert!(matches!(obstacle.obstacle_type, ObstacleType::Jump));
    }
}

#[test]
fn should_place_obstacles_within_segment_bounds() {
    let start = 100.0;
    let length = 50.0;
    let content = generate_segment_content(start, length, 0);

    for obstacle in &content.obstacles {
        assert!(obstacle.distance >= start);
        assert!(obstacle.distance < start + length);
    }
}

#[test]
fn should_place_coins_within_segment_bounds() {
    let start = 100.0;
    let length = 50.0;
    let content = generate_segment_content(start, length, 0);

    for coin in &content.coins {
        assert!(coin.distance >= start);
        assert!(coin.distance < start + length);
    }
}
