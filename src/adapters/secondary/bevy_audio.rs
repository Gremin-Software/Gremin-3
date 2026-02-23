use crate::domain::ports::{AudioPort, MusicTrack, SoundEffect};
use bevy::prelude::Resource;

/// Bevy-based audio adapter.
#[derive(Resource)]
pub struct BevyAudioAdapter {
    volume: f32,
    is_muted: bool,
}

impl BevyAudioAdapter {
    /// Creates a new Bevy audio adapter.
    #[must_use]
    pub fn new() -> Self {
        Self {
            volume: 0.8,
            is_muted: false,
        }
    }
}

impl Default for BevyAudioAdapter {
    fn default() -> Self {
        Self::new()
    }
}

impl AudioPort for BevyAudioAdapter {
    fn play_sound(&mut self, _effect: SoundEffect) {
        // TODO: Implement with Bevy audio when sound assets are available
    }

    fn play_music(&mut self, _track: MusicTrack) {
        // TODO: Implement with Bevy audio when music assets are available
    }

    fn stop_all(&mut self) {
        // TODO: Implement with Bevy audio
    }

    fn set_volume(&mut self, volume: f32) {
        self.volume = volume.clamp(0.0, 1.0);
    }
}
