use std::borrow::Cow;
use std::io::{self, BufRead, IsTerminal, Write};
use std::sync::Arc;

use owo_colors::OwoColorize;
use rustyline::completion::{Completer, Pair};
use rustyline::error::ReadlineError;
use rustyline::highlight::Highlighter;
use rustyline::hint::Hinter;
use rustyline::history::DefaultHistory;
use rustyline::validate::Validator;
use rustyline::{ColorMode, Config, Context, Editor, Helper};

use crate::application::SessionOrchestrator;
use crate::presentation::repl::commands::{CommandOutcome, CommandRegistry};

const PLAIN_PROMPT_READY: &str = "fatrat6 payload(desktop/pixel_rat) [ready] > ";
const PLAIN_PROMPT_ACTIVE: &str = "fatrat6 payload(desktop/pixel_rat) [active] > ";

const COMPLETION_CANDIDATES: &[&str] = &[
    "exploit",
    "run",
    "stop",
    "kill",
    "show options",
    "show strategies",
    "set STRATEGY jiggle",
    "set STRATEGY sync",
    "set STRATEGY random",
    "set INTERVAL ",
    "set PIXELS ",
    "set SPEED ",
    "set SCALE ",
    "set INHIBIT_SLEEP ",
    "set OVERLAY ",
    "status",
    "banner",
    "clear",
    "help",
    "exit",
    "quit",
];

/// Rustyline Helper providing Windows/Linux-safe ANSI prompt highlighting and Tab completion.
struct FatRatHelper;

impl Helper for FatRatHelper {}

impl Validator for FatRatHelper {}

impl Hinter for FatRatHelper {
    type Hint = String;
}

impl Completer for FatRatHelper {
    type Candidate = Pair;

    fn complete(
        &self,
        line: &str,
        pos: usize,
        _ctx: &Context<'_>,
    ) -> rustyline::Result<(usize, Vec<Pair>)> {
        let prefix = &line[..pos];
        let trimmed_start = prefix.trim_start();
        let leading_ws = prefix.len() - trimmed_start.len();
        let lower = trimmed_start.to_ascii_lowercase();

        let matches: Vec<Pair> = COMPLETION_CANDIDATES
            .iter()
            .filter(|cand| cand.to_ascii_lowercase().starts_with(&lower))
            .map(|&cand| Pair {
                display: cand.to_string(),
                replacement: cand.to_string(),
            })
            .collect();

        Ok((leading_ws, matches))
    }
}

impl Highlighter for FatRatHelper {
    fn highlight_prompt<'b, 's: 'b, 'p: 'b>(
        &'s self,
        prompt: &'p str,
        default: bool,
    ) -> Cow<'b, str> {
        if !default {
            return Cow::Borrowed(prompt);
        }

        if prompt == PLAIN_PROMPT_ACTIVE {
            Cow::Owned(format!(
                "{} payload({}) [{}] > ",
                "fatrat6".underline().bold(),
                "desktop/pixel_rat".bright_red().bold(),
                "active".bright_green()
            ))
        } else if prompt == PLAIN_PROMPT_READY {
            Cow::Owned(format!(
                "{} payload({}) [{}] > ",
                "fatrat6".underline().bold(),
                "desktop/pixel_rat".bright_red().bold(),
                "ready".bright_yellow()
            ))
        } else {
            Cow::Borrowed(prompt)
        }
    }
}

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

    fn plain_prompt(&self) -> &'static str {
        if self.orchestrator.is_running() {
            PLAIN_PROMPT_ACTIVE
        } else {
            PLAIN_PROMPT_READY
        }
    }

    /// Runs the blocking REPL loop (typically spawned on a dedicated CLI thread).
    pub fn run_blocking(&self) {
        let config = Config::builder().color_mode(ColorMode::Enabled).build();
        match Editor::<FatRatHelper, DefaultHistory>::with_config(config) {
            Ok(mut rl) => {
                rl.set_helper(Some(FatRatHelper));
                self.run_with_rustyline(&mut rl);
            }
            Err(_) => self.run_fallback_stdio(),
        }
    }

    fn run_with_rustyline(&self, rl: &mut Editor<FatRatHelper, DefaultHistory>) {
        loop {
            // Pass plain ASCII prompt to `readline` so Windows SetConsoleCursorPosition calculates
            // exact visible column width, while `FatRatHelper::highlight_prompt` injects ANSI colors!
            let prompt = self.plain_prompt();
            match rl.readline(prompt) {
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
        let helper = FatRatHelper;
        let is_tty = io::stdout().is_terminal();

        loop {
            let plain = self.plain_prompt();
            if is_tty {
                print!("{}", helper.highlight_prompt(plain, true));
            } else {
                print!("{plain}");
            }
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

#[cfg(test)]
mod tests {
    use super::*;

    fn strip_ansi_sgr(input: &str) -> String {
        let mut out = String::with_capacity(input.len());
        let mut chars = input.chars().peekable();
        while let Some(ch) = chars.next() {
            if ch == '\x1b' && chars.peek() == Some(&'[') {
                let _ = chars.next();
                for c in chars.by_ref() {
                    if c.is_ascii_alphabetic() {
                        break;
                    }
                }
            } else {
                out.push(ch);
            }
        }
        out
    }

    #[test]
    fn plain_and_highlighted_prompts_preserve_exact_display_width() {
        let helper = FatRatHelper;

        assert!(!PLAIN_PROMPT_READY.contains('\x1b'));
        assert!(!PLAIN_PROMPT_ACTIVE.contains('\x1b'));

        let colored_ready = helper.highlight_prompt(PLAIN_PROMPT_READY, true);
        let colored_active = helper.highlight_prompt(PLAIN_PROMPT_ACTIVE, true);

        assert!(colored_ready.contains('\x1b'));
        assert!(colored_active.contains('\x1b'));
        assert_eq!(strip_ansi_sgr(&colored_ready), PLAIN_PROMPT_READY);
        assert_eq!(strip_ansi_sgr(&colored_active), PLAIN_PROMPT_ACTIVE);
    }
}
