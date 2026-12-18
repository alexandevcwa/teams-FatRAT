use std::io::{self, BufRead, Write};
use std::sync::Arc;

use owo_colors::OwoColorize;
use rustyline::DefaultEditor;
use rustyline::error::ReadlineError;

use crate::application::SessionOrchestrator;
use crate::presentation::repl::commands::{CommandOutcome, CommandRegistry};

/// Interactive Metasploit-styled console (`fatrat6 payload(desktop/pixel_rat) >`).
pub struct MetasploitShell {
    registry: CommandRegistry,
    orchestrator: Arc<SessionOrchestrator>,
}

impl MetasploitShell {
    pub fn new(orchestrator: Arc<SessionOrchestrator>) -> Self {
        Self {
            registry: CommandRegistry::with_defaults(),
            orchestrator,
        }
    }

    fn format_prompt(&self) -> String {
        let state_tag = if self.orchestrator.is_running() {
            "active".bright_green().to_string()
        } else {
            "ready".bright_yellow().to_string()
        };
        format!(
            "{} payload({}) [{}] > ",
            "fatrat6".underline().bold(),
            "desktop/pixel_rat".bright_red().bold(),
            state_tag
        )
    }

    /// Runs the blocking REPL loop (typically spawned on a dedicated CLI thread).
    pub fn run_blocking(&self) {
        match DefaultEditor::new() {
            Ok(mut rl) => self.run_with_rustyline(&mut rl),
            Err(_) => self.run_fallback_stdio(),
        }
    }

    fn run_with_rustyline(&self, rl: &mut DefaultEditor) {
        loop {
            let prompt = self.format_prompt();
            match rl.readline(&prompt) {
                Ok(line) => {
                    let trimmed = line.trim();
                    if !trimmed.is_empty() {
                        let _ = rl.add_history_entry(trimmed);
                    }
                    if self.registry.dispatch(trimmed, &self.orchestrator) == CommandOutcome::Exit {
                        break;
                    }
                }
                Err(ReadlineError::Interrupted) => {
                    // On Ctrl+C inside prompt: if running, stop payload or exit cleanly
                    println!(
                        "\n{} Interrupt received: shutting down Teams-FatRAT...",
                        "[*]".bright_blue().bold()
                    );
                    self.orchestrator.shutdown();
                    break;
                }
                Err(ReadlineError::Eof) => {
                    println!();
                    self.orchestrator.shutdown();
                    break;
                }
                Err(err) => {
                    println!("{} Console error: {err}", "[-]".bright_red().bold());
                    self.orchestrator.shutdown();
                    break;
                }
            }
        }
    }

    fn run_fallback_stdio(&self) {
        let stdin = io::stdin();
        let mut reader = stdin.lock();
        let mut line = String::new();

        loop {
            print!("{}", self.format_prompt());
            let _ = io::stdout().flush();
            line.clear();
            match reader.read_line(&mut line) {
                Ok(0) | Err(_) => {
                    self.orchestrator.shutdown();
                    break;
                }
                Ok(_) => {
                    if self.registry.dispatch(&line, &self.orchestrator) == CommandOutcome::Exit {
                        break;
                    }
                }
            }
        }
    }
}
