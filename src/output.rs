//! Sleep loop execution and terminal countdown progress rendering.

use std::io::Write;
use std::thread;
use std::time::{Duration, Instant};

/// ANSI escape sequence (EL0) that clears from the cursor to the end of the current line.
const ERASE_TO_END: &str = "\x1b[K";

/// Strategy used by [`Countdown`] to clear leftover characters when a line shrinks or finishes.
#[derive(Debug)]
pub enum Erase {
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
    erase: Erase,
}

impl<W: Write> Countdown<W> {
    /// Creates a new `Countdown` that writes progress updates to `out`.
    pub fn new(out: W, erase: Erase) -> Self {
        Self {
            shown: String::new(),
            out,
            erase,
        }
    }
}

impl<W: Write> Output for Countdown<W> {
    fn tick(&mut self, remaining: Duration) {
        let output_text = countdown_text(remaining);

        if self.shown != output_text {
            let padding = " ".repeat(self.shown.len().saturating_sub(output_text.len()));
            // Best effort status display. Don't abort sleeping if the terminal/pipe closes.
            let _ = match self.erase {
                Erase::Ansi => write!(self.out, "\r{output_text}{ERASE_TO_END}"),
                Erase::Spaces => write!(self.out, "\r{output_text}{padding}"),
            };
            let _ = self.out.flush();
            self.shown = output_text;
        }
    }

    fn finish(&mut self) {
        if !self.shown.is_empty() {
            let spaces = " ".repeat(self.shown.len());
            // Best effort cleanup. Ignore IO errors if stderr/pipe is already closed.
            let _ = match self.erase {
                Erase::Ansi => write!(self.out, "\r{ERASE_TO_END}"),
                Erase::Spaces => write!(self.out, "\r{spaces}\r"),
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

#[cfg(test)]
mod tests;
