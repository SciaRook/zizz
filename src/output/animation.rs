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
    /// One character that fills up in steps, like a pie.
    Pie,
    /// A ball bouncing between brackets.
    Bounce,
    /// A battery that drains as time runs out.
    Battery,
    /// A battery that charges up as time passes.
    Charge,
    /// A bar whose filled part ripples like a wave.
    Wave,
}

impl Animation {
    /// Whether it is as wide as the cells it's given, so it gets fitted to
    /// the terminal.
    pub(super) fn fills_cells(self) -> bool {
        matches!(
            self,
            Animation::Bar | Animation::Dots | Animation::Bounce | Animation::Wave
        )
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
        (Animation::Pie, Charset::Unicode) => stage(elapsed, total, &PIE).to_string(),
        (Animation::Pie, Charset::Ascii) => stage(elapsed, total, &ASCII_PIE).to_string(),
        (Animation::Bounce, Charset::Unicode) => bounce(elapsed, cells, '●'),
        (Animation::Bounce, Charset::Ascii) => bounce(elapsed, cells, 'o'),
        (Animation::Battery, Charset::Unicode) => battery(elapsed, total, true, '▮', '▯'),
        (Animation::Battery, Charset::Ascii) => battery(elapsed, total, true, '#', '-'),
        (Animation::Charge, Charset::Unicode) => battery(elapsed, total, false, '▮', '▯'),
        (Animation::Charge, Charset::Ascii) => battery(elapsed, total, false, '#', '-'),
        (Animation::Wave, Charset::Unicode) => wave(elapsed, total, cells, &WAVE, ' '),
        (Animation::Wave, Charset::Ascii) => wave(elapsed, total, cells, &ASCII_WAVE, '.'),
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

/// The pie from empty to full.
const PIE: [&str; 5] = ["○", "◔", "◑", "◕", "●"];

/// The pie in plain ASCII.
const ASCII_PIE: [&str; 4] = ["[ ]", "[.]", "[:]", "[#]"];

/// The stage of `stages` reached once, `elapsed` of `total` has passed. Each
/// stage gets an equal share of the time.
pub(super) fn stage<T: Copy>(elapsed: Duration, total: Duration, stages: &[T]) -> T {
    let last = stages.len() - 1;
    // `filled_steps` is at most `stages.len()`, making this fit in a `usize`
    let reached = filled_steps(elapsed, total, stages.len() as u128) as usize;
    stages[reached.min(last)]
}

/// How long the bouncing ball stays in each cell.
const BOUNCE_STEP: Duration = Duration::from_millis(80);

/// `ball` bouncing between brackets, `cells` wide in total. Just the ball if
/// the brackets don't fit.
pub(super) fn bounce(elapsed: Duration, cells: usize, ball: char) -> String {
    if cells < 3 {
        return ball.to_string();
    }
    let inner = cells - 2;
    let step = elapsed.as_nanos() / BOUNCE_STEP.as_nanos();
    // There and back again: 0, 1, .., inner - 1, .., 1, then repeat.
    let trip = 2 * (inner as u128 - 1);
    let position = if trip == 0 {
        0
    } else {
        // Below `trip`, which came from a `usize`
        let along = (step % trip) as usize;
        if along < inner {
            along
        } else {
            trip as usize - along
        }
    };

    let mut line = String::with_capacity(cells + 2);
    line.push('[');
    line.extend(std::iter::repeat_n(' ', position));
    line.push(ball);
    line.extend(std::iter::repeat_n(' ', inner - position - 1));
    line.push(']');
    line
}

/// How many segments a battery has.
const BATTERY_CELLS: usize = 10;

/// A battery of `BATTERY_CELLS` segments between brackets. It drains from
/// full to empty when `drain` is true, and charges from empty to full when
/// it is false.
pub(super) fn battery(
    elapsed: Duration,
    total: Duration,
    drain: bool,
    full: char,
    empty: char,
) -> String {
    // At most `BATTERY_CELLS`, making this fit back in a `usize`
    let passed = filled_steps(elapsed, total, BATTERY_CELLS as u128) as usize;
    let charged = if drain {
        BATTERY_CELLS - passed
    } else {
        passed
    };

    let mut line = String::with_capacity(BATTERY_CELLS * 3 + 2);
    line.push('[');
    line.extend(std::iter::repeat_n(full, charged));
    line.extend(std::iter::repeat_n(empty, BATTERY_CELLS - charged));
    line.push(']');
    line
}

/// One wave, from low to high and back.
const WAVE: [char; 14] = [
    '▁', '▂', '▃', '▄', '▅', '▆', '▇', '█', '▇', '▆', '▅', '▄', '▃', '▂',
];

/// One wave in plain ASCII.
const ASCII_WAVE: [char; 4] = ['~', '~', '-', '-'];

/// How long the wave takes to move one cell.
const WAVE_STEP: Duration = Duration::from_millis(80);

/// `width` cells: the passed part drawn with `shape` repeated and moving
/// right as time passes, `left` for the rest.
pub(super) fn wave(
    elapsed: Duration,
    total: Duration,
    width: usize,
    shape: &[char],
    left: char,
) -> String {
    // At most `width`, making this fit back in a `usize`
    let full = filled_steps(elapsed, total, width as u128) as usize;
    // Below `shape.len()`, making this fit in a `usize` too
    let shift = (elapsed.as_nanos() / WAVE_STEP.as_nanos() % shape.len() as u128) as usize;

    let mut line = String::with_capacity(width * 3);
    for cell in 0..full {
        // Each step, every cell takes the shape of the cell before it
        line.push(shape[(cell + shape.len() - shift) % shape.len()]);
    }
    line.extend(std::iter::repeat_n(left, width - full));
    line
}
