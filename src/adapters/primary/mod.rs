pub mod bevy_input;
pub mod bevy_systems;

pub use bevy_input::BevyInputAdapter;
pub use bevy_systems::{
    CoinInstance, CoinMarker, GameLoopResource, ObstacleInstance, ObstacleMarker, PlayerMarker,
};
