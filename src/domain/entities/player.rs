use crate::config::PLAYER_JUMP_DURATION;

const INITIAL_LIVES: u32 = 5;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Lane {
    Left,
    #[default]
    Center,
    Right,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Player {
    pub lane: Lane,
    pub is_jumping: bool,
    pub is_sliding: bool,
    pub jump_timer: f32,
    pub is_dead: bool,
    pub lives: u32,
}

impl Default for Player {
    fn default() -> Self {
        Self {
            lane: Lane::Center,
            is_jumping: false,
            is_sliding: false,
            jump_timer: 0.0,
            is_dead: false,
            lives: INITIAL_LIVES,
        }
    }
}

impl Player {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn move_left(&mut self) {
        self.lane = match self.lane {
            Lane::Left => Lane::Left,
            Lane::Center => Lane::Left,
            Lane::Right => Lane::Center,
        };
    }

    pub fn move_right(&mut self) {
        self.lane = match self.lane {
            Lane::Left => Lane::Center,
            Lane::Center => Lane::Right,
            Lane::Right => Lane::Right,
        };
    }

    pub fn jump(&mut self) {
        if !self.is_jumping {
            self.is_jumping = true;
            self.is_sliding = false;
            self.jump_timer = PLAYER_JUMP_DURATION;
        }
    }

    pub fn slide(&mut self) {
        self.is_sliding = true;
        self.is_jumping = false;
    }

    pub fn land(&mut self) {
        self.is_jumping = false;
        self.jump_timer = 0.0;
    }

    pub fn stand(&mut self) {
        self.is_sliding = false;
    }

    pub fn update_jump(&mut self, delta_time: f32) {
        if self.is_jumping {
            self.jump_timer = (self.jump_timer - delta_time).max(0.0);
            if self.jump_timer <= 0.0 {
                self.land();
            }
        }
    }

    pub fn take_damage(&mut self) {
        if self.lives > 0 {
            self.lives -= 1;
        }
        if self.lives == 0 {
            self.is_dead = true;
        }
    }

    pub fn respawn(&mut self) -> bool {
        if self.lives == 0 {
            return false;
        }
        self.lane = Lane::Center;
        self.is_jumping = false;
        self.is_sliding = false;
        self.jump_timer = 0.0;
        self.is_dead = false;
        true
    }
}
