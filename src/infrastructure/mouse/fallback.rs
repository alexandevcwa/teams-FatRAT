use std::sync::Mutex;

use crate::domain::errors::{DomainError, DomainResult};
use crate::domain::ports::{MouseActuator, MouseDelta};

/// Chain of Responsibility Pattern: tries each `MouseActuator` in priority order
/// and sticks with the highest-priority operational backend.
pub struct FallbackMouseActuator {
    candidates: Vec<Box<dyn MouseActuator>>,
    active_index: Mutex<usize>,
    summary_label: String,
}

impl FallbackMouseActuator {
    pub fn new(candidates: Vec<Box<dyn MouseActuator>>) -> Self {
        let summary_label = candidates
            .first()
            .map(|c| c.backend_name().to_string())
            .unwrap_or_else(|| "none".to_string());

        Self {
            candidates,
            active_index: Mutex::new(0),
            summary_label,
        }
    }
}

impl MouseActuator for FallbackMouseActuator {
    fn backend_name(&self) -> &str {
        if let Ok(idx) = self.active_index.lock()
            && let Some(active) = self.candidates.get(*idx)
        {
            return active.backend_name();
        }
        &self.summary_label
    }

    fn move_relative(&self, delta: MouseDelta) -> DomainResult<()> {
        if self.candidates.is_empty() {
            return Err(DomainError::NoBackendAvailable {
                capability: "mouse movement",
            });
        }

        let start_idx = self.active_index.lock().map(|g| *g).unwrap_or(0);
        let mut last_err = None;

        for offset in 0..self.candidates.len() {
            let idx = (start_idx + offset) % self.candidates.len();
            match self.candidates[idx].move_relative(delta) {
                Ok(()) => {
                    if let Ok(mut guard) = self.active_index.lock() {
                        *guard = idx;
                    }
                    return Ok(());
                }
                Err(err) => {
                    last_err = Some(err);
                }
            }
        }

        Err(last_err.unwrap_or(DomainError::NoBackendAvailable {
            capability: "mouse movement",
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    struct FailingMouse;
    impl MouseActuator for FailingMouse {
        fn backend_name(&self) -> &str {
            "failing-backend"
        }
        fn move_relative(&self, _delta: MouseDelta) -> DomainResult<()> {
            Err(DomainError::ActuatorFailure {
                backend: "failing-backend".to_string(),
                message: "permission denied".to_string(),
            })
        }
    }

    struct WorkingMouse {
        calls: AtomicUsize,
    }
    impl MouseActuator for WorkingMouse {
        fn backend_name(&self) -> &str {
            "working-backend"
        }
        fn move_relative(&self, _delta: MouseDelta) -> DomainResult<()> {
            self.calls.fetch_add(1, Ordering::Relaxed);
            Ok(())
        }
    }

    #[test]
    fn falls_back_to_second_actuator_when_first_fails() {
        let chain = FallbackMouseActuator::new(vec![
            Box::new(FailingMouse),
            Box::new(WorkingMouse {
                calls: AtomicUsize::new(0),
            }),
        ]);

        assert!(chain.move_relative(MouseDelta::new(2, 2)).is_ok());
        assert_eq!(chain.backend_name(), "working-backend");
    }
}
