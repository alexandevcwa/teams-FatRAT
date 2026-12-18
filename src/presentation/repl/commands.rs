use std::sync::Arc;

use owo_colors::OwoColorize;

use crate::application::SessionOrchestrator;
use crate::presentation::banner::BannerRenderer;

/// Outcome of executing an interactive console command.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommandOutcome {
    Continue,
    Exit,
}

/// Command Pattern interface for every `fatrat6 >` console command (SRP & OCP).
pub trait CliCommand: Send + Sync {
    fn name(&self) -> &'static str;
    fn aliases(&self) -> &'static [&'static str] {
        &[]
    }
    fn usage(&self) -> &'static str;
    fn description(&self) -> &'static str;
    fn execute(&self, args: &[&str], orch: &Arc<SessionOrchestrator>) -> CommandOutcome;
}

/// Registry holding all available Metasploit-style commands.
pub struct CommandRegistry {
    commands: Vec<Box<dyn CliCommand>>,
}

impl CommandRegistry {
    pub fn with_defaults() -> Self {
        let commands: Vec<Box<dyn CliCommand>> = vec![
            Box::new(ExploitCommand),
            Box::new(StopCommand),
            Box::new(ShowCommand),
            Box::new(SetCommand),
            Box::new(StatusCommand),
            Box::new(BannerCommand),
            Box::new(ClearCommand),
            Box::new(ExitCommand),
        ];
        Self { commands }
    }

    pub fn command_names(&self) -> Vec<&'static str> {
        let mut names = vec!["help", "?"];
        for cmd in &self.commands {
            names.push(cmd.name());
            names.extend_from_slice(cmd.aliases());
        }
        names
    }

    pub fn dispatch(&self, line: &str, orch: &Arc<SessionOrchestrator>) -> CommandOutcome {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            return CommandOutcome::Continue;
        }

        let tokens: Vec<&str> = trimmed.split_whitespace().collect();
        let verb = tokens[0].to_ascii_lowercase();
        let args = &tokens[1..];

        if verb == "help" || verb == "?" {
            self.print_help();
            return CommandOutcome::Continue;
        }

        for cmd in &self.commands {
            if cmd.name() == verb || cmd.aliases().contains(&verb.as_str()) {
                return cmd.execute(args, orch);
            }
        }

        println!(
            "{} Unknown command: '{}'. Type '{}' to list available commands.",
            "[-]".bright_red().bold(),
            verb,
            "help".bright_yellow()
        );
        CommandOutcome::Continue
    }

    fn print_help(&self) {
        println!("\n{}", "Core Commands".bright_white().bold().underline());
        println!("=============\n");
        println!("    {:<24} {}", "Command".bold(), "Description".bold());
        println!("    {:<24} -----------", "-------");
        println!("    {:<24} Display this help menu", "help / ?");
        for cmd in &self.commands {
            println!("    {:<24} {}", cmd.usage(), cmd.description());
        }
        println!();
    }
}

struct ExploitCommand;
impl CliCommand for ExploitCommand {
    fn name(&self) -> &'static str {
        "exploit"
    }
    fn aliases(&self) -> &'static [&'static str] {
        &["run", "start"]
    }
    fn usage(&self) -> &'static str {
        "exploit / run"
    }
    fn description(&self) -> &'static str {
        "Deploy the pixel-art FatRAT overlay and start mouse keep-awake"
    }
    fn execute(&self, _args: &[&str], orch: &Arc<SessionOrchestrator>) -> CommandOutcome {
        let already = orch.is_running();
        match orch.start() {
            Ok(()) => {
                let snap = orch.status_snapshot();
                if already {
                    println!(
                        "{} FatRAT payload is already active (strategy: {}, interval: {}s).",
                        "[*]".bright_blue().bold(),
                        snap.config.strategy,
                        snap.config.interval_secs
                    );
                } else {
                    println!(
                        "{} Started keep-awake handler via [{}]",
                        "[*]".bright_blue().bold(),
                        snap.mouse_backend.bright_cyan()
                    );
                    if snap.config.show_overlay {
                        println!(
                            "{} Deploying pixel-art FatRAT onto desktop via [{}] (scale: {}x, speed: {:.0} px/s)...",
                            "[+]".bright_green().bold(),
                            snap.overlay_backend.bright_cyan(),
                            snap.config.pixel_scale,
                            snap.config.rat_speed
                        );
                    }
                    if snap.sleep_inhibited {
                        println!(
                            "{} OS display/sleep lock acquired via [{}]",
                            "[+]".bright_green().bold(),
                            snap.sleep_backend.bright_cyan()
                        );
                    }
                }
            }
            Err(err) => {
                println!(
                    "{} Failed to start payload: {err}",
                    "[-]".bright_red().bold()
                );
            }
        }
        CommandOutcome::Continue
    }
}

