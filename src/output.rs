//! Sleep loop execution and terminal countdown progress rendering.

use std::io::Write;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant};

mod animation;

pub use animation::Animation;

/// ANSI escape sequence (SGR 1) that enables bold text intensity.
const BOLD: &str = "\x1b[1m";
/// ANSI escape sequence (SGR 2) that enables dim text intensity.
const DIM: &str = "\x1b[2m";
/// ANSI escape sequence (SGR 22) that resets bold and dim intensity without clearing colors.
const NORMAL_INTENSITY: &str = "\x1b[22m";
/// ANSI escape sequence (EL0) that clears from the cursor to the end of the current line.
const ERASE_TO_END: &str = "\x1b[K";
/// ANSI escape sequence (DECTCEM) that hides the terminal cursor.
const HIDE_CURSOR: &str = "\x1b[?25l";
/// ANSI escape sequence (DECTCEM) that shows the terminal cursor.
const SHOW_CURSOR: &str = "\x1b[?25h";
/// ANSI escape sequence (ED0) that clears from the cursor to the end of the screen.
const ERASE_BELOW: &str = "\x1b[J";
/// Maximum cells in a fitted progress bar so ultrawide terminals remain readable.
const MAX_BAR_WIDTH: usize = 50;
/// Cells for a bar or dots when nothing sets the width.
const DEFAULT_CELLS: usize = 20;
/// How long before the deadline zizz stops sleeping and spins, so it wakes on
/// time even though `recv_timeout` rounds up to whole milliseconds on Windows.
const SPIN: Duration = Duration::from_millis(3);

/// How [`Countdown`] writes the time left.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum TimeFormat {
    /// `1h 02m 05s left`
    #[default]
    Human,
    /// `1:02:05 left`
    Clock,
    /// `3725s left`
    Seconds,
}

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

/// Which characters [`Countdown`] may draw.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Charset {
    /// Block elements for the bar, braille for the spinner.
    #[default]
    Unicode,
    /// Only ASCII, for fonts without those characters.
    Ascii,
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
///
/// When escapes work, the cursor
/// is hidden from [`Output::start`] until [`Output::finish`]. Always call `finish`.
pub struct Countdown<W> {
    shown: String,
    out: W,
    mode: Mode,
    animation: Animation,
    /// How wide a bar or dots are, unless fitted to the terminal.
    cells: usize,
    /// The whole wait, from [`Output::start`] (or the first [`Output::tick`] if `start` was not called).
    total: Option<Duration>,
    /// Terminal columns to fit the bar into, from [`Countdown::fit_to`].
    columns: Option<usize>,
    format: TimeFormat,
    charset: Charset,
    cursor_hidden: bool,
    /// Reads the terminal width before every frame, from [`Countdown::track_width`].
    width_source: Option<fn() -> Option<usize>>,
}

impl<W: Write> Countdown<W> {
    /// Creates a new `Countdown` that writes progress updates to `out`.
    pub fn new(out: W, mode: Mode) -> Self {
        Self {
            shown: String::new(),
            out,
            mode,
            animation: Animation::Plain,
            cells: DEFAULT_CELLS,
            total: None,
            columns: None,
            format: TimeFormat::default(),
            charset: Charset::default(),
            cursor_hidden: false,
            width_source: None,
        }
    }

    /// Draws a progress bar `width` cells wide in front of the countdown text.
    pub fn with_bar(mut self, width: usize) -> Self {
        self.animation = Animation::Bar;
        self.cells = width;
        self
    }

    /// Draws a spinner in front of the countdown text.
    pub fn with_spinner(mut self) -> Self {
        self.animation = Animation::Spinner;
        self
    }

    /// Draws `animation` in front of the countdown text. A bar or dots are
    /// 20 cells wide unless [`Countdown::with_bar`], [`Countdown::fit_to`] or
    /// [`Countdown::track_width`] say otherwise.
    pub fn with_animation(mut self, animation: Animation) -> Self {
        self.animation = animation;
        self
    }

