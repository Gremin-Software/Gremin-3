use crate::domain::entities::{GameState, Player};

#[must_use]
pub fn handle_damage(player: &mut Player, game_state: &mut GameState) -> bool {
    if player.is_dead {
        return false;
    }

    player.take_damage();

    if player.is_dead {
        game_state.set_game_over();
    }

    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_reduce_player_lives_on_damage() {
        let mut player = Player::new();
        let mut game_state = GameState::new();
        handle_damage(&mut player, &mut game_state);
        assert_eq!(player.lives, 4);
    }

    #[test]
    fn should_not_set_game_over_when_lives_remain() {
        let mut player = Player::new();
        let mut game_state = GameState::new();
        handle_damage(&mut player, &mut game_state);
        assert!(!game_state.is_game_over);
    }

    #[test]
    fn should_set_game_over_when_lives_reach_zero() {
        let mut player = Player::new();
        let mut game_state = GameState::new();
        for _ in 0..5 {
            handle_damage(&mut player, &mut game_state);
        }
        assert!(game_state.is_game_over);
        assert!(player.is_dead);
    }

    #[test]
    fn should_return_false_when_already_dead() {
        let mut player = Player::new();
        let mut game_state = GameState::new();
        for _ in 0..5 {
            handle_damage(&mut player, &mut game_state);
        }
        let result = handle_damage(&mut player, &mut game_state);
        assert!(!result);
    }

    #[test]
    fn should_return_true_on_successful_damage() {
        let mut player = Player::new();
        let mut game_state = GameState::new();
        let result = handle_damage(&mut player, &mut game_state);
        assert!(result);
    }
}
