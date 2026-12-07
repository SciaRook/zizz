//! Parsing and timezone-aware duration calculations for civil clock times and date-times.

use jiff::tz::AmbiguousOffset;
use jiff::{ZonedDateTime, civil};
use std::ops::RangeInclusive;
use std::time::Duration;

/// The time of day in `input`, written `H:MM` or `HH:MM` or `HH:MM:SS`, such as `9:05` or `14:30` or `23:59:59`.
pub fn parse_clock_time(input: &str) -> Option<civil::Time> {
    let time_inputs: Vec<&str> = input.trim().split(":").collect();

    match time_inputs[..] {
        [hour, minute] if valid_time_parts(hour, minute, "00") => {
            let hour = hour.parse().ok()?;
            let minute = minute.parse().ok()?;
            civil::Time::new(hour, minute, 0, 0).ok()
        }
        [hour, minute, second] if valid_time_parts(hour, minute, second) => {
            let hour = hour.parse().ok()?;
            let minute = minute.parse().ok()?;
            let second = second.parse().ok()?;
            civil::Time::new(hour, minute, second, 0).ok()
        }
        _ => None,
    }
}

/// The datetime in `input`, written `YYYY-MM-DDTHH:MM` or
/// `YYYY-MM-DDTHH:MM:SS`, such as `2026-06-12T22:00`.
///
/// ```
/// use jiff::civil;
/// use zizz::parse_date_time;
/// assert_eq!(parse_date_time("2026-12-24T08:00"), Some(civil::date(2026, 12, 24).at(8, 0, 0, 0)));
/// ```
pub fn parse_date_time(input: &str) -> Option<civil::DateTime> {
    let (date, time) = input.trim().split_once('T')?;
    let date = parse_date(date)?;
    let time = parse_clock_time(time)?;
    Some(date.to_datetime(time))
}

/// How long from `now` until a clock in `now`'s time zone next shows `target`.
pub fn until_clock_time(now: &ZonedDateTime, target: civil::Time) -> Result<Duration, jiff::Error> {
    let mut next: ZonedDateTime = when_clock_shows(now, now.date(), target)?;

    // Tomorrow's date at `target`, not now plus 24 hours. This is to check against
    // daylight savings time changes where the next day can be 23 or 25 hours long
    if next <= *now {
        next = when_clock_shows(now, now.date().tomorrow()?, target)?;
    }

    Duration::try_from(now.duration_until(&next))
}

/// How long from `now` until a clock in `now`'s time zone shows `target`,
/// or `None` if that time has passed
pub fn until_date_time(
    now: &ZonedDateTime,
    target: civil::DateTime,
) -> Result<Option<Duration>, jiff::Error> {
    let target_datetime = when_clock_shows(now, target.date(), target.time())?;

    if target_datetime <= *now {
        return Ok(None);
    }

    Duration::try_from(now.duration_until(&target_datetime)).map(Some)
}

/// When a clock in `now`'s time zone shows `target` on `date`
fn when_clock_shows(
    now: &ZonedDateTime,
    date: civil::Date,
    target: civil::Time,
) -> Result<ZonedDateTime, jiff::Error> {
    // Welcome to DST time loops, where causality goes to die

    let ambig_target = now
        .time_zone()
        .to_ambiguous_zoned_datetime(date.to_datetime(target));

    match ambig_target.offset() {
        AmbiguousOffset::Fold { .. } => {
            // Daylight saving time was invented by someone who hates programmers.

            // The target wall clock time happens twice during a fold.
            // `.earlier()` is the first occurrence before the clock falls back.
            let first = ambig_target.clone().earlier()?;

            // If the first occurrence is still in the future, zizz should wake up then.
            // Otherwise it has already passed, so wait for the second occurrence.
            if first > *now {
                Ok(first)
            } else {
                ambig_target.later()
            }
        }
        // The target wall clock time was skipped when clocks jumped forward.
        // `.compatible()` shifts forward by the gap's duration, e.g. 02:30 -> 03:30
        AmbiguousOffset::Gap { .. } => ambig_target.compatible(),
        AmbiguousOffset::Unambiguous { .. } => ambig_target.unambiguous(),
    }
}

/// Whether `part` is only ASCII digits, with a length in `lengths`
fn is_digits(part: &str, lengths: RangeInclusive<usize>) -> bool {
    lengths.contains(&part.len()) && part.chars().all(|c| c.is_ascii_digit())
}

/// Parse a date from `input`, written `YYYY-MM-DD`, such as `2026-12-24`
fn parse_date(input: &str) -> Option<civil::Date> {
    let date_parts: Vec<&str> = input.split('-').collect();

    match date_parts[..] {
        [year, month, day]
            if is_digits(year, 4..=4) && is_digits(month, 2..=2) && is_digits(day, 2..=2) =>
        {
            let year = year.parse().ok()?;
            let month = month.parse().ok()?;
            let day = day.parse().ok()?;

            civil::Date::new(year, month, day).ok()
        }
        _ => None,
    }
}

/// Check lengths and chars of time inputs
fn valid_time_parts(hour: &str, minute: &str, second: &str) -> bool {
    is_digits(hour, 1..=2) && is_digits(minute, 2..=2) && is_digits(second, 2..=2)
}

#[cfg(test)]
mod tests;
