pub mod collision;
pub mod scoring;
pub mod spawn;

mod collision_test;
mod scoring_test;
mod spawn_test;

pub use collision::{check_collision, CollisionResult};
pub use scoring::{calculate_score, Score};
pub use spawn::{generate_obstacles, SpawnConfig, SpawnPattern};
