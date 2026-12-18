use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, RwLock};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use crate::application::metrics::{SessionSnapshot, SharedTelemetry};
use crate::domain::config::{AppConfig, StrategyKind};
use crate::domain::errors::DomainResult;
use crate::domain::ports::{
    MouseActuator, MovementContext, OverlayCommand, OverlayController, SleepInhibitor,
};
use crate::domain::rat::RatActivity;
use crate::domain::strategies::build_strategy;

/// Coordinates the keep-awake background timer, OS sleep lock, and desktop rat overlay.
/// Depends exclusively on domain ports (Dependency Inversion Principle).
pub struct SessionOrchestrator {
    config: RwLock<AppConfig>,
    mouse: Arc<dyn MouseActuator>,
    sleep: Mutex<Box<dyn SleepInhibitor>>,
    overlay: Arc<dyn OverlayController>,
    telemetry: Arc<SharedTelemetry>,
    running: AtomicBool,
    shutdown: AtomicBool,
    started_at: Mutex<Option<Instant>>,
    wake_signal: (Mutex<u64>, Condvar),
}

impl SessionOrchestrator {
    pub fn new(
        initial_config: AppConfig,
        mouse: Arc<dyn MouseActuator>,
        sleep: Box<dyn SleepInhibitor>,
        overlay: Arc<dyn OverlayController>,
        telemetry: Arc<SharedTelemetry>,
    ) -> Arc<Self> {
        let orchestrator = Arc::new(Self {
            config: RwLock::new(initial_config),
            mouse,
            sleep: Mutex::new(sleep),
            overlay,
            telemetry,
            running: AtomicBool::new(false),
            shutdown: AtomicBool::new(false),
            started_at: Mutex::new(None),
            wake_signal: (Mutex::new(0), Condvar::new()),
        });

        Self::spawn_worker(Arc::clone(&orchestrator));
        orchestrator
    }

    /// Spawns the background movement scheduler thread.
    fn spawn_worker(this: Arc<Self>) -> JoinHandle<()> {
        thread::Builder::new()
            .name("fatrat-keepawake".to_string())
            .spawn(move || this.worker_loop())
            .expect("failed to spawn fatrat-keepawake worker thread")
    }

    fn notify_worker(&self) {
        let (lock, cvar) = &self.wake_signal;
        if let Ok(mut epoch) = lock.lock() {
            *epoch = epoch.wrapping_add(1);
            cvar.notify_all();
        }
    }

    fn worker_loop(&self) {
        let mut active_kind: Option<StrategyKind> = None;
        let mut strategy = build_strategy(StrategyKind::default());
        let mut tick_index: u64 = 0;

        loop {
            if self.shutdown.load(Ordering::Acquire) {
                break;
            }

            if !self.running.load(Ordering::Acquire) {
                let (lock, cvar) = &self.wake_signal;
                if let Ok(guard) = lock.lock() {
                    let _ = cvar.wait_timeout(guard, Duration::from_millis(500));
                }
                continue;
            }

            let cfg = self.config_snapshot();
            if active_kind != Some(cfg.strategy) {
                strategy = build_strategy(cfg.strategy);
                active_kind = Some(cfg.strategy);
            }

            let rat = self.telemetry.rat_snapshot();
            let ctx = MovementContext {
                tick_index,
                amplitude_px: cfg.jiggle_pixels,
                rat_velocity: rat.velocity,
                rat_is_walking: rat.activity == RatActivity::Walking,
            };
            tick_index = tick_index.wrapping_add(1);

            if let Some(delta) = strategy.compute_delta(&ctx) {
                match self.mouse.move_relative(delta) {
                    Ok(()) => self.telemetry.record_mouse_move(delta),
                    Err(err) => self.telemetry.record_error(err.to_string()),
                }
            }

            let wait_dur = Duration::from_secs(cfg.interval_secs.max(1));
            let (lock, cvar) = &self.wake_signal;
            if let Ok(guard) = lock.lock() {
                let start_epoch = *guard;
                let _ = cvar.wait_timeout_while(guard, wait_dur, |epoch| {
                    *epoch == start_epoch
                        && self.running.load(Ordering::Acquire)
                        && !self.shutdown.load(Ordering::Acquire)
                });
            }
        }
    }

    /// Starts the FatRAT payload (`run` / `exploit`).
    pub fn start(&self) -> DomainResult<()> {
        let cfg = self.config_snapshot();

        if let Ok(mut sleep) = self.sleep.lock() {
            let _ = sleep.set_inhibited(cfg.inhibit_sleep);
        }

        let _ = self.overlay.dispatch(OverlayCommand::SyncConfig {
            scale: cfg.pixel_scale,
            speed: cfg.rat_speed,
        });

        if cfg.show_overlay {
            self.overlay.dispatch(OverlayCommand::Show)?;
        } else {
            let _ = self.overlay.dispatch(OverlayCommand::Hide);
        }

        if !self.running.swap(true, Ordering::AcqRel)
            && let Ok(mut started) = self.started_at.lock()
        {
            *started = Some(Instant::now());
        }
        self.notify_worker();
        Ok(())
    }

    /// Stops the FatRAT payload without exiting the interactive console (`stop`).
    pub fn stop(&self) -> DomainResult<()> {
        self.running.store(false, Ordering::Release);
        if let Ok(mut started) = self.started_at.lock() {
            *started = None;
        }
        if let Ok(mut sleep) = self.sleep.lock() {
            let _ = sleep.set_inhibited(false);
        }
        let _ = self.overlay.dispatch(OverlayCommand::Hide);
        self.notify_worker();
        Ok(())
    }

