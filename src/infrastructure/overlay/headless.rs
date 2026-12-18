use std::sync::Mutex;
use std::sync::mpsc::{self, Receiver, Sender};

use crate::domain::errors::{DomainError, DomainResult};
use crate::domain::ports::{OverlayCommand, OverlayController};
use crate::infrastructure::overlay::OverlayRunner;

/// Headless/No-Op overlay used when `--no-overlay` is passed or no display server is present.
pub struct HeadlessOverlayController {
    tx: Mutex<Sender<OverlayCommand>>,
}

pub struct HeadlessOverlayRunner {
    rx: Receiver<OverlayCommand>,
}

pub fn create_headless_overlay() -> (HeadlessOverlayController, Box<dyn OverlayRunner>) {
    let (tx, rx) = mpsc::channel();
    (
        HeadlessOverlayController { tx: Mutex::new(tx) },
        Box::new(HeadlessOverlayRunner { rx }),
    )
}

impl OverlayController for HeadlessOverlayController {
    fn backend_name(&self) -> &str {
        "Disabled (Headless)"
    }

    fn dispatch(&self, cmd: OverlayCommand) -> DomainResult<()> {
        if let Ok(tx) = self.tx.lock() {
            let _ = tx.send(cmd);
            Ok(())
        } else {
            Err(DomainError::ActuatorFailure {
                backend: "HeadlessOverlay".to_string(),
                message: "channel mutex poisoned".to_string(),
            })
        }
    }
}

impl OverlayRunner for HeadlessOverlayRunner {
    fn run_main_loop(self: Box<Self>) -> DomainResult<()> {
        while let Ok(cmd) = self.rx.recv() {
            if cmd == OverlayCommand::Shutdown {
                break;
            }
        }
        Ok(())
    }
}
