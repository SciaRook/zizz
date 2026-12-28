//! The animations drawn in front of the time left.

use std::time::Duration;

use super::Charset;

/// What [`Countdown`](super::Countdown) draws in front of the time left.
///
/// New animations may be added in minor releases. A `match` on this needs
/// a `_` arm.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum Animation {
    /// Only the time left.
    #[default]
    Plain,
    /// A progress bar that fills up.
    Bar,
    /// A spinner that turns as time passes.
    Spinner,
    /// A row of dots that fill up.
    Dots,
}

impl Animation {
    /// Whether it is as wide as the cells it's given, so it gets fitted to
    /// the terminal.
    pub(super) fn fills_cells(self) -> bool {
        matches!(self, Animation::Bar | Animation::Dots)
    }
}

/// The animation for `elapsed` of `total`, `cells` wide where that applies,
/// followed by a space. Empty for [`Animation::Plain`].
pub(super) fn draw(
    animation: Animation,
    charset: Charset,
    elapsed: Duration,
    total: Duration,
    cells: usize,
) -> String {
    let drawn = match (animation, charset) {
        (Animation::Plain, _) => return String::new(),
        (Animation::Bar, Charset::Unicode) => bar(elapsed, total, cells),
        (Animation::Bar, Charset::Ascii) => row(elapsed, total, cells, '#', '.'),
        (Animation::Spinner, Charset::Unicode) => spinner_frame(elapsed, &SPINNER).to_string(),
        (Animation::Spinner, Charset::Ascii) => spinner_frame(elapsed, &ASCII_SPINNER).to_string(),
        (Animation::Dots, Charset::Unicode) => row(elapsed, total, cells, '●', '○'),
        (Animation::Dots, Charset::Ascii) => row(elapsed, total, cells, '*', '.'),
    };
    drawn + " "
}

/// A completely filled cell.
const FULL: char = '\u{2588}';

/// Partial blocks
const EIGHTHS: [char; 8] = [
    ' ', '\u{258F}', '\u{258E}', '\u{258D}', '\u{258C}', '\u{258B}', '\u{258A}', '\u{2589}',
];

/// A bar `width` cells wide, filled to how much of `total` has `elapsed`,
/// in steps of an eigth of a cell.
pub(super) fn bar(elapsed: Duration, total: Duration, width: usize) -> String {
    let filled = filled_steps(elapsed, total, width as u128 * 8);

    // `filled` is at most `width * 8`, these fit back in a `usize`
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

/// `width` cells: `done` for each whole cell passed, `left` for the rest.
pub(super) fn row(
    elapsed: Duration,
    total: Duration,
    width: usize,
    done: char,
    left: char,
) -> String {
    // At most `width`, these fit back in a `usize`
    let full = filled_steps(elapsed, total, width as u128) as usize;
    let mut row = String::with_capacity(width * 3);
    row.extend(std::iter::repeat_n(done, full));
    row.extend(std::iter::repeat_n(left, width - full));
    row
}

/// How many of `steps` are filled once `elapsed` of `total` has passed.
/// A zero `total` counts as done.
pub(super) fn filled_steps(elapsed: Duration, total: Duration, steps: u128) -> u128 {
    if total.is_zero() {
        steps
    } else {
        (elapsed.as_nanos() * steps / total.as_nanos()).min(steps)
    }
}

/// One turn of the spinner, in braille dots.
const SPINNER: [char; 10] = ['⠋', '⠙', '⠹', '⠸', '⠼', '⠴', '⠦', '⠧', '⠇', '⠏'];

/// One turn of the spinner in plain ASCII, for fonts without braille.
const ASCII_SPINNER: [char; 4] = ['|', '/', '-', '\\'];

/// How long each spinner character stays on screen.
const SPINNER_STEP: Duration = Duration::from_millis(80);

/// The character of `frames` to show once `elapsed` has passed.
pub(super) fn spinner_frame(elapsed: Duration, frames: &[char]) -> char {
    let step = elapsed.as_nanos() / SPINNER_STEP.as_nanos();
    // The remainder is below `frames.len()` to make it fit in a `usize`
    frames[(step % frames.len() as u128) as usize]
}
