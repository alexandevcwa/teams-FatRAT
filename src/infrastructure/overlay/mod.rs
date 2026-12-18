pub mod headless;
#[cfg(target_os = "linux")]
pub mod wayland_layer;
pub mod winit_overlay;

use std::sync::Arc;

use crate::domain::errors::DomainResult;
use crate::domain::ports::OverlayController;

/// Main-thread execution loop abstraction for the active desktop overlay backend.
pub trait OverlayRunner {
    fn run_main_loop(self: Box<Self>) -> DomainResult<()>;
}

pub type OverlayPair = (Arc<dyn OverlayController>, Box<dyn OverlayRunner>);
