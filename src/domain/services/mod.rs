pub mod coin_collection;
pub mod collision;
pub mod debris_spawner;
pub mod jump;
pub mod scoring;
pub mod spawn;
pub mod track_generator;

mod coin_collection_test;
mod collision_test;
mod debris_spawner_test;
mod jump_test;
mod scoring_test;
mod spawn_test;
mod track_generator_test;

pub use coin_collection::{check_coin_collection, CollectionResult};
pub use collision::{check_collision, CollisionResult};
pub use debris_spawner::generate_debris;
pub use jump::calculate_jump_height;
pub use scoring::{calculate_score, Score};
pub use spawn::{generate_obstacles, SpawnConfig, SpawnPattern};
pub use track_generator::{generate_segment_content, CoinSpawn, ObstacleSpawn, SegmentContent};
