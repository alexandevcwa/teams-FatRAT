use rand::Rng;

use crate::domain::ports::{MouseDelta, MovementContext, MovementStrategy};

/// Emits bounded organic random cursor nudges.
#[derive(Debug, Default)]
pub struct RandomWalkStrategy;

impl RandomWalkStrategy {
    pub fn new() -> Self {
        Self
    }
}

impl MovementStrategy for RandomWalkStrategy {
    fn name(&self) -> &'static str {
        "random"
    }

    fn compute_delta(&mut self, ctx: &MovementContext) -> Option<MouseDelta> {
        let amp = ctx.amplitude_px.max(1);
        let mut rng = rand::thread_rng();
        let mut dx = rng.gen_range(-amp..=amp);
        let dy = rng.gen_range(-amp..=amp);
        if dx == 0 && dy == 0 {
            dx = if rng.gen_bool(0.5) { 1 } else { -1 };
        }
        Some(MouseDelta::new(dx, dy))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn random_walk_stays_within_amplitude_and_non_zero() {
        let mut strat = RandomWalkStrategy::new();
        let ctx = MovementContext {
            tick_index: 0,
            amplitude_px: 6,
            rat_velocity: (0.0, 0.0),
            rat_is_walking: false,
        };
        for _ in 0..50 {
            let d = strat.compute_delta(&ctx).unwrap();
            assert!(!d.is_zero());
            assert!(d.dx.abs() <= 6 && d.dy.abs() <= 6);
        }
    }
}
