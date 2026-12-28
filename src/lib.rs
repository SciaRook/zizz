//! Core library for parsing durations and target times and sleeping with live countdown output.
//!
//! `zizz` supports three ways of specifying how long to wait:
//!
//! - **Durations** via [`parse_duration`]: bare seconds (`"90"`), unit-suffixed values
//!   (`"5m"`, `"2hours"`), decimals (`"1.5h"`), and compound expressions (`"1h 30m 15s"`).
//! - **Clock times** via [`parse_clock_time`] and [`until_clock_time`]: 24-hour wall-clock
//!   times (`"14:30"`, `"09:05:30"`) resolved against the next matching local occurrence,
//!   handling daylight saving time transitions.
//! - **Date-times** via [`parse_date_time`] and [`until_date_time`]: ISO-like local
//!   timestamps (`"2026-12-24T08:00"`).
//!
//! # Examples
//!
//! Parse a duration and sleep while rendering a countdown:
//!
//! ```no_run
//! use std::time::{Duration, Instant};
//! use zizz::{Countdown, Mode, parse_duration, sleep_until};
//!
//! let nanos = parse_duration("1m 30s")?;
//! let deadline = Instant::now() + Duration::from_nanos(nanos);
//! let mut output = Countdown::new(std::io::stderr(), Mode::Ansi);
//!
//! sleep_until(deadline, Duration::from_millis(50), &mut output);
//! # Ok::<(), zizz::DurationError>(())
//! ```

mod clock;
mod duration;
mod output;
mod terminal;

pub use clock::{parse_clock_time, parse_date_time, until_clock_time, until_date_time};
pub use duration::{DAY, DurationError, HOUR, MINUTE, SECOND, parse_duration};
pub use output::{
    Animation, Charset, Countdown, Mode, Output, Silent, TimeFormat, Wake, count_down, sleep_until,
    sleep_until_or_stop,
};
pub use terminal::{VirtualTerminal, enable_virtual_terminal, no_color, terminal_width};
