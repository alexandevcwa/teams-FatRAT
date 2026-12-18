pub mod jiggle;
pub mod random_walk;
pub mod sync_rat;

use crate::domain::config::StrategyKind;
use crate::domain::ports::MovementStrategy;

pub use jiggle::MicroJiggleStrategy;
pub use random_walk::RandomWalkStrategy;
pub use sync_rat::SyncWithRatStrategy;

/// Factory method to instantiate the chosen `MovementStrategy` (Open/Closed Principle).
pub fn build_strategy(kind: StrategyKind) -> Box<dyn MovementStrategy> {
    match kind {
        StrategyKind::Jiggle => Box::new(MicroJiggleStrategy::new()),
        StrategyKind::Sync => Box::new(SyncWithRatStrategy::new()),
        StrategyKind::Random => Box::new(RandomWalkStrategy::new()),
    }
}
