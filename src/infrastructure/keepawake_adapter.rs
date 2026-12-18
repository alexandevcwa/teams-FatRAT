use keepawake::{Builder, KeepAwake};

use crate::domain::errors::{DomainError, DomainResult};
use crate::domain::ports::SleepInhibitor;

/// Cross-platform OS sleep and screen-blanking inhibitor (Win32 `SetThreadExecutionState` / Linux D-Bus).
pub struct KeepAwakeAdapter {
    handle: Option<KeepAwake>,
    backend_label: &'static str,
}

impl KeepAwakeAdapter {
    pub fn new() -> Self {
        #[cfg(target_os = "windows")]
        let backend_label = "Win32 SetThreadExecutionState";
        #[cfg(target_os = "linux")]
        let backend_label = "Freedesktop D-Bus ScreenSaver";
        #[cfg(not(any(target_os = "windows", target_os = "linux")))]
        let backend_label = "OS KeepAwake";

        Self {
            handle: None,
            backend_label,
        }
    }
}

impl Default for KeepAwakeAdapter {
    fn default() -> Self {
        Self::new()
    }
}

impl SleepInhibitor for KeepAwakeAdapter {
    fn backend_name(&self) -> &str {
        self.backend_label
    }

    fn set_inhibited(&mut self, active: bool) -> DomainResult<()> {
        if !active {
            // Dropping the RAII handle releases the OS wake lock immediately.
            self.handle = None;
            return Ok(());
        }

        if self.handle.is_some() {
            return Ok(());
        }

        let guard = Builder::default()
            .display(true)
            .idle(true)
            .sleep(true)
            .app_name("Teams-FatRAT")
            .reason("Preventing screen lock and idle status while FatRAT is active")
            .create()
            .map_err(|err| DomainError::ActuatorFailure {
                backend: self.backend_label.to_string(),
                message: err.to_string(),
            })?;

        self.handle = Some(guard);
        Ok(())
    }

    fn is_inhibited(&self) -> bool {
        self.handle.is_some()
    }
}
