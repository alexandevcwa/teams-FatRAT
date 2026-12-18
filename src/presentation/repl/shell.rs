use std::borrow::Cow;
use std::io::{self, BufRead, IsTerminal, Write};
use std::sync::Arc;

use owo_colors::OwoColorize;
use rustyline::completion::{Completer, Pair};
use rustyline::config::CompletionType;
use rustyline::error::ReadlineError;
use rustyline::highlight::Highlighter;
use rustyline::hint::Hinter;
use rustyline::history::DefaultHistory;
use rustyline::validate::Validator;
use rustyline::{ColorMode, Config, Context, Editor, Helper};

use crate::application::SessionOrchestrator;
use crate::presentation::repl::commands::{CommandOutcome, CommandRegistry};

/// Single source of truth for prompt identifiers.
/// Changing these constants automatically updates both cursor width calculation and ANSI coloring.
const PROMPT_APP_NAME: &str = "fatrat";
const PROMPT_MODULE_NAME: &str = "cli";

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

/// Builds the plain (zero-ANSI) prompt string used by `rustyline` to compute exact cursor columns
/// on both Windows (`SetConsoleCursorPosition`) and Linux/Unix (`PosixRenderer`).
fn build_plain_prompt(is_running: bool) -> String {
    let state = if is_running { "active" } else { "ready" };
    format!("{PROMPT_APP_NAME} payload({PROMPT_MODULE_NAME}) [{state}] > ")
}

/// Colorizes a plain prompt in-place by slicing its exact substrings and wrapping standard CSI SGR
/// codes (`\x1b[...m`). Because every visible character comes directly from `prompt` itself,
/// the visible display width is guaranteed to match `prompt` 1:1 on every OS and terminal.
fn colorize_prompt_in_place(prompt: &str) -> Option<String> {
    let (app, rest) = prompt.split_once(" payload(")?;
    let (module, rest) = rest.split_once(") [")?;
    let (state, suffix) = rest.split_once(']')?;

    let state_color = match state {
        "active" => "\x1b[92m", // Bright green
        "ready" => "\x1b[93m",  // Bright yellow
        _ => "\x1b[0m",
    };

    Some(format!(
        "\x1b[1;4m{app}\x1b[0m payload(\x1b[1;91m{module}\x1b[0m) [{state_color}{state}\x1b[0m]{suffix}"
    ))
}

/// Rustyline Helper providing cross-platform ANSI prompt highlighting and Tab completion.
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

        match colorize_prompt_in_place(prompt) {
            Some(colored) => Cow::Owned(colored),
            None => Cow::Borrowed(prompt),
        }
    }
}

/// Interactive Metasploit-styled console (`fatrat payload(cli) [ready] >`).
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

    fn plain_prompt(&self) -> String {
        build_plain_prompt(self.orchestrator.is_running())
    }

    /// Runs the blocking REPL loop (typically spawned on a dedicated CLI thread).
    pub fn run_blocking(&self) {
        let config = Config::builder()
            .color_mode(ColorMode::Enabled)
            .completion_type(CompletionType::List)
            .check_cursor_position(true)
            .build();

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
            let prompt = self.plain_prompt();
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
                print!("{}", helper.highlight_prompt(&plain, true));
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
    fn plain_and_highlighted_prompts_never_desync_for_any_text() {
        let helper = FatRatHelper;

        let ready = build_plain_prompt(false);
        let active = build_plain_prompt(true);
        let custom = "fatrat6 payload(desktop/pixel_rat) [ready] > ";

        for plain in [ready.as_str(), active.as_str(), custom] {
            assert!(!plain.contains('\x1b'));
            let colored = helper.highlight_prompt(plain, true);
            assert!(colored.contains('\x1b'));
            assert_eq!(
                strip_ansi_sgr(&colored),
                plain,
                "Highlighted visible characters must match plain prompt 1:1"
            );
        }

        // Non-default prompts (e.g., Ctrl+R reverse-i-search) pass through untouched
        let search_prompt = "(reverse-i-search)`set': ";
        assert_eq!(
            helper.highlight_prompt(search_prompt, false),
            Cow::Borrowed(search_prompt)
        );
    }
}