struct StopCommand;
impl CliCommand for StopCommand {
    fn name(&self) -> &'static str {
        "stop"
    }
    fn aliases(&self) -> &'static [&'static str] {
        &["kill", "pause"]
    }
    fn usage(&self) -> &'static str {
        "stop / kill"
    }
    fn description(&self) -> &'static str {
        "Recall the FatRAT overlay and release OS keep-awake locks"
    }
    fn execute(&self, _args: &[&str], orch: &Arc<SessionOrchestrator>) -> CommandOutcome {
        if !orch.is_running() {
            println!(
                "{} No active FatRAT session is running.",
                "[!]".bright_yellow().bold()
            );
            return CommandOutcome::Continue;
        }
        match orch.stop() {
            Ok(()) => println!(
                "{} FatRAT session stopped and OS sleep lock released.",
                "[*]".bright_blue().bold()
            ),
            Err(err) => println!(
                "{} Error stopping session: {err}",
                "[-]".bright_red().bold()
            ),
        }
        CommandOutcome::Continue
    }
}

struct ShowCommand;
impl CliCommand for ShowCommand {
    fn name(&self) -> &'static str {
        "show"
    }
    fn aliases(&self) -> &'static [&'static str] {
        &["options"]
    }
    fn usage(&self) -> &'static str {
        "show options"
    }
    fn description(&self) -> &'static str {
        "Display configurable payload options (Metasploit table)"
    }
    fn execute(&self, args: &[&str], orch: &Arc<SessionOrchestrator>) -> CommandOutcome {
        let sub = args
            .first()
            .copied()
            .unwrap_or("options")
            .to_ascii_lowercase();
        if sub == "strategies" {
            println!("\nPayload Movement Strategies");
            println!("===========================\n");
            println!("  jiggle   Zero-drift alternating micro-movement (+px / -px)");
            println!("  sync     Subtle cursor nudges synchronized with the walking FatRAT");
            println!("  random   Bounded organic pseudo-random cursor deltas\n");
            return CommandOutcome::Continue;
        }

        let cfg = orch.config_snapshot();
        println!(
            "\nModule options ({}):\n",
            "payload/desktop/pixel_fatrat".bright_red().bold()
        );
        println!(
            "   {:<15} {:<17} {:<10} {}",
            "Name".bold(),
            "Current Setting".bold(),
            "Required".bold(),
            "Description".bold()
        );
        println!(
            "   {:<15} {:<17} {:<10} -----------",
            "----", "---------------", "--------"
        );
        println!(
            "   {:<15} {:<17} {:<10} Mouse strategy (jiggle, sync, random)",
            "STRATEGY",
            cfg.strategy.to_string(),
            "yes"
        );
        println!(
            "   {:<15} {:<17} {:<10} Seconds between mouse movements (1..3600)",
            "INTERVAL", cfg.interval_secs, "yes"
        );
        println!(
            "   {:<15} {:<17} {:<10} Cursor delta amplitude in pixels (1..64)",
            "PIXELS", cfg.jiggle_pixels, "yes"
        );
        println!(
            "   {:<15} {:<17} {:<10} FatRAT desktop walking speed in px/s (20..800)",
            "SPEED",
            format!("{:.0}", cfg.rat_speed),
            "yes"
        );
        println!(
            "   {:<15} {:<17} {:<10} Pixel-art integer scale factor (2..10)",
            "SCALE", cfg.pixel_scale, "yes"
        );
        println!(
            "   {:<15} {:<17} {:<10} Acquire OS display/sleep wake lock (true/false)",
            "INHIBIT_SLEEP", cfg.inhibit_sleep, "no"
        );
        println!(
            "   {:<15} {:<17} {:<10} Show click-through pixel-art FatRAT on screen",
            "OVERLAY", cfg.show_overlay, "no"
        );
        println!();
        CommandOutcome::Continue
    }
}