    /// Formats the remaining time using `format`.
    pub fn with_format(mut self, format: TimeFormat) -> Self {
        self.format = format;
        self
    }

    /// Draws only characters from `charset`.
    pub fn with_charset(mut self, charset: Charset) -> Self {
        self.charset = charset;
        self
    }

    /// Sizes the bar, once the whole wait is known, to fill `columns`.
    pub fn fit_to(mut self, columns: usize) -> Self {
        self.columns = Some(columns);
        self
    }

    /// Reads the terminal width with `columns` before every frame. The bar is
    /// refitted to it, and after a shrink the rows the last frame wrapped into
    /// are cleared.
    pub fn track_width(mut self, columns: fn() -> Option<usize>) -> Self {
        self.width_source = Some(columns);
        self
    }

    fn ensure_started(&mut self, total: Duration) -> Duration {
        *self.total.get_or_insert(total)
    }

    /// The animation to draw and its cells, fitted to the current width.
    /// Plain if not even one cell fits.
    fn fitted(&self, total: Duration) -> (Animation, usize) {
        match self.columns {
            Some(columns) if self.animation.fills_cells() => {
                match fit_bar(columns, total, self.format) {
                    Some(cells) => (self.animation, cells),
                    None => (Animation::Plain, 0),
                }
            }
            _ => (self.animation, self.cells),
        }
    }

    /// Reads the width again and returns how many rows above the cursor the
    /// frame on screen takes up at that width.
    fn wrapped_rows(&mut self) -> usize {
        let Some(columns) = self
            .width_source
            .and_then(|source| source())
            .filter(|&columns| columns > 0)
        else {
            return 0;
        };
        self.columns = Some(columns);
        self.shown
            .chars()
            .count()
            .div_ceil(columns)
            .saturating_sub(1)
    }
}

impl<W: Write> Output for Countdown<W> {
    fn start(&mut self, total: Duration) {
        self.total = None;

        self.ensure_started(total);

        if self.mode != Mode::Spaces && !self.cursor_hidden {
            let _ = write!(self.out, "{HIDE_CURSOR}");
            let _ = self.out.flush();
            self.cursor_hidden = true;
        }
    }

