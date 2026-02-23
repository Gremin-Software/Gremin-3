pub mod handle_collision;
pub mod move_player;
pub mod spawn_obstacles;

mod handle_collision_test;
mod move_player_test;
mod spawn_obstacles_test;

pub use handle_collision::{check_all_collisions, handle_collision, CollisionOutcome};
pub use move_player::execute_move;
pub use spawn_obstacles::{spawn_from_pattern, spawn_next_batch};