struct SetCommand;
impl CliCommand for SetCommand {
    fn name(&self) -> &'static str {
        "set"
    }
    fn usage(&self) -> &'static str {
        "set <OPTION> <VALUE>"
    }
    fn description(&self) -> &'static str {
        "Update a payload option dynamically (e.g. 'set STRATEGY sync')"
    }
    fn execute(&self, args: &[&str], orch: &Arc<SessionOrchestrator>) -> CommandOutcome {
        if args.len() < 2 {
            println!(
                "{} Usage: set <OPTION> <VALUE> (e.g. {})",
                "[!]".bright_yellow().bold(),
                "set INTERVAL 10".bright_white()
            );
            return CommandOutcome::Continue;
        }
        match orch.set_option(args[0], args[1]) {
            Ok(msg) => println!("{} {}", "[+]".bright_green().bold(), msg),
            Err(err) => println!("{} {}", "[-]".bright_red().bold(), err),
        }
        CommandOutcome::Continue
    }
}

struct StatusCommand;
impl CliCommand for StatusCommand {
    fn name(&self) -> &'static str {
        "status"
    }
    fn aliases(&self) -> &'static [&'static str] {
        &["jobs", "info"]
    }
    fn usage(&self) -> &'static str {
        "status / jobs"
    }
    fn description(&self) -> &'static str {
        "Show live runtime metrics, active backends, and FatRAT telemetry"
    }
    fn execute(&self, _args: &[&str], orch: &Arc<SessionOrchestrator>) -> CommandOutcome {
        let snap = orch.status_snapshot();
        let state_badge = if snap.is_running {
            "ACTIVE (RUNNING)".bright_green().bold().to_string()
        } else {
            "IDLE (STOPPED)".bright_yellow().bold().to_string()
        };

        println!(
            "\n{}",
            "FatRAT Runtime Telemetry".bright_white().bold().underline()
        );
        println!("  Session State   : {state_badge}");
        println!("  Uptime          : {}s", snap.uptime_secs);
        println!("  Mouse Backend   : {}", snap.mouse_backend.bright_cyan());
        println!("  Overlay Backend : {}", snap.overlay_backend.bright_cyan());
        println!(
            "  Sleep Lock      : {} ({})",
            if snap.sleep_inhibited {
                "LOCKED"
            } else {
                "RELEASED"
            },
            snap.sleep_backend
        );
        println!(
            "  Active Strategy : {} (every {}s, {}px)",
            snap.config.strategy, snap.config.interval_secs, snap.config.jiggle_pixels
        );
        println!("  Moves Injected  : {}", snap.mouse_moves_count);
        if let Some(d) = snap.last_delta {
            println!("  Last Delta      : ({:+}, {:+}) px", d.dx, d.dy);
        }
        if snap.is_running && snap.config.show_overlay {
            println!(
                "  FatRAT Pet      : {} at ({}, {})",
                snap.rat.activity.label().bright_magenta(),
                snap.rat.position.0,
                snap.rat.position.1
            );
        }
        if let Some(err) = snap.last_error {
            println!("  Last Warning    : {}", err.bright_red());
        }
        println!();
        CommandOutcome::Continue
    }
}