    fn tick(&mut self, remaining: Duration) {
        let total = self.ensure_started(remaining);
        let elapsed = total.saturating_sub(remaining);

        let wrapped = self.wrapped_rows();
        let text = countdown_text(remaining, self.format);
        let (animation, cells) = self.fitted(total);
        let prefix = animation::draw(animation, self.charset, elapsed, total, cells);
        let output_text = format!("{prefix}{text}");

        if wrapped > 0 || self.shown != output_text {
            let (up, erase) = move_up_and_erase(wrapped);
            // Best effort status display. Don't abort sleeping if the terminal/pipe closes.
            let _ = match self.mode {
                Mode::Styled => {
                    let styled_output = format!("{prefix}{}", emphasise(&text));
                    write!(self.out, "{up}\r{styled_output}{erase}")
                }
                Mode::Ansi => write!(self.out, "{up}\r{output_text}{erase}"),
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
            let (up, erase) = move_up_and_erase(self.wrapped_rows());
            // Best effort cleanup. Ignore IO errors if stderr/pipe is already closed.
            let _ = match self.mode {
                Mode::Styled | Mode::Ansi => write!(self.out, "{up}\r{erase}"),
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

        if self.cursor_hidden {
            let _ = write!(self.out, "{SHOW_CURSOR}");
            let _ = self.out.flush();
            self.cursor_hidden = false;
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
    let (_sender, stop) = mpsc::channel();
    sleep_until_or_stop(deadline, frame, output, &stop);
}

/// Why [`sleep_until_or_stop`] returned.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wake {
    /// The deadline was reached.
    Deadline,
    /// A message arrived on the stop channel first.
    Stopped,
}

/// Like [`sleep_until`], but returns early when a message arrives on `stop`.
///
/// `output` is finished either way, the countdown line is erased.
pub fn sleep_until_or_stop(
    deadline: Instant,
    frame: Duration,
    output: &mut dyn Output,
    stop: &Receiver<()>,
) -> Wake {
    count_down(
        || deadline.saturating_duration_since(Instant::now()),
        frame,
        output,
        stop,
    )
}

/// Like [`sleep_until_or_stop`], but asks `time_left` how long is left before
/// every frame instead of counting down to a fixed [`Instant`].
///
/// Use it when the end can move, for example a wall-clock time that should
/// still be hit after the computer was suspended or its clock was changed.
pub fn count_down(
    mut time_left: impl FnMut() -> Duration,
    frame: Duration,
    output: &mut dyn Output,
    stop: &Receiver<()>,
) -> Wake {
    output.start(time_left());

    loop {
        let remaining_time = time_left();

        if remaining_time.is_zero() {
            output.finish();
            return Wake::Deadline;
        }

        output.tick(remaining_time);

        let remaining_time = time_left();
        if remaining_time.is_zero() {
            output.finish();
            return Wake::Deadline;
        }

        if remaining_time <= SPIN {
            while !time_left().is_zero() {
                std::hint::spin_loop();
            }
            output.finish();
            return Wake::Deadline;
        }

        let next = until_next_frame(remaining_time, frame).min(remaining_time - SPIN);
        match stop.recv_timeout(next) {
            Ok(()) => {
                output.finish();
                return Wake::Stopped;
            }
            Err(RecvTimeoutError::Timeout) => {}
            // Every sender is gone, meaning no stop can arrive: sleep instead of spinning.
            Err(RecvTimeoutError::Disconnected) => thread::sleep(next),
        }
    }
}

fn countdown_text(remaining: Duration, format: TimeFormat) -> String {
    let mut seconds_part = remaining.as_secs();
    let nanos_part = remaining.subsec_nanos();

    if nanos_part > 0 {
        seconds_part += 1;
    }

    let (hours, minutes, seconds) = (
        seconds_part / 3600,
        seconds_part / 60 % 60,
        seconds_part % 60,
    );

    // Units below the largest get two digits, making sure the text never gets wider
    // as time runs out. fit_bar depends on that
    match format {
        TimeFormat::Seconds => format!("{seconds_part}s left"),
        TimeFormat::Human if hours > 0 => format!("{hours}h {minutes:02}m {seconds:02}s left"),
        TimeFormat::Human if minutes > 0 => format!("{minutes}m {seconds:02}s left"),
        TimeFormat::Human => format!("{seconds}s left"),
        TimeFormat::Clock if hours > 0 => format!("{hours}:{minutes:02}:{seconds:02} left"),
        TimeFormat::Clock => format!("{minutes}:{seconds:02} left"),
    }
}

/// `text` with its last word dim and the rest bold.
fn emphasise(text: &str) -> String {
    match text.rsplit_once(' ') {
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

/// Bar cells that fit in `columns` next to the countdown text for `total`,
/// or `None` if not even one does.
fn fit_bar(columns: usize, total: Duration, format: TimeFormat) -> Option<usize> {
    // Ensure that text isn't written all the way to the last column as
    // some consoles wrap if written there.
    let reserved = countdown_text(total, format).chars().count() + 2;
    columns
        .checked_sub(reserved)
        .filter(|&cells| cells > 0)
        .map(|cells| cells.min(MAX_BAR_WIDTH))
}

/// The cursor movement and erase that redraw a frame which wrapped into
/// `wrapped` rows above the cursor.
fn move_up_and_erase(wrapped: usize) -> (String, &'static str) {
    if wrapped == 0 {
        (String::new(), ERASE_TO_END)
    } else {
        (format!("\x1b[{wrapped}A"), ERASE_BELOW)
    }
}

#[cfg(test)]
mod tests;
