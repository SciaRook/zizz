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
/// Maximum cells in a fitted progress bar so ultrawide terminals remain readable.
const MAX_BAR_WIDTH: usize = 50;

/// Strategy used by [`Countdown`] to format and clear progress lines.
#[derive(Debug, PartialEq, Eq)]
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
    /// Called once, before the first tick, with the whole wait.
    fn start(&mut self, _total: Duration) {}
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
    /// Cells in the progress bar, or `None` for the countdown text alone.
    bar_width: Option<usize>,
    /// The whole wait, from [`Output::start`].
    total: Duration,
    /// Terminal columns to fit the bar into, from [`Countdown::fit_to`].
    columns: Option<usize>,
}

impl<W: Write> Countdown<W> {
    /// Creates a new `Countdown` that writes progress updates to `out`.
    pub fn new(out: W, mode: Mode) -> Self {
        Self {
            shown: String::new(),
            out,
            mode,
            bar_width: None,
            total: Duration::ZERO,
            columns: None,
        }
    }

    /// Draws a progress bar `width` cells wide in front of the countdown text.
    pub fn with_bar(mut self, width: usize) -> Self {
        self.bar_width = Some(width);
        self
    }

    /// Sizes the bar, once the whole wait is known, to fill `columns`.
    pub fn fit_to(mut self, columns: usize) -> Self {
        self.columns = Some(columns);
        self
    }
}

impl<W: Write> Output for Countdown<W> {
    fn start(&mut self, total: Duration) {
        self.total = total;

        if self.bar_width.is_some() {
            if let Some(columns) = self.columns {
                self.bar_width = fit_bar(columns, total);
            }
        }
    }

    fn tick(&mut self, remaining: Duration) {
        let text = countdown_text(remaining);
        let prefix = match self.bar_width {
            Some(width) => bar(self.total.saturating_sub(remaining), self.total, width) + " ",
            None => String::new(),
        };
        let output_text = format!("{prefix}{text}");

        if self.shown != output_text {
            // Best effort status display. Don't abort sleeping if the terminal/pipe closes.
            let _ = match self.mode {
                Mode::Styled => {
                    let styled_output = format!("{prefix}{}", emphasise(&text));
                    write!(self.out, "\r{styled_output}{ERASE_TO_END}")
                }
                Mode::Ansi => write!(self.out, "\r{output_text}{ERASE_TO_END}"),
                Mode::Spaces => {
                    // Chars, not bytes. Block chars are 3 bytes
                    let old = self.shown.chars().count();
                    let padding = " ".repeat(old.saturating_sub(output_text.chars().count()));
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
                Mode::Spaces => write!(
                    self.out,
                    "\r{:width$}\r",
                    "",
                    width = self.shown.chars().count()
                ),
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

/// Sleeps until `deadline`, updating `output` on a grid of `frame`-sized steps
/// counted back from the deadline.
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
pub fn sleep_until(deadline: Instant, frame: Duration, output: &mut dyn Output) {
    output.start(deadline.saturating_duration_since(Instant::now()));

    loop {
        let remaining_time = deadline.saturating_duration_since(Instant::now());

        if remaining_time.is_zero() {
            output.finish();
            return;
        }

        output.tick(remaining_time);

        let remaining_time = deadline.saturating_duration_since(Instant::now());
        if remaining_time.is_zero() {
            output.finish();
            return;
        }

        thread::sleep(until_next_frame(remaining_time, frame));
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
            format!("{BOLD}{first_text}{NORMAL_INTENSITY}{DIM} {second_text}{NORMAL_INTENSITY}")
        }
        None => text.to_string(),
    }
}

/// How long until the next frame, on a grid of `frame`-sized steps counted
/// back from the deadline.
fn until_next_frame(remaining: Duration, frame: Duration) -> Duration {
    if frame.is_zero() {
        return remaining;
    }

    let into_frame = remaining.as_nanos() % frame.as_nanos();

    if into_frame == 0 {
        frame.min(remaining)
    } else {
        u64::try_from(into_frame).map_or(remaining, Duration::from_nanos)
    }
}

/// A completely filled cell.
const FULL: char = '\u{2588}';

/// Partial blocks
const EIGHTHS: [char; 8] = [
    ' ', '\u{258F}', '\u{258E}', '\u{258D}', '\u{258C}', '\u{258B}', '\u{258A}', '\u{2589}',
];

/// A bar `width` cells wide, filled to how much of `total` has `elapsed`,
/// in steps of an eigth of a cell.
fn bar(elapsed: Duration, total: Duration, width: usize) -> String {
    let steps = width as u128 * 8;
    let filled = if total.is_zero() {
        steps
    } else {
        (elapsed.as_nanos() * steps / total.as_nanos()).min(steps)
    };

    // `filled` is at most `width * 8`, these fit back in a `usize`.
    let full = (filled / 8) as usize;
    let partial = (filled % 8) as usize;

    let mut bar = String::with_capacity(width * 3);
    for _ in 0..full {
        bar.push(FULL);
    }
    if full < width {
        bar.push(EIGHTHS[partial]);
        for _ in full + 1..width {
            bar.push(' ');
        }
    }
    bar
}

/// Bar cells that fit in `columns` next to the countdown text for `total`,
/// or `None` if not even one does.
fn fit_bar(columns: usize, total: Duration) -> Option<usize> {
    // Ensure that text isn't written all the way to the last column as
    // some consoles wrap if written there.
    let reserved = countdown_text(total).chars().count() + 2;
    columns
        .checked_sub(reserved)
        .filter(|&cells| cells > 0)
        .map(|cells| cells.min(MAX_BAR_WIDTH))
}

#[cfg(test)]
mod tests;
