use std::process;
use std::sync::Arc;
use std::thread;

use clap::Parser;
use owo_colors::OwoColorize;

use teams_fatrat::application::{SessionOrchestrator, SharedTelemetry};
use teams_fatrat::infrastructure::factory::PlatformFactory;
use teams_fatrat::presentation::banner::BannerRenderer;
use teams_fatrat::presentation::cli_args::CliArgs;
use teams_fatrat::presentation::repl::MetasploitShell;

fn main() {
    let args = CliArgs::parse();

    let config = match args.into_app_config() {
        Ok(cfg) => cfg,
        Err(err) => {
            eprintln!("{} Configuration error: {err}", "[-]".bright_red().bold());
            process::exit(2);
        }
    };

    let telemetry = Arc::new(SharedTelemetry::new());
    let mouse = PlatformFactory::create_mouse_actuator();
    let sleep = PlatformFactory::create_sleep_inhibitor();
    let (overlay_ctrl, overlay_runner) = PlatformFactory::create_overlay(
        config.pixel_scale,
        config.rat_speed,
        args.no_overlay,
        Arc::clone(&telemetry),
    );

    // Display the Kali Linux Metasploit-style FatRAT banner on launch
    BannerRenderer::print_by_index(0, mouse.backend_name(), overlay_ctrl.backend_name());

    let orchestrator = SessionOrchestrator::new(config, mouse, sleep, overlay_ctrl, telemetry);

    // Register Ctrl+C handler for clean shutdown (especially important in --no-shell mode)
    {
        let orch_signal = Arc::clone(&orchestrator);
        let _ = ctrlc::set_handler(move || {
            println!(
                "\n{} SIGINT received: recalling FatRAT and releasing OS locks...",
                "[*]".bright_blue().bold()
            );
            orch_signal.shutdown();
        });
    }

    if args.run_immediately {
        match orchestrator.start() {
            Ok(()) => {
                let snap = orchestrator.status_snapshot();
                println!(
                    "{} FatRAT payload deployed! (strategy: {}, interval: {}s, mouse: {}, overlay: {})",
                    "[+]".bright_green().bold(),
                    snap.config.strategy,
                    snap.config.interval_secs,
                    snap.mouse_backend.bright_cyan(),
                    snap.overlay_backend.bright_cyan()
                );
                if args.no_shell {
                    println!(
                        "{} Running in headless CLI mode. Press {} to stop.",
                        "[*]".bright_blue().bold(),
                        "Ctrl+C".bright_yellow().bold()
                    );
                }
            }
            Err(err) => {
                eprintln!(
                    "{} Failed to start payload: {err}",
                    "[-]".bright_red().bold()
                );
            }
        }
    }

    if !args.no_shell {
        let orch_repl = Arc::clone(&orchestrator);
        thread::Builder::new()
            .name("fatrat-console".to_string())
            .spawn(move || {
                let shell = MetasploitShell::new(orch_repl);
                shell.run_blocking();
            })
            .expect("failed to spawn fatrat-console REPL thread");
    } else if !args.run_immediately {
        println!(
            "{} --no-shell specified without --run; nothing to execute. Exiting.",
            "[!]".bright_yellow().bold()
        );
        orchestrator.shutdown();
        return;
    }

    // Run the desktop overlay loop on the main thread (required by OS windowing APIs)
    if let Err(err) = overlay_runner.run_main_loop() {
        eprintln!("{} Overlay runtime error: {err}", "[-]".bright_red().bold());
    }
}
