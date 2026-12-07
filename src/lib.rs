//! Core library for parsing durations and target times and sleeping with live countdown output.

mod clock;
mod duration;
mod output;

pub use clock::{parse_clock_time, parse_date_time, until_clock_time, until_date_time};
pub use duration::{DAY, DurationError, HOUR, MINUTE, SECOND, parse_duration};
pub use output::{Countdown, Output, sleep_until};
