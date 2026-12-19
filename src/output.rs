//! Sleep loop execution and terminal countdown progress rendering.

use std::io::Write;
use std::thread;
use std::time::{Duration, Instant};

/// ANSI escape sequence (SGR 1) that enables bold text intensity.
const BOLD: &str = "\x1b[1m";
/// ANSI escape sequence (SGR 2) that enables dim text intensity.
const DIM: &str = "\x1b[2m";
/// ANSI escape sequence (SGR 22) that resets bold and dim intensity without clearing colors.
const NORMAL_INTENSITY: &str = "\x1b[22m";
/// ANSI escape sequence (EL0) that clears from the cursor to the end of the current line.
const ERASE_TO_END: &str = "\x1b[K";

/// Strategy used by [`Countdown`] to format and clear progress lines.
#[derive(Debug)]
pub enum Mode {
    /// Clears leftover characters using terminal styling capabilities
    Styled,
    /// Uses ANSI escape sequences (`\x1b[K`) to clear the end of the line.
    Ansi,
    /// Overwrites leftover characters with trailing spaces.
    Spaces,
}

/// Displays progress updates while `zizz` is sleeping.
pub trait Output {
    /// Updates the display with the time `remaining` before the deadline.
    fn tick(&mut self, remaining: Duration);
    /// Cleans up or finalizes the display once sleeping ends.
    fn finish(&mut self);
}

/// Renders a live remaining-seconds countdown in place to a [`Write`] destination on `out`.
///
/// Updates are overwritten on a single terminal line and the line is
/// cleared when [`Output::finish`] is called.
pub struct Countdown<W> {
    shown: String,
    out: W,
    mode: Mode,
}

impl<W: Write> Countdown<W> {
    /// Creates a new `Countdown` that writes progress updates to `out`.
    pub fn new(out: W, mode: Mode) -> Self {
        Self {
            shown: String::new(),
            out,
            mode,
        }
    }
}

impl<W: Write> Output for Countdown<W> {
    fn tick(&mut self, remaining: Duration) {
        let output_text = countdown_text(remaining);

        if self.shown != output_text {
            // Best effort status display. Don't abort sleeping if the terminal/pipe closes.
            let _ = match self.mode {
                Mode::Styled => {
                    let styled_output = emphasise(&output_text);
                    write!(self.out, "\r{styled_output}{ERASE_TO_END}")
                }
                Mode::Ansi => write!(self.out, "\r{output_text}{ERASE_TO_END}"),
                Mode::Spaces => {
                    let padding = " ".repeat(self.shown.len().saturating_sub(output_text.len()));
                    write!(self.out, "\r{output_text}{padding}")
                }
            };
            let _ = self.out.flush();
            self.shown = output_text;
        }
    }

    fn finish(&mut self) {
        if !self.shown.is_empty() {
            // Best effort cleanup. Ignore IO errors if stderr/pipe is already closed.
            let _ = match self.mode {
                Mode::Styled | Mode::Ansi => write!(self.out, "\r{ERASE_TO_END}"),
                Mode::Spaces => {
                    let spaces = " ".repeat(self.shown.len());
                    write!(self.out, "\r{spaces}\r")
                }
            };
            let _ = self.out.flush();
            self.shown.clear();
        }
    }
}

/// An [`Output`] implementation that discards all progress updates without printing anything.
///
/// Useful when sleeping silently in non-interactive environments, or tests.
///
/// # Examples
///
/// ```
/// use std::time::{Duration, Instant};
/// use zizz::{Silent, sleep_until};
///
/// sleep_until(Instant::now(), Duration::from_millis(50), &mut Silent);
/// ```
pub struct Silent;

impl Output for Silent {
    fn tick(&mut self, _remaining: Duration) {}

    fn finish(&mut self) {}
}

/// Sleeps until `deadline`, updating `output` at least once every `tick`.
///
/// If `deadline` has already passed, [`Output::finish`] is called immediately without
/// sleeping or calling [`Output::tick`].
///
/// # Examples
///
/// ```
/// use std::time::{Duration, Instant};
/// use zizz::{Output, Silent, sleep_until};
///
/// sleep_until(Instant::now(), Duration::from_millis(50), &mut Silent);
/// ```
pub fn sleep_until(deadline: Instant, tick: Duration, output: &mut dyn Output) {
    loop {
        let remaining_time = deadline.saturating_duration_since(Instant::now());

        if remaining_time.is_zero() {
            output.finish();
            return;
        }

        output.tick(remaining_time);
        thread::sleep(remaining_time.min(tick));
    }
}

fn countdown_text(remaining: Duration) -> String {
    let mut seconds_part = remaining.as_secs();
    let nanos_part = remaining.subsec_nanos();

    if nanos_part > 0 {
        seconds_part += 1;
    }

    format!("{seconds_part}s left")
}

/// `text` with its first word bold and the rest dim
fn emphasise(text: &str) -> String {
    match text.split_once(' ') {
        Some((first_text, second_text)) => {
            format!("{BOLD}{first_text}{DIM} {second_text}{NORMAL_INTENSITY}")
        }
        None => text.to_string(),
    }
}

#[cfg(test)]
mod tests;
