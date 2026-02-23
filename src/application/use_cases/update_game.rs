use crate::config::PLAYER_SPEED;
use crate::domain::entities::{GameState, Player};

pub fn update_game(player: &mut Player, game_state: &mut GameState, delta_time: f32) {
    if game_state.is_game_over {
        return;
    }

    player.update_jump(delta_time);

    let new_distance = game_state.distance + PLAYER_SPEED * delta_time;
    game_state.update_distance(new_distance);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_update_distance_on_each_tick() {
        let mut player = Player::new();
        let mut game_state = GameState::new();
        update_game(&mut player, &mut game_state, 0.1);
        assert!(game_state.distance > 0.0);
    }

    #[test]
    fn should_update_jump_timer_on_each_tick() {
        let mut player = Player::new();
        let mut game_state = GameState::new();
        player.jump();
        let initial_timer = player.jump_timer;
        update_game(&mut player, &mut game_state, 0.1);
        assert!(player.jump_timer < initial_timer);
    }

    #[test]
    fn should_not_update_when_game_over() {
        let mut player = Player::new();
        let mut game_state = GameState::new();
        game_state.set_game_over();
        update_game(&mut player, &mut game_state, 0.1);
        assert!((game_state.distance - 0.0).abs() < f32::EPSILON);
    }
}
