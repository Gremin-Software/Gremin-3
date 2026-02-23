use crate::domain::entities::{GameState, Player};

pub fn restart_game(player: &mut Player, game_state: &mut GameState) {
    *player = Player::new();
    game_state.restart();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_restart_with_fresh_state() {
        let mut player = Player::new();
        let mut game_state = GameState::new();

        player.jump();
        game_state.update_distance(100.0);
        game_state.add_coins(10);
        game_state.set_game_over();

        restart_game(&mut player, &mut game_state);

        assert!(!player.is_jumping);
        assert!(!player.is_dead);
        assert_eq!(game_state.score, 0);
        assert!((game_state.distance - 0.0).abs() < f32::EPSILON);
        assert!(!game_state.is_game_over);
    }

    #[test]
    fn should_reset_player_lane() {
        let mut player = Player::new();
        let mut game_state = GameState::new();

        player.move_left();

        restart_game(&mut player, &mut game_state);

        assert_eq!(player.lane, crate::domain::entities::Lane::Center);
    }
}
