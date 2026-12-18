use std::fmt;
use std::str::FromStr;

use crate::domain::errors::{DomainError, DomainResult};

/// Available mouse movement strategies (Strategy Pattern).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StrategyKind {
    /// Zero-drift alternating micro-jiggle (+px / -px).
    #[default]
    Jiggle,
    /// Small cursor nudges synchronized with the fat rat's footsteps.
    Sync,
    /// Smooth pseudo-random cursor wander deltas.
    Random,
}

impl StrategyKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Jiggle => "jiggle",
            Self::Sync => "sync",
            Self::Random => "random",
        }
    }
}

impl fmt::Display for StrategyKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for StrategyKind {
    type Err = DomainError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().to_ascii_lowercase().as_str() {
            "jiggle" | "micro" | "micro-jiggle" => Ok(Self::Jiggle),
            "sync" | "rat" | "follow" => Ok(Self::Sync),
            "random" | "rand" | "wander" => Ok(Self::Random),
            other => Err(DomainError::InvalidOption {
                option: "STRATEGY".to_string(),
                reason: format!("unsupported value '{other}' (expected: jiggle, sync, random)"),
            }),
        }
    }
}

/// Runtime-configurable options following Metasploit's `show options` / `set` model.
#[derive(Debug, Clone, PartialEq)]
pub struct AppConfig {
    /// Mouse movement strategy.
    pub strategy: StrategyKind,
    /// Seconds between mouse movement injections (1..=3600).
    pub interval_secs: u64,
    /// Pixel movement amplitude for mouse strategies (1..=64).
    pub jiggle_pixels: i32,
    /// Fat rat movement speed across the screen in logical pixels/sec (20.0..=800.0).
    pub rat_speed: f32,
    /// Integer nearest-neighbor pixel-art scale factor (2..=10).
    pub pixel_scale: u32,
    /// Acquire OS display/system sleep inhibition lock while running.
    pub inhibit_sleep: bool,
    /// Show the transparent desktop pixel-art fat rat overlay while running.
    pub show_overlay: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            strategy: StrategyKind::Jiggle,
            interval_secs: 15,
            jiggle_pixels: 3,
            rat_speed: 110.0,
            pixel_scale: 4,
            inhibit_sleep: true,
            show_overlay: true,
        }
    }
}

impl AppConfig {
    /// Dynamically updates an option by its case-insensitive Metasploit name.
    pub fn set_by_key(&mut self, key: &str, raw_value: &str) -> DomainResult<String> {
        let normalized = key.trim().to_ascii_uppercase();
        let val = raw_value.trim();

        match normalized.as_str() {
            "STRATEGY" => {
                self.strategy = StrategyKind::from_str(val)?;
                Ok(format!("STRATEGY => {}", self.strategy))
            }
            "INTERVAL" => {
                let secs: u64 = val.parse().map_err(|_| DomainError::InvalidOption {
                    option: "INTERVAL".to_string(),
                    reason: "must be an integer between 1 and 3600 seconds".to_string(),
                })?;
                if !(1..=3600).contains(&secs) {
                    return Err(DomainError::InvalidOption {
                        option: "INTERVAL".to_string(),
                        reason: "must be between 1 and 3600 seconds".to_string(),
                    });
                }
                self.interval_secs = secs;
                Ok(format!("INTERVAL => {}s", self.interval_secs))
            }
            "PIXELS" | "AMPLITUDE" => {
                let px: i32 = val.parse().map_err(|_| DomainError::InvalidOption {
                    option: "PIXELS".to_string(),
                    reason: "must be an integer between 1 and 64".to_string(),
                })?;
                if !(1..=64).contains(&px) {
                    return Err(DomainError::InvalidOption {
                        option: "PIXELS".to_string(),
                        reason: "must be between 1 and 64".to_string(),
                    });
                }
                self.jiggle_pixels = px;
                Ok(format!("PIXELS => {}px", self.jiggle_pixels))
            }
            "SPEED" => {
                let speed: f32 = val.parse().map_err(|_| DomainError::InvalidOption {
                    option: "SPEED".to_string(),
                    reason: "must be a number between 20 and 800".to_string(),
                })?;
                if !(20.0..=800.0).contains(&speed) {
                    return Err(DomainError::InvalidOption {
                        option: "SPEED".to_string(),
                        reason: "must be between 20 and 800 px/s".to_string(),
                    });
                }
                self.rat_speed = speed;
                Ok(format!("SPEED => {:.1}", self.rat_speed))
            }
            "SCALE" => {
                let scale: u32 = val.parse().map_err(|_| DomainError::InvalidOption {
                    option: "SCALE".to_string(),
                    reason: "must be an integer between 2 and 10".to_string(),
                })?;
                if !(2..=10).contains(&scale) {
                    return Err(DomainError::InvalidOption {
                        option: "SCALE".to_string(),
                        reason: "must be between 2 and 10".to_string(),
                    });
                }
                self.pixel_scale = scale;
                Ok(format!("SCALE => {}x", self.pixel_scale))
            }
            "INHIBIT_SLEEP" => {
                self.inhibit_sleep = parse_bool("INHIBIT_SLEEP", val)?;
                Ok(format!("INHIBIT_SLEEP => {}", self.inhibit_sleep))
            }
            "OVERLAY" => {
                self.show_overlay = parse_bool("OVERLAY", val)?;
                Ok(format!("OVERLAY => {}", self.show_overlay))
            }
            other => Err(DomainError::UnknownOption(other.to_string())),
        }
    }
}

fn parse_bool(option: &str, raw: &str) -> DomainResult<bool> {
    match raw.to_ascii_lowercase().as_str() {
        "true" | "1" | "yes" | "on" => Ok(true),
        "false" | "0" | "no" | "off" => Ok(false),
        _ => Err(DomainError::InvalidOption {
            option: option.to_string(),
            reason: format!("expected boolean (true/false), got '{raw}'"),
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn updates_options_with_validation() {
        let mut cfg = AppConfig::default();
        assert!(cfg.set_by_key("strategy", "sync").is_ok());
        assert_eq!(cfg.strategy, StrategyKind::Sync);

        assert!(cfg.set_by_key("INTERVAL", "30").is_ok());
        assert_eq!(cfg.interval_secs, 30);

        assert!(cfg.set_by_key("SCALE", "6").is_ok());
        assert_eq!(cfg.pixel_scale, 6);

        assert!(cfg.set_by_key("INHIBIT_SLEEP", "off").is_ok());
        assert!(!cfg.inhibit_sleep);

        assert!(cfg.set_by_key("INTERVAL", "0").is_err());
        assert!(cfg.set_by_key("UNKNOWN_KEY", "123").is_err());
    }
}
