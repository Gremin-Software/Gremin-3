use crate::domain::entities::{GameState, Player};

#[must_use]
pub fn handle_death(player: &mut Player, game_state: &mut GameState) -> bool {
    if player.is_dead {
        return false;
    }

    player.die();
    game_state.set_game_over();
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_trigger_game_over_on_collision() {
        let mut player = Player::new();
        let mut game_state = GameState::new();
        handle_death(&mut player, &mut game_state);
        assert!(game_state.is_game_over);
    }

    #[test]
    fn should_mark_player_as_dead() {
        let mut player = Player::new();
        let mut game_state = GameState::new();
        handle_death(&mut player, &mut game_state);
        assert!(player.is_dead);
    }

    #[test]
    fn should_return_true_on_first_death() {
        let mut player = Player::new();
        let mut game_state = GameState::new();
        let result = handle_death(&mut player, &mut game_state);
        assert!(result);
    }

    #[test]
    fn should_return_false_on_already_dead() {
        let mut player = Player::new();
        let mut game_state = GameState::new();
        handle_death(&mut player, &mut game_state);
        let result = handle_death(&mut player, &mut game_state);
        assert!(!result);
    }
}
