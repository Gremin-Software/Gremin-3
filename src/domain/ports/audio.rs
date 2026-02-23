/// Represents sound effects in the game.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SoundEffect {
    CoinCollect,
    PowerUpCollect,
    ObstacleHit,
    Jump,
    Slide,
}

/// Represents background music tracks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MusicTrack {
    Main,
    Menu,
    GameOver,
}

/// Port for handling game audio.
pub trait AudioPort {
    /// Plays a sound effect.
    fn play_sound(&mut self, effect: SoundEffect);

    /// Plays background music.
    fn play_music(&mut self, track: MusicTrack);

    /// Stops all audio.
    fn stop_all(&mut self);

    /// Sets the master volume (0.0 to 1.0).
    fn set_volume(&mut self, volume: f32);
}
