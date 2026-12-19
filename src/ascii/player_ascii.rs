use std::cmp::{max, min};

use crate::ascii::animation::Animation;

use crate::GameError;

const X_SIZE: usize = 3;
const Y_SIZE: usize = 3;

// ------------------------------------------------------------
const IDLE_ANIMATION_SIZE: usize = 2;
const PLAYER_SPRITE_IDLE: [&'static str; X_SIZE * Y_SIZE * IDLE_ANIMATION_SIZE] = [
    //Frame 1
    "%", "o", "%", "/", "|", "\\", "/", "%", "\\", //Frame 2
    "%", "O", "%", "/", "|", "\\", "/", "%", "\\",
];
// ------------------------------------------------------------
const WALKING_ANIMATION_SIZE: usize = 3;
const PLAYER_SPRITE_WALKING: [&'static str; X_SIZE * Y_SIZE * WALKING_ANIMATION_SIZE] = [
    //Frame 1
    "%", "o", "%", "/", "|", "\\", "/", "%", "\\", //Frame 2
    "%", "o", "%", "/", "|", "\\", "%", "|", "%", //Frame 3
    "%", "o", "%", "/", "|", "\\", "\\", "%", "/",
];
// ------------------------------------------------------------
enum ActiveAnimation {
    Idle,
    Walking,
    Attack,
    Block,
}

pub struct PlayerAscii {
    position_x: usize,
    position_y: usize,
    x_size: usize,
    y_size: usize,
    active_animation: ActiveAnimation,
    animation_size: usize,
    frame_count: usize,
}

impl PlayerAscii {
    pub fn new() -> Self {
        Self {
            position_x: 0,
            position_y: 0,
            x_size: X_SIZE,
            y_size: Y_SIZE,
            active_animation: ActiveAnimation::Idle,
            animation_size: IDLE_ANIMATION_SIZE,
            frame_count: 1,
        }
    }
}

impl Animation for PlayerAscii {
    fn get_size(&self) -> (usize, usize) {
        (self.x_size, self.y_size)
    }

    fn update_frame(&mut self) {
        self.frame_count += 1;

        if self.frame_count > self.animation_size {
            self.frame_count = 1;
        }
    }

    fn get_frame_number(&self) -> usize {
        self.frame_count
    }

    fn set_frame_number(&mut self, frame: usize) -> Result<(), GameError> {
        if frame == 0 || frame > self.animation_size {
            return Err(GameError::AnimationInvalidFrame);
        }

        self.frame_count = frame;

        Ok(())
    }

    fn get_frame(&self) -> &'static [&'static str] {
        let animation: &[&str] = match self.active_animation {
            ActiveAnimation::Idle => &PLAYER_SPRITE_IDLE,
            ActiveAnimation::Walking => &PLAYER_SPRITE_WALKING,
            _ => {
                todo!()
            }
        };

        let frame_len = X_SIZE * Y_SIZE;

        let safe_idx = (self.frame_count - 1) % self.animation_size;
        let start = safe_idx * frame_len;
        let end = start + frame_len;

        &animation[start..end]
    }

    fn get_position_rel(&self) -> (usize, usize) {
        (self.position_x, self.position_y)
    }

    fn set_position_rel(
        &mut self,
        x: usize,
        y: usize,
        max_x: usize,
        max_y: usize,
    ) -> Result<(), GameError> {
        let limit_x = max(0, max_x - self.x_size);
        let limit_y = max(0, max_y - self.y_size);

        let px = clamp(x, 0, limit_x);
        let py = clamp(y, 0, limit_y);

        //let abs_idx = py * max_x + px;

        self.position_x = px;
        self.position_y = py;

        Ok(())
    }

    fn change_animation(&mut self, id: usize) -> Result<(), GameError> {
        let size: usize = match id {
            0 => {
                self.active_animation = ActiveAnimation::Idle;
                IDLE_ANIMATION_SIZE
            }
            1 => {
                self.active_animation = ActiveAnimation::Walking;
                WALKING_ANIMATION_SIZE
            }
            2 => {
                self.active_animation = ActiveAnimation::Attack;
                todo!()
            }
            3 => {
                self.active_animation = ActiveAnimation::Block;
                todo!()
            }
            _ => return Err(GameError::AnimationInvalidID),
        };

        self.animation_size = size;
        self.frame_count = 1;

        Ok(())
    }
}

fn clamp(val: usize, min_val: usize, max_val: usize) -> usize {
    max(min_val, min(val, max_val))
}
