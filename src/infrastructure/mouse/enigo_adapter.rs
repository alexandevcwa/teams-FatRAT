use std::sync::Mutex;

use enigo::{Coordinate, Enigo, Mouse, Settings};

use crate::domain::errors::{DomainError, DomainResult};
use crate::domain::ports::{MouseActuator, MouseDelta};

/// Cross-platform `enigo` mouse adapter (Win32 `SendInput` on Windows, X11/XTest on Linux).
/// Lazily initializes the OS input handle on first movement to stay thread-safe.
pub struct EnigoMouseAdapter {
    inner: Mutex<Option<Enigo>>,
    label: &'static str,
}

impl EnigoMouseAdapter {
    pub fn new() -> Self {
        #[cfg(target_os = "windows")]
        let label = "Win32 SendInput";
        #[cfg(target_os = "linux")]
        let label = "Linux X11/Enigo";
        #[cfg(not(any(target_os = "windows", target_os = "linux")))]
        let label = "Enigo OS Input";

        Self {
            inner: Mutex::new(None),
            label,
        }
    }
}

impl Default for EnigoMouseAdapter {
    fn default() -> Self {
        Self::new()
    }
}

impl MouseActuator for EnigoMouseAdapter {
    fn backend_name(&self) -> &str {
        self.label
    }

    fn move_relative(&self, delta: MouseDelta) -> DomainResult<()> {
        if delta.is_zero() {
            return Ok(());
        }

        let mut guard = self
            .inner
            .lock()
            .map_err(|_| DomainError::ActuatorFailure {
                backend: self.label.to_string(),
                message: "mutex poisoned".to_string(),
            })?;

        if guard.is_none() {
            let instance =
                Enigo::new(&Settings::default()).map_err(|err| DomainError::ActuatorFailure {
                    backend: self.label.to_string(),
                    message: err.to_string(),
                })?;
            *guard = Some(instance);
        }

        if let Some(enigo) = guard.as_mut() {
            enigo
                .move_mouse(delta.dx, delta.dy, Coordinate::Rel)
                .map_err(|err| DomainError::ActuatorFailure {
                    backend: self.label.to_string(),
                    message: err.to_string(),
                })?;
        }

        Ok(())
    }
}