struct BannerCommand;
impl CliCommand for BannerCommand {
    fn name(&self) -> &'static str {
        "banner"
    }
    fn usage(&self) -> &'static str {
        "banner"
    }
    fn description(&self) -> &'static str {
        "Display an ASCII FatRAT Metasploit-style banner"
    }
    fn execute(&self, _args: &[&str], orch: &Arc<SessionOrchestrator>) -> CommandOutcome {
        let snap = orch.status_snapshot();
        BannerRenderer::print_random(&snap.mouse_backend, &snap.overlay_backend);
        CommandOutcome::Continue
    }
}

struct ClearCommand;
impl CliCommand for ClearCommand {
    fn name(&self) -> &'static str {
        "clear"
    }
    fn aliases(&self) -> &'static [&'static str] {
        &["cls"]
    }
    fn usage(&self) -> &'static str {
        "clear"
    }
    fn description(&self) -> &'static str {
        "Clear the terminal screen"
    }
    fn execute(&self, _args: &[&str], _orch: &Arc<SessionOrchestrator>) -> CommandOutcome {
        print!("\x1B[2J\x1B[1;1H");
        CommandOutcome::Continue
    }
}

struct ExitCommand;
impl CliCommand for ExitCommand {
    fn name(&self) -> &'static str {
        "exit"
    }
    fn aliases(&self) -> &'static [&'static str] {
        &["quit", "q"]
    }
    fn usage(&self) -> &'static str {
        "exit / quit"
    }
    fn description(&self) -> &'static str {
        "Cleanly stop the FatRAT payload and exit the console"
    }
    fn execute(&self, _args: &[&str], orch: &Arc<SessionOrchestrator>) -> CommandOutcome {
        println!(
            "{} Shutting down Teams-FatRAT...",
            "[*]".bright_blue().bold()
        );
        orch.shutdown();
        CommandOutcome::Exit
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::SharedTelemetry;
    use crate::domain::config::AppConfig;
    use crate::domain::errors::DomainResult;
    use crate::domain::ports::{
        MouseActuator, MouseDelta, OverlayCommand, OverlayController, SleepInhibitor,
    };

    struct DummyMouse;
    impl MouseActuator for DummyMouse {
        fn backend_name(&self) -> &str {
            "dummy-mouse"
        }
        fn move_relative(&self, _delta: MouseDelta) -> DomainResult<()> {
            Ok(())
        }
    }

    struct DummySleep(bool);
    impl SleepInhibitor for DummySleep {
        fn backend_name(&self) -> &str {
            "dummy-sleep"
        }
        fn set_inhibited(&mut self, active: bool) -> DomainResult<()> {
            self.0 = active;
            Ok(())
        }
        fn is_inhibited(&self) -> bool {
            self.0
        }
    }

    struct DummyOverlay;
    impl OverlayController for DummyOverlay {
        fn backend_name(&self) -> &str {
            "dummy-overlay"
        }
        fn dispatch(&self, _cmd: OverlayCommand) -> DomainResult<()> {
            Ok(())
        }
    }

    #[test]
    fn command_registry_dispatches_set_exploit_stop_exit() {
        let orch = SessionOrchestrator::new(
            AppConfig::default(),
            Arc::new(DummyMouse),
            Box::new(DummySleep(false)),
            Arc::new(DummyOverlay),
            Arc::new(SharedTelemetry::new()),
        );
        let reg = CommandRegistry::with_defaults();

        assert_eq!(
            reg.dispatch("set STRATEGY sync", &orch),
            CommandOutcome::Continue
        );
        assert_eq!(orch.config_snapshot().strategy.as_str(), "sync");

        assert_eq!(reg.dispatch("exploit", &orch), CommandOutcome::Continue);
        assert!(orch.is_running());

        assert_eq!(reg.dispatch("stop", &orch), CommandOutcome::Continue);
        assert!(!orch.is_running());

        assert_eq!(reg.dispatch("exit", &orch), CommandOutcome::Exit);
    }
}