    /// Updates a live configuration key (`set <KEY> <VALUE>`) and applies side effects immediately.
    pub fn set_option(&self, key: &str, value: &str) -> DomainResult<String> {
        let (msg, updated_cfg) = {
            let mut guard = self.config.write().expect("config RwLock poisoned");
            let msg = guard.set_by_key(key, value)?;
            (msg, guard.clone())
        };

        let _ = self.overlay.dispatch(OverlayCommand::SyncConfig {
            scale: updated_cfg.pixel_scale,
            speed: updated_cfg.rat_speed,
        });

        if self.is_running() {
            if let Ok(mut sleep) = self.sleep.lock() {
                let _ = sleep.set_inhibited(updated_cfg.inhibit_sleep);
            }
            if updated_cfg.show_overlay {
                let _ = self.overlay.dispatch(OverlayCommand::Show);
            } else {
                let _ = self.overlay.dispatch(OverlayCommand::Hide);
            }
            self.notify_worker();
        }

        Ok(msg)
    }

    /// Cleanly terminates all subsystems and breaks the main-thread GUI event loop.
    pub fn shutdown(&self) {
        let _ = self.stop();
        self.shutdown.store(true, Ordering::Release);
        let _ = self.overlay.dispatch(OverlayCommand::Shutdown);
        self.notify_worker();
    }

    pub fn is_running(&self) -> bool {
        self.running.load(Ordering::Acquire)
    }

    pub fn telemetry(&self) -> Arc<SharedTelemetry> {
        Arc::clone(&self.telemetry)
    }

    pub fn config_snapshot(&self) -> AppConfig {
        self.config.read().expect("config RwLock poisoned").clone()
    }

    pub fn status_snapshot(&self) -> SessionSnapshot {
        let is_running = self.is_running();
        let uptime_secs = self
            .started_at
            .lock()
            .ok()
            .and_then(|opt| opt.map(|t| t.elapsed().as_secs()))
            .unwrap_or(0);

        let (sleep_backend, sleep_inhibited) = self
            .sleep
            .lock()
            .map(|s| (s.backend_name().to_string(), s.is_inhibited()))
            .unwrap_or_else(|_| ("unknown".to_string(), false));

        SessionSnapshot {
            is_running,
            uptime_secs,
            mouse_moves_count: self.telemetry.mouse_moves_count(),
            last_delta: self.telemetry.last_delta(),
            last_error: self.telemetry.last_error(),
            mouse_backend: self.mouse.backend_name().to_string(),
            sleep_backend,
            sleep_inhibited,
            overlay_backend: self.overlay.backend_name().to_string(),
            rat: self.telemetry.rat_snapshot(),
            config: self.config_snapshot(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::ports::MouseDelta;

    struct MockMouse {
        moves: Mutex<Vec<MouseDelta>>,
    }

    impl MouseActuator for MockMouse {
        fn backend_name(&self) -> &str {
            "mock-mouse"
        }
        fn move_relative(&self, delta: MouseDelta) -> DomainResult<()> {
            self.moves.lock().unwrap().push(delta);
            Ok(())
        }
    }

    struct MockSleep {
        active: bool,
    }

    impl SleepInhibitor for MockSleep {
        fn backend_name(&self) -> &str {
            "mock-sleep"
        }
        fn set_inhibited(&mut self, active: bool) -> DomainResult<()> {
            self.active = active;
            Ok(())
        }
        fn is_inhibited(&self) -> bool {
            self.active
        }
    }

    struct MockOverlay {
        cmds: Mutex<Vec<OverlayCommand>>,
    }

    impl OverlayController for MockOverlay {
        fn backend_name(&self) -> &str {
            "mock-overlay"
        }
        fn dispatch(&self, cmd: OverlayCommand) -> DomainResult<()> {
            self.cmds.lock().unwrap().push(cmd);
            Ok(())
        }
    }

    #[test]
    fn orchestrator_lifecycle_start_set_stop_shutdown() {
        let mouse = Arc::new(MockMouse {
            moves: Mutex::new(Vec::new()),
        });
        let sleep = Box::new(MockSleep { active: false });
        let overlay = Arc::new(MockOverlay {
            cmds: Mutex::new(Vec::new()),
        });
        let telemetry = Arc::new(SharedTelemetry::new());

        let cfg = AppConfig {
            interval_secs: 1,
            ..AppConfig::default()
        };

        let orch = SessionOrchestrator::new(
            cfg,
            mouse.clone(),
            sleep,
            overlay.clone(),
            telemetry,
        );

        orch.start().unwrap();
        thread::sleep(Duration::from_millis(80));
        let snap = orch.status_snapshot();
        assert!(snap.is_running);
        assert!(snap.sleep_inhibited);
        assert!(snap.mouse_moves_count >= 1);

        orch.set_option("OVERLAY", "false").unwrap();
        orch.stop().unwrap();
        let snap2 = orch.status_snapshot();
        assert!(!snap2.is_running);
        assert!(!snap2.sleep_inhibited);

        orch.shutdown();
        let cmds = overlay.cmds.lock().unwrap();
        assert!(cmds.contains(&OverlayCommand::Show));
        assert!(cmds.contains(&OverlayCommand::Hide));
        assert!(cmds.contains(&OverlayCommand::Shutdown));
    }
}
