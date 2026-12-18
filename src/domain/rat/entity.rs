use crate::domain::rat::state::{RatActivity, RatBehaviorState, WalkingState};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Facing {
    Left,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScreenBounds {
    pub width: u32,
    pub height: u32,
}

impl ScreenBounds {
    pub const fn new(width: u32, height: u32) -> Self {
        Self { width, height }
    }
}

#[derive(Debug, Clone)]
pub struct RatKinematics {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub speed: f32,
    pub facing: Facing,
    pub sprite_width: u32,
    pub sprite_height: u32,
}

/// Core domain entity representing the fat rat desktop pet.
pub struct RatEntity {
    pub kinematics: RatKinematics,
    bounds: ScreenBounds,
    state: Box<dyn RatBehaviorState>,
}

impl RatEntity {
    pub fn new(bounds: ScreenBounds, sprite_width: u32, sprite_height: u32, speed: f32) -> Self {
        let start_x = ((bounds.width / 3) as f32).max(16.0);
        let start_y = ((bounds.height / 2) as f32).max(16.0);

        let kinematics = RatKinematics {
            x: start_x,
            y: start_y,
            vx: 0.0,
            vy: 0.0,
            speed,
            facing: Facing::Right,
            sprite_width,
            sprite_height,
        };
        let initial_state = Box::new(WalkingState::new_random_target(&kinematics, bounds));

        Self {
            kinematics,
            bounds,
            state: initial_state,
        }
    }

    pub fn set_bounds(&mut self, bounds: ScreenBounds) {
        self.bounds = ScreenBounds {
            width: bounds.width.max(128),
            height: bounds.height.max(128),
        };
    }

    pub fn set_speed(&mut self, speed: f32) {
        self.kinematics.speed = speed.clamp(20.0, 800.0);
    }

    pub fn set_sprite_dimensions(&mut self, width: u32, height: u32) {
        self.kinematics.sprite_width = width;
        self.kinematics.sprite_height = height;
    }

    pub fn tick(&mut self, dt: f32) {
        let clamped_dt = dt.clamp(0.001, 0.25);
        if let Some(next_state) = self
            .state
            .update(clamped_dt, &mut self.kinematics, self.bounds)
        {
            self.state = next_state;
        }
    }

    pub fn activity(&self) -> RatActivity {
        self.state.activity()
    }

    pub fn frame_index(&self) -> usize {
        self.state.frame_index()
    }

    pub fn position_i32(&self) -> (i32, i32) {
        (
            self.kinematics.x.round() as i32,
            self.kinematics.y.round() as i32,
        )
    }

    pub fn velocity(&self) -> (f32, f32) {
        (self.kinematics.vx, self.kinematics.vy)
    }

    pub fn facing(&self) -> Facing {
        self.kinematics.facing
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rat_stays_within_screen_bounds_and_transitions_states() {
        let bounds = ScreenBounds::new(800, 600);
        let mut rat = RatEntity::new(bounds, 128, 96, 200.0);

        let mut saw_non_walking = false;
        for _ in 0..400 {
            rat.tick(0.05);
            let (x, y) = rat.position_i32();
            assert!((0..=(800 - 128)).contains(&x));
            assert!((0..=(600 - 96)).contains(&y));
            if rat.activity() != RatActivity::Walking {
                saw_non_walking = true;
            }
        }
        assert!(
            saw_non_walking,
            "Rat should eventually transition to Sniffing or EatingCheese"
        );
    }
}
