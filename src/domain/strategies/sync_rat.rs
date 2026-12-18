use crate::domain::ports::{MouseDelta, MovementContext, MovementStrategy};

/// Moves the mouse subtly along the direction vector of the walking pixel-art fat rat.
/// If the rat is resting/eating cheese, emits a tiny 1px heartbeat twitch so the screen stays awake.
#[derive(Debug, Default)]
pub struct SyncWithRatStrategy {
    resting_flip: bool,
}

impl SyncWithRatStrategy {
    pub fn new() -> Self {
        Self {
            resting_flip: false,
        }
    }
}

impl MovementStrategy for SyncWithRatStrategy {
    fn name(&self) -> &'static str {
        "sync"
    }

    fn compute_delta(&mut self, ctx: &MovementContext) -> Option<MouseDelta> {
        let amp = ctx.amplitude_px.max(1) as f32;
        let (vx, vy) = ctx.rat_velocity;
        let mag = (vx * vx + vy * vy).sqrt();

        if ctx.rat_is_walking && mag > 1.0 {
            let dx = ((vx / mag) * amp).round() as i32;
            let dy = ((vy / mag) * amp).round() as i32;
            let safe_dx = if dx == 0 && dy == 0 { 1 } else { dx };
            Some(MouseDelta::new(safe_dx, dy))
        } else {
            let sign = if self.resting_flip { -1 } else { 1 };
            self.resting_flip = !self.resting_flip;
            Some(MouseDelta::new(sign, 0))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn follows_rat_direction_when_walking() {
        let mut strat = SyncWithRatStrategy::new();
        let ctx = MovementContext {
            tick_index: 1,
            amplitude_px: 5,
            rat_velocity: (-100.0, 0.0),
            rat_is_walking: true,
        };
        let delta = strat.compute_delta(&ctx).unwrap();
        assert_eq!(delta, MouseDelta::new(-5, 0));
    }
}
