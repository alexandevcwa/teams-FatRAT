use std::sync::RwLock;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::domain::config::AppConfig;
use crate::domain::ports::MouseDelta;
use crate::domain::rat::RatActivity;

/// Live kinematics snapshot published by the overlay loop for `status` and `SyncWithRatStrategy`.
#[derive(Debug, Clone, Copy)]
pub struct RatTelemetry {
    pub position: (i32, i32),
    pub velocity: (f32, f32),
    pub activity: RatActivity,
}

impl Default for RatTelemetry {
    fn default() -> Self {
        Self {
            position: (0, 0),
            velocity: (0.0, 0.0),
            activity: RatActivity::Walking,
        }
    }
}

/// Thread-safe telemetry hub shared between the worker loop, overlay loop, and REPL.
#[derive(Default)]
pub struct SharedTelemetry {
    rat: RwLock<RatTelemetry>,
    mouse_moves: AtomicU64,
    last_delta: RwLock<Option<MouseDelta>>,
    last_error: RwLock<Option<String>>,
}

impl SharedTelemetry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn update_rat(&self, snapshot: RatTelemetry) {
        if let Ok(mut guard) = self.rat.write() {
            *guard = snapshot;
        }
    }

    pub fn rat_snapshot(&self) -> RatTelemetry {
        self.rat.read().map(|g| *g).unwrap_or_default()
    }

    pub fn record_mouse_move(&self, delta: MouseDelta) {
        self.mouse_moves.fetch_add(1, Ordering::Relaxed);
        if let Ok(mut guard) = self.last_delta.write() {
            *guard = Some(delta);
        }
    }

    pub fn record_error(&self, err: String) {
        if let Ok(mut guard) = self.last_error.write() {
            *guard = Some(err);
        }
    }

    pub fn mouse_moves_count(&self) -> u64 {
        self.mouse_moves.load(Ordering::Relaxed)
    }

    pub fn last_delta(&self) -> Option<MouseDelta> {
        self.last_delta.read().ok().and_then(|g| *g)
    }

    pub fn last_error(&self) -> Option<String> {
        self.last_error.read().ok().and_then(|g| g.clone())
    }
}

/// Complete diagnostic report returned to the Metasploit-style `status` command.
#[derive(Debug, Clone)]
pub struct SessionSnapshot {
    pub is_running: bool,
    pub uptime_secs: u64,
    pub mouse_moves_count: u64,
    pub last_delta: Option<MouseDelta>,
    pub last_error: Option<String>,
    pub mouse_backend: String,
    pub sleep_backend: String,
    pub sleep_inhibited: bool,
    pub overlay_backend: String,
    pub rat: RatTelemetry,
    pub config: AppConfig,
}
