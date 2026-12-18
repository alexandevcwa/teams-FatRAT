use crate::domain::errors::DomainResult;

/// Relative 2D cursor displacement in pixels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MouseDelta {
    pub dx: i32,
    pub dy: i32,
}

impl MouseDelta {
    pub const fn new(dx: i32, dy: i32) -> Self {
        Self { dx, dy }
    }

    pub const fn is_zero(self) -> bool {
        self.dx == 0 && self.dy == 0
    }
}

/// Snapshot passed to a `MovementStrategy` on each movement tick.
#[derive(Debug, Clone, Copy)]
pub struct MovementContext {
    pub tick_index: u64,
    pub amplitude_px: i32,
    pub rat_velocity: (f32, f32),
    pub rat_is_walking: bool,
}

/// Strategy Pattern: calculates the next relative mouse delta.
pub trait MovementStrategy: Send + Sync {
    fn name(&self) -> &'static str;
    fn compute_delta(&mut self, ctx: &MovementContext) -> Option<MouseDelta>;
}

/// ISP / DIP Port: emits relative mouse movements into the host operating system.
pub trait MouseActuator: Send + Sync {
    fn backend_name(&self) -> &str;
    fn move_relative(&self, delta: MouseDelta) -> DomainResult<()>;
}

/// ISP / DIP Port: inhibits display blanking, idle away status, and OS sleep.
pub trait SleepInhibitor: Send + Sync {
    fn backend_name(&self) -> &str;
    fn set_inhibited(&mut self, active: bool) -> DomainResult<()>;
    fn is_inhibited(&self) -> bool;
}

/// Commands dispatched asynchronously from the orchestrator/REPL to the desktop overlay.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum OverlayCommand {
    Show,
    Hide,
    SyncConfig { scale: u32, speed: f32 },
    Shutdown,
}

/// ISP / DIP Port: controls the transparent desktop pixel-art rat overlay.
pub trait OverlayController: Send + Sync {
    fn backend_name(&self) -> &str;
    fn dispatch(&self, cmd: OverlayCommand) -> DomainResult<()>;
}
