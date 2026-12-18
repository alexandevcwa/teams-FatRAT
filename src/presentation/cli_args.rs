use clap::Parser;

use crate::domain::config::{AppConfig, StrategyKind};
use crate::domain::errors::DomainResult;
use std::str::FromStr;

/// Teams-FatRAT: Keep-awake mouse mover & Pixel-Art Fat Rat desktop overlay.
#[derive(Debug, Parser)]
#[command(
    name = "teams-fatrat",
    version,
    about = "Metasploit-styled keep-awake CLI & Pixel-Art Fat Rat desktop pet (Windows & Linux)"
)]
pub struct CliArgs {
    /// Immediately deploy the FatRAT payload on startup (equivalent to running 'exploit').
    #[arg(short = 'r', long = "run")]
    pub run_immediately: bool,

    /// Disable the interactive 'fatrat6 >' console (useful with --run for scripts/headless mode).
    #[arg(long = "no-shell")]
    pub no_shell: bool,

    /// Mouse movement strategy: jiggle, sync, or random.
    #[arg(short = 's', long = "strategy", default_value = "jiggle")]
    pub strategy: String,

    /// Interval in seconds between mouse movements (1..=3600).
    #[arg(short = 'i', long = "interval", default_value_t = 15)]
    pub interval: u64,

    /// Cursor movement amplitude in pixels (1..=64).
    #[arg(short = 'p', long = "pixels", default_value_t = 3)]
    pub pixels: i32,

    /// Fat rat walking speed across the screen in pixels/sec (20..=800).
    #[arg(long = "speed", default_value_t = 110.0)]
    pub speed: f32,

    /// Pixel-art integer scale factor (2..=10).
    #[arg(long = "scale", default_value_t = 4)]
    pub scale: u32,

    /// Disable the desktop pixel-art fat rat overlay (mouse + keepawake only).
    #[arg(long = "no-overlay")]
    pub no_overlay: bool,

    /// Disable OS power/display sleep inhibition lock.
    #[arg(long = "no-inhibit")]
    pub no_inhibit: bool,
}

impl CliArgs {
    pub fn into_app_config(&self) -> DomainResult<AppConfig> {
        let mut cfg = AppConfig {
            strategy: StrategyKind::from_str(&self.strategy)?,
            ..AppConfig::default()
        };
        cfg.set_by_key("INTERVAL", &self.interval.to_string())?;
        cfg.set_by_key("PIXELS", &self.pixels.to_string())?;
        cfg.set_by_key("SPEED", &self.speed.to_string())?;
        cfg.set_by_key("SCALE", &self.scale.to_string())?;
        cfg.show_overlay = !self.no_overlay;
        cfg.inhibit_sleep = !self.no_inhibit;
        Ok(cfg)
    }
}
