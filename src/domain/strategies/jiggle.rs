use crate::domain::ports::{MouseDelta, MovementContext, MovementStrategy};

/// Alternating micro-jiggle strategy (+dx/+dy then -dx/-dy) producing zero cumulative drift.
#[derive(Debug, Default)]
pub struct MicroJiggleStrategy {
    flip: bool,
}

impl MicroJiggleStrategy {
    pub fn new() -> Self {
        Self { flip: false }
    }
}

impl MovementStrategy for MicroJiggleStrategy {
    fn name(&self) -> &'static str {
        "jiggle"
    }

    fn compute_delta(&mut self, ctx: &MovementContext) -> Option<MouseDelta> {
        let amp = ctx.amplitude_px.max(1);
        let sign = if self.flip { -1 } else { 1 };
        self.flip = !self.flip;
        Some(MouseDelta::new(amp * sign, sign))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_net_drift_over_paired_ticks() {
        let mut strat = MicroJiggleStrategy::new();
        let ctx = MovementContext {
            tick_index: 0,
            amplitude_px: 4,
            rat_velocity: (0.0, 0.0),
            rat_is_walking: false,
        };

        let d1 = strat.compute_delta(&ctx).unwrap();
        let d2 = strat.compute_delta(&ctx).unwrap();
        assert_eq!(d1.dx + d2.dx, 0);
        assert_eq!(d1.dy + d2.dy, 0);
        assert!(!d1.is_zero());
    }
}
