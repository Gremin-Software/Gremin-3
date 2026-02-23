use crate::config::{COIN_SPAWN_DISTANCE, MIN_OBSTACLE_GAP, OBSTACLE_SPAWN_INTERVAL};
use crate::domain::entities::{Coin, Lane, Obstacle, ObstacleType};

#[derive(Debug, Clone, PartialEq)]
pub struct ObstacleSpawn {
    pub obstacle_type: ObstacleType,
    pub lane: Lane,
    pub distance: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CoinSpawn {
    pub lane: Lane,
    pub distance: f32,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct SegmentContent {
    pub obstacles: Vec<ObstacleSpawn>,
    pub coins: Vec<CoinSpawn>,
}

#[must_use]
pub fn generate_segment_content(start_distance: f32, length: f32, seed: u64) -> SegmentContent {
    let mut content = SegmentContent::default();
    let mut last_obstacle_distance = start_distance;
    let mut last_coin_distance = start_distance;

    let mut current_distance = start_distance + OBSTACLE_SPAWN_INTERVAL;

    while current_distance < start_distance + length {
        let random_value = pseudo_random(seed, current_distance as u64);

        if current_distance - last_obstacle_distance >= MIN_OBSTACLE_GAP {
            let lane = lane_from_random(random_value);
            content.obstacles.push(ObstacleSpawn {
                obstacle_type: ObstacleType::Jump,
                lane,
                distance: current_distance,
            });
            last_obstacle_distance = current_distance;
        }

        if current_distance - last_coin_distance >= COIN_SPAWN_DISTANCE {
            let coin_random = pseudo_random(seed, (current_distance + 1000.0) as u64);
            let coin_lane = lane_from_random(coin_random);

            let too_close_to_obstacle = content
                .obstacles
                .iter()
                .any(|o| o.lane == coin_lane && (o.distance - current_distance).abs() < 2.0);

            if !too_close_to_obstacle {
                content.coins.push(CoinSpawn {
                    lane: coin_lane,
                    distance: current_distance,
                });
                last_coin_distance = current_distance;
            }
        }

        current_distance += OBSTACLE_SPAWN_INTERVAL;
    }

    content
}

fn pseudo_random(seed: u64, position: u64) -> u32 {
    let mut state = seed.wrapping_add(position);
    state ^= state >> 12;
    state ^= state << 25;
    state ^= state >> 27;
    (state.wrapping_mul(0x2545F4914F6CDD1D) >> 32) as u32
}

fn lane_from_random(random: u32) -> Lane {
    match random % 3 {
        0 => Lane::Left,
        1 => Lane::Center,
        _ => Lane::Right,
    }
}
