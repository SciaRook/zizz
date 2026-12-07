//! Sleep loop execution and terminal countdown progress rendering.

use std::thread;
use std::time::{Duration, Instant};

/// Displays progress updates while `zizz` is sleeping.
pub trait Output {
    /// Updates the display with the time `remaining` before the deadline.
    fn tick(&mut self, remaining: Duration);
    /// Cleans up or finalizes the display once sleeping ends.
    fn finish(&mut self);
}

/// Renders a live remaining-seconds countdown in place on `stderr`.
///
/// Updates are overwritten on a single terminal line and the line is
/// cleared when [`Output::finish`] is called.
#[derive(Default)]
pub struct Countdown {
    shown: String,
}

impl Output for Countdown {
    fn tick(&mut self, remaining: Duration) {
        let output_text = countdown_text(remaining);

        if self.shown != output_text {
            let padding = " ".repeat(self.shown.len().saturating_sub(output_text.len()));
            eprint!("\r{output_text}{padding}");
            self.shown = output_text;
        }
    }

    fn finish(&mut self) {
        if !self.shown.is_empty() {
            let spaces = " ".repeat(self.shown.len());
            eprint!("\r{spaces}\r");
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
