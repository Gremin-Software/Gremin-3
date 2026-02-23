pub mod handle_collision;
pub mod handle_death;
pub mod move_player;
pub mod restart_game;
pub mod spawn_obstacles;
pub mod update_game;

mod handle_collision_test;
mod move_player_test;
mod spawn_obstacles_test;

pub use handle_collision::{check_all_collisions, handle_collision, CollisionOutcome};
pub use handle_death::handle_damage;
pub use move_player::execute_move;
pub use restart_game::restart_game;
pub use spawn_obstacles::{spawn_from_pattern, spawn_next_batch};
pub use update_game::update_game;
