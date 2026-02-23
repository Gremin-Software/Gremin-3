/// Bevy-based renderer adapter.
/// Provides rendering utilities for the game.
pub struct BevyRendererAdapter;

impl BevyRendererAdapter {
    /// Creates a new renderer adapter.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }

    /// Returns the default camera transform for the game.
    #[must_use]
    pub const fn default_camera_transform() -> (f32, f32, f32) {
        (0.0, 5.0, 10.0)
    }

    /// Returns the default lighting direction.
    #[must_use]
    pub const fn default_light_direction() -> (f32, f32, f32) {
        (-0.5, -1.0, -0.5)
    }
}

impl Default for BevyRendererAdapter {
    fn default() -> Self {
        Self::new()
    }
}
