use crate::config::PLAYER_JUMP_DURATION;

pub const JUMP_HEIGHT: f32 = 2.0;

#[must_use]
pub fn calculate_jump_height(is_jumping: bool, jump_timer: f32, total_duration: f32) -> f32 {
    if !is_jumping || total_duration <= 0.0 {
        return 0.0;
    }

    let progress = jump_timer / total_duration;
    let height = 4.0 * JUMP_HEIGHT * progress * (1.0 - progress);
    height.max(0.0)
}
