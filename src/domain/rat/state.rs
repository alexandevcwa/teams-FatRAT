use rand::Rng;

use crate::domain::rat::entity::{Facing, RatKinematics, ScreenBounds};

/// Observable high-level activity of the pixel-art fat rat.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RatActivity {
    Walking,
    Sniffing,
    EatingCheese,
}

impl RatActivity {
    pub fn label(self) -> &'static str {
        match self {
            Self::Walking => "Walking across screen",
            Self::Sniffing => "Sniffing for crumbs",
            Self::EatingCheese => "Munching cheddar cheese",
        }
    }
}

/// State Pattern contract governing the fat rat's autonomous behavior and sprite animation timing.
pub trait RatBehaviorState: Send + Sync {
    fn activity(&self) -> RatActivity;
    fn frame_index(&self) -> usize;
    fn update(
        &mut self,
        dt: f32,
        kinematics: &mut RatKinematics,
        bounds: ScreenBounds,
    ) -> Option<Box<dyn RatBehaviorState>>;
}

/// State 1: Waddling toward a target waypoint on the monitor.
pub struct WalkingState {
    target_x: f32,
    target_y: f32,
    anim_timer: f32,
    frame: usize,
    walk_elapsed: f32,
    max_walk_secs: f32,
}

impl WalkingState {
    pub fn new_random_target(kinematics: &RatKinematics, bounds: ScreenBounds) -> Self {
        let mut rng = rand::thread_rng();
        let max_x = (bounds.width as f32 - kinematics.sprite_width as f32).max(16.0);
        let max_y = (bounds.height as f32 - kinematics.sprite_height as f32).max(16.0);

        let target_x = rng.gen_range(8.0..=max_x);
        let target_y = rng.gen_range(8.0..=max_y);
        let max_walk_secs = rng.gen_range(3.5..=7.5);

        Self {
            target_x,
            target_y,
            anim_timer: 0.0,
            frame: 0,
            walk_elapsed: 0.0,
            max_walk_secs,
        }
    }
}

impl RatBehaviorState for WalkingState {
    fn activity(&self) -> RatActivity {
        RatActivity::Walking
    }

    fn frame_index(&self) -> usize {
        self.frame
    }

    fn update(
        &mut self,
        dt: f32,
        kinematics: &mut RatKinematics,
        bounds: ScreenBounds,
    ) -> Option<Box<dyn RatBehaviorState>> {
        self.walk_elapsed += dt;
        self.anim_timer += dt;

        // 4-frame waddle cycle proportional to speed
        let frame_interval = (14.0 / kinematics.speed.max(30.0)).clamp(0.08, 0.22);
        if self.anim_timer >= frame_interval {
            self.anim_timer -= frame_interval;
            self.frame = (self.frame + 1) % 4;
        }

        let dx = self.target_x - kinematics.x;
        let dy = self.target_y - kinematics.y;
        let dist = (dx * dx + dy * dy).sqrt();

        if dist < 6.0 || self.walk_elapsed >= self.max_walk_secs {
            kinematics.vx = 0.0;
            kinematics.vy = 0.0;
            let mut rng = rand::thread_rng();
            // 40% chance to stop and eat a chunk of cheese, 60% chance to sniff before walking again
            if rng.gen_bool(0.4) {
                return Some(Box::new(EatingCheeseState::new()));
            } else {
                return Some(Box::new(SniffingState::new()));
            }
        }

        let dir_x = dx / dist;
        let dir_y = dy / dist;
        kinematics.vx = dir_x * kinematics.speed;
        kinematics.vy = dir_y * kinematics.speed;

        if kinematics.vx < -1.0 {
            kinematics.facing = Facing::Left;
        } else if kinematics.vx > 1.0 {
            kinematics.facing = Facing::Right;
        }

        kinematics.x += kinematics.vx * dt;
        kinematics.y += kinematics.vy * dt;

        // Clamp and bounce inside monitor bounds
        let max_x = (bounds.width as f32 - kinematics.sprite_width as f32).max(0.0);
        let max_y = (bounds.height as f32 - kinematics.sprite_height as f32).max(0.0);

        if kinematics.x <= 0.0 {
            kinematics.x = 0.0;
            self.target_x = max_x * 0.75;
            kinematics.facing = Facing::Right;
        } else if kinematics.x >= max_x {
            kinematics.x = max_x;
            self.target_x = max_x * 0.25;
            kinematics.facing = Facing::Left;
        }

        if kinematics.y <= 0.0 {
            kinematics.y = 0.0;
            self.target_y = max_y * 0.75;
        } else if kinematics.y >= max_y {
            kinematics.y = max_y;
            self.target_y = max_y * 0.25;
        }

        None
    }
}

/// State 2: Brief pause twitching whiskers and sniffing the air.
pub struct SniffingState {
    remaining_secs: f32,
    anim_timer: f32,
    frame: usize,
}

impl SniffingState {
    pub fn new() -> Self {
        let mut rng = rand::thread_rng();
        Self {
            remaining_secs: rng.gen_range(1.1..=2.1),
            anim_timer: 0.0,
            frame: 0,
        }
    }
}

impl Default for SniffingState {
    fn default() -> Self {
        Self::new()
    }
}

impl RatBehaviorState for SniffingState {
    fn activity(&self) -> RatActivity {
        RatActivity::Sniffing
    }

    fn frame_index(&self) -> usize {
        self.frame
    }

    fn update(
        &mut self,
        dt: f32,
        kinematics: &mut RatKinematics,
        bounds: ScreenBounds,
    ) -> Option<Box<dyn RatBehaviorState>> {
        kinematics.vx = 0.0;
        kinematics.vy = 0.0;
        self.remaining_secs -= dt;
        self.anim_timer += dt;

        if self.anim_timer >= 0.18 {
            self.anim_timer -= 0.18;
            self.frame = (self.frame + 1) % 2;
        }

        if self.remaining_secs <= 0.0 {
            Some(Box::new(WalkingState::new_random_target(
                kinematics, bounds,
            )))
        } else {
            None
        }
    }
}

/// State 3: Sitting down on chubby haunches and munching a pixel wedge of cheese.
pub struct EatingCheeseState {
    remaining_secs: f32,
    anim_timer: f32,
    frame: usize,
}

impl EatingCheeseState {
    pub fn new() -> Self {
        let mut rng = rand::thread_rng();
        Self {
            remaining_secs: rng.gen_range(2.8..=4.4),
            anim_timer: 0.0,
            frame: 0,
        }
    }
}

impl Default for EatingCheeseState {
    fn default() -> Self {
        Self::new()
    }
}

impl RatBehaviorState for EatingCheeseState {
    fn activity(&self) -> RatActivity {
        RatActivity::EatingCheese
    }

    fn frame_index(&self) -> usize {
        self.frame
    }

    fn update(
        &mut self,
        dt: f32,
        kinematics: &mut RatKinematics,
        bounds: ScreenBounds,
    ) -> Option<Box<dyn RatBehaviorState>> {
        kinematics.vx = 0.0;
        kinematics.vy = 0.0;
        self.remaining_secs -= dt;
        self.anim_timer += dt;

        if self.anim_timer >= 0.22 {
            self.anim_timer -= 0.22;
            self.frame = (self.frame + 1) % 3;
        }

        if self.remaining_secs <= 0.0 {
            Some(Box::new(WalkingState::new_random_target(
                kinematics, bounds,
            )))
        } else {
            None
        }
    }
}
