use jiff::tz::AmbiguousOffset;
use jiff::{ZonedDateTime, civil};
use std::fmt;
use std::ops::RangeInclusive;
use std::thread;
use std::time::{Duration, Instant};

/// One second, in nanoseconds
pub const SECOND: u64 = 1_000_000_000;
/// One minute, in nanoseconds
pub const MINUTE: u64 = 60 * SECOND;
/// One hour, in nanoseconds
pub const HOUR: u64 = 60 * MINUTE;
/// One day, in nanoseconds
pub const DAY: u64 = 24 * HOUR;

/// Every way a duration can fail to parse
#[derive(Debug, PartialEq)]
pub enum DurationError {
    /// The input was empty
    Empty,
    /// There is no number where one was expected
    MissingNumber,
    ///The text after the number is not a unit zizz knows
    UnknownUnit(String),
    /// The duration does not fit in a `u64` number of nanoseconds
    TooLarge,
    /// A bare number came after seconds, no smaller unit exists for it
    MissingUnit,
    /// A number has more than one decimal point
    ExtraPoint(String),
}

impl fmt::Display for DurationError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            DurationError::Empty => write!(f, "the duration is empty"),
            DurationError::MissingNumber => write!(f, "expected a number"),
            DurationError::UnknownUnit(unit) => {
                write!(f, "unknown unit {unit:?}, expected s, m, h or d")
            }
            DurationError::TooLarge => write!(f, "too large, the maximum is about 584 years"),
            DurationError::MissingUnit => write!(f, "a number after seconds needs a unit"),
            DurationError::ExtraPoint(decimal) => {
                write!(f, "a number can only have one point, found {decimal:?}")
            }
        }
    }
}

fn bare_number_unit(previous: Option<u64>) -> Option<u64> {
    match previous {
        None => Some(SECOND),
        Some(DAY) => Some(HOUR),
        Some(HOUR) => Some(MINUTE),
        Some(MINUTE) => Some(SECOND),
        _ => None,
    }
}

/// Nanoseconds for the digits after a decimal point, such as the `5` in `1.5h`.
fn fraction_nanos(fraction: &str, mult: u64) -> u64 {
    let mut nanos: u64 = 0;
    let mut place: u64 = mult;

    for c in fraction.chars() {
        let digit = c as u64 - '0' as u64;
        place /= 10;
        nanos += digit * place;
    }

    nanos
}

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

/// Displays progress updates while `zizz` is sleeping.
pub trait Output {
    /// Updates the display with the time `remaining` before the deadline.
    fn tick(&mut self, remaining: Duration);
    /// Cleans up or finalizes the display once sleeping ends.
    fn finish(&mut self);
}

/// Sleeps until `deadline`, updating `output` at least once every `tick`.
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

/// Whether `part` is only ASCII digits, with a length in `lengths`
fn is_digits(part: &str, lengths: RangeInclusive<usize>) -> bool {
    lengths.contains(&part.len()) && part.chars().all(|c| c.is_ascii_digit())
}

/// Check lengths and chars of time inputs
fn valid_time_parts(hour: &str, minute: &str, second: &str) -> bool {
    is_digits(hour, 1..=2) && is_digits(minute, 2..=2) && is_digits(second, 2..=2)
}

/// The time of day in `input`, written `H:MM` or `HH:MM` or `HH:MM:SS`, such as `9:05` or `14:30` or `23:59:59`.
pub fn parse_clock_time(input: &str) -> Option<civil::Time> {
    let time_inputs: Vec<&str> = input.split(":").collect();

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

/// The datetime in `input`, written `YYYY-MM-DDTHH:MM` or
/// `YYYY-MM-DDTHH:MM:SS`, such as `2026-06-12T22:00`.
///
/// ```
/// use jiff::civil;
/// use zizz::parse_date_time;
/// assert_eq!(parse_date_time("2026-12-24T08:00"), Some(civil::date(2026, 12, 24).at(8, 0, 0, 0)));
/// ```
pub fn parse_date_time(input: &str) -> Option<civil::DateTime> {
    let (date, time) = input.split_once('T')?;
    let date = parse_date(date)?;
    let time = parse_clock_time(time)?;
    Some(date.to_datetime(time))
}

/// Split a duration string into its constituent parts.
///
/// # Arguments
///
/// * `duration` - The duration string to parse, such as `1h30m`.
///
/// # Returns
///
/// * (&str, &str, &str) - A tuple containing digits (`1`), unit (`h`), and after_units (`30m`).
fn split_duration(duration: &str) -> (&str, &str, &str) {
    let mut end = 0;
    let mut seen_point = false;
    for c in duration.chars() {
        if c.is_ascii_digit() {
            end += c.len_utf8();
        } else if c == '.' && !seen_point {
            seen_point = true;
            end += c.len_utf8();
        } else {
            break;
        }
    }

    let (number, after_number) = duration.split_at(end);
    end = 0;
    for c in after_number.chars() {
        if !c.is_ascii_digit() && c != '.' {
            end += c.len_utf8();
        } else {
            break;
        }
    }

    let (unit, after_unit) = after_number.split_at(end);

    (number, unit, after_unit)
}

/// Nanoseconds in a duration such as `90`, `30s`, `5m`, or `2h`.
///
/// ```
/// use zizz::MINUTE;
/// assert_eq!(zizz::parse_duration("5m"), Ok(5 * MINUTE));
/// ```
///
/// You are also able to parse compound durations such as `1h30m`.
/// ```
/// use zizz::{HOUR, MINUTE};
/// assert_eq!(zizz::parse_duration("1h30m"), Ok(HOUR + 30 * MINUTE));
/// ```
///
/// Callers must trim their inputs. No leading whitespace is allowed.
///
/// ```
/// use zizz::DurationError;
/// assert_eq!(zizz::parse_duration(" 5m"), Err(DurationError::MissingNumber))
/// ```
pub fn parse_duration(input: &str) -> Result<u64, DurationError> {
    if input.is_empty() {
        return Err(DurationError::Empty);
    }

    let mut previous: Option<u64> = None;
    let mut rest = input;
    let mut total: u64 = 0;

    while !rest.is_empty() {
        let (number, unit, after_unit) = split_duration(rest);

        if number.is_empty() || number == "." {
            return Err(DurationError::MissingNumber);
        }

        let (whole, fraction) = match number.split_once(".") {
            Some((before, after)) => (before, after),
            None => (number, ""),
        };

        let whole_number = match whole.parse::<u64>() {
            Err(_) if whole.is_empty() => 0,
            Ok(n) => n,
            Err(_) => return Err(DurationError::TooLarge),
        };

        let mult = match unit.trim() {
            "" if after_unit.starts_with('.') => {
                return Err(DurationError::ExtraPoint(String::from(after_unit)));
            }
            "" => bare_number_unit(previous).ok_or(DurationError::MissingUnit)?,
            "s" | "sec" | "secs" | "second" | "seconds" => SECOND,
            "m" | "min" | "mins" | "minute" | "minutes" => MINUTE,
            "h" | "hr" | "hour" | "hours" => HOUR,
            "d" | "day" | "days" => DAY,
            other => return Err(DurationError::UnknownUnit(String::from(other))),
        };

        rest = after_unit;
        previous = Some(mult);
        let whole_part: u64 = whole_number
            .checked_mul(mult)
            .ok_or(DurationError::TooLarge)?;
        let nanoseconds = whole_part
            .checked_add(fraction_nanos(fraction, mult))
            .ok_or(DurationError::TooLarge)?;
        total = total
            .checked_add(nanoseconds)
            .ok_or(DurationError::TooLarge)?;
    }

    Ok(total)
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
mod tests {
    use super::*;

    #[derive(Default)]
    struct Recorder {
        ticks: Vec<Duration>,
        finished: bool,
    }

    impl Output for Recorder {
        fn tick(&mut self, remaining: Duration) {
            self.ticks.push(remaining);
        }

        fn finish(&mut self) {
            self.finished = true;
        }
    }

    fn brussels(text: &str) -> ZonedDateTime {
        format!("{text}[Europe/Brussels]").parse().unwrap()
    }

    fn time(text: &str) -> civil::Time {
        text.parse().unwrap()
    }

    #[test]
    fn parse_duration_90_ok() {
        assert_eq!(parse_duration("90"), Ok(90 * SECOND));
    }

    #[test]
    fn parse_duration_0_s_ok() {
        assert_eq!(parse_duration("0s"), Ok(0));
    }

    #[test]
    fn parse_duration_30_s_ok() {
        assert_eq!(parse_duration("30s"), Ok(30 * SECOND));
    }

    #[test]
    fn parse_duration_1_sec_ok() {
        assert_eq!(parse_duration("1sec"), Ok(SECOND));
    }

    #[test]
    fn parse_duration_2_secs_ok() {
        assert_eq!(parse_duration("2secs"), Ok(2 * SECOND));
    }

    #[test]
    fn parse_duration_1_second_ok() {
        assert_eq!(parse_duration("1second"), Ok(SECOND));
    }

    #[test]
    fn parse_duration_2_seconds_ok() {
        assert_eq!(parse_duration("2seconds"), Ok(2 * SECOND));
    }

    #[test]
    fn parse_duration_5_m_ok() {
        assert_eq!(parse_duration("5m"), Ok(5 * MINUTE));
    }

    #[test]
    fn parse_duration_1_min_ok() {
        assert_eq!(parse_duration("1min"), Ok(MINUTE));
    }

    #[test]
    fn parse_duration_2_mins_ok() {
        assert_eq!(parse_duration("2mins"), Ok(2 * MINUTE));
    }

    #[test]
    fn parse_duration_1_minute_ok() {
        assert_eq!(parse_duration("1minute"), Ok(MINUTE));
    }

    #[test]
    fn parse_duration_2_minutes_ok() {
        assert_eq!(parse_duration("2minutes"), Ok(2 * MINUTE));
    }

    #[test]
    fn parse_duration_5_space_m_ok() {
        assert_eq!(parse_duration("5 m"), Ok(5 * MINUTE));
    }

    #[test]
    fn parse_duration_2_h_ok() {
        assert_eq!(parse_duration("2h"), Ok(2 * HOUR));
    }

    #[test]
    fn parse_duration_1_hr_ok() {
        assert_eq!(parse_duration("1hr"), Ok(HOUR));
    }

    #[test]
    fn parse_duration_1_hour_ok() {
        assert_eq!(parse_duration("1hour"), Ok(HOUR));
    }

    #[test]
    fn parse_duration_2_hours_ok() {
        assert_eq!(parse_duration("2hours"), Ok(2 * HOUR));
    }

    #[test]
    fn parse_duration_5_d_ok() {
        assert_eq!(parse_duration("5d"), Ok(5 * DAY));
    }

    #[test]
    fn parse_duration_1_day_ok() {
        assert_eq!(parse_duration("1day"), Ok(DAY));
    }

    #[test]
    fn parse_duration_2_days_ok() {
        assert_eq!(parse_duration("2days"), Ok(2 * DAY));
    }

    #[test]
    fn parse_duration_space_5_m_returns_missing_number() {
        assert_eq!(parse_duration(" 5m"), Err(DurationError::MissingNumber));
    }

    #[test]
    fn parse_duration_empty_returns_empty() {
        assert_eq!(parse_duration(""), Err(DurationError::Empty));
    }

    #[test]
    fn parse_duration_m_returns_missing_number() {
        assert_eq!(parse_duration("m"), Err(DurationError::MissingNumber));
    }

    #[test]
    fn parse_duration_plus_90_returns_missing_number() {
        assert_eq!(parse_duration("+90"), Err(DurationError::MissingNumber));
    }

    #[test]
    fn parse_duration_5_x_returns_unknown_unit() {
        assert_eq!(
            parse_duration("5x"),
            Err(DurationError::UnknownUnit(String::from("x")))
        );
    }

    #[test]
    fn parse_duration_5_capital_m_returns_unknown_unit() {
        assert_eq!(
            parse_duration("5M"),
            Err(DurationError::UnknownUnit(String::from("M")))
        );
    }

    #[test]
    fn parse_duration_1_h_30_ok() {
        assert_eq!(parse_duration("1h30"), Ok(HOUR + 30 * MINUTE));
    }

    #[test]
    fn parse_duration_1_h_30_m_ok() {
        assert_eq!(parse_duration("1h30m"), Ok(HOUR + 30 * MINUTE));
    }

    #[test]
    fn parse_duration_1_h_30_m_15_s_ok() {
        assert_eq!(
            parse_duration("1h30m15s"),
            Ok(HOUR + 30 * MINUTE + 15 * SECOND)
        );
    }

    #[test]
    fn parse_duration_1_hour_30_minutes_ok() {
        assert_eq!(parse_duration("1hour30minutes"), Ok(HOUR + 30 * MINUTE));
    }

    #[test]
    fn parse_duration_1_h_space_30_m_ok() {
        assert_eq!(parse_duration("1h 30m"), Ok(HOUR + 30 * MINUTE));
    }

    #[test]
    fn parse_duration_30_m_1_h_ok() {
        assert_eq!(parse_duration("30m1h"), Ok(30 * MINUTE + HOUR));
    }

    #[test]
    fn parse_duration_1_h_1_h_ok() {
        assert_eq!(parse_duration("1h1h"), Ok(HOUR + HOUR));
    }

    #[test]
    fn parse_duration_1_d_12_ok() {
        assert_eq!(parse_duration("1d12"), Ok(DAY + 12 * HOUR));
    }

    #[test]
    fn parse_duration_1_h_30_m_15_ok() {
        assert_eq!(
            parse_duration("1h30m15"),
            Ok(HOUR + 30 * MINUTE + 15 * SECOND)
        );
    }

    #[test]
    fn parse_duration_1_h_space_30_ok() {
        assert_eq!(parse_duration("1h 30"), Ok(HOUR + 30 * MINUTE));
    }

    #[test]
    fn parse_duration_30_s_15_returns_missing_unit() {
        assert_eq!(parse_duration("30s15"), Err(DurationError::MissingUnit));
    }

    #[test]
    fn parse_duration_90_space_30_returns_missing_unit() {
        assert_eq!(parse_duration("90 30"), Err(DurationError::MissingUnit));
    }

    #[test]
    fn parse_duration_1_h_30_x_returns_unknown_unit() {
        assert_eq!(
            parse_duration("1h30x"),
            Err(DurationError::UnknownUnit(String::from("x")))
        );
    }

    #[test]
    fn parse_duration_5_é_returns_unknown_unit() {
        assert_eq!(
            parse_duration("5é"),
            Err(DurationError::UnknownUnit(String::from("é")))
        );
    }

    #[test]
    fn parse_duration_u64_max_s_1_s_returns_too_large() {
        assert_eq!(
            parse_duration("18446744073s1s"),
            Err(DurationError::TooLarge)
        );
    }

    #[test]
    fn parse_duration_overflowed_returns_too_large() {
        assert_eq!(
            parse_duration("18446744073709551616"),
            Err(DurationError::TooLarge)
        );
    }

    #[test]
    fn parse_duration_max_seconds_ok() {
        assert_eq!(parse_duration("18446744073"), Ok(18446744073 * SECOND));
    }

    #[test]
    fn parse_duration_max_seconds_plus_one_returns_too_large() {
        assert_eq!(parse_duration("18446744074"), Err(DurationError::TooLarge));
    }

    #[test]
    fn parse_duration_u64_max_returns_too_large() {
        assert_eq!(
            parse_duration("18446744073709551615"),
            Err(DurationError::TooLarge)
        );
    }

    #[test]
    fn parse_duration_u64_max_m_returns_too_large() {
        assert_eq!(
            parse_duration("18446744073709551615m"),
            Err(DurationError::TooLarge)
        );
    }

    #[test]
    fn parse_duration_1_dot_5_h_ok() {
        assert_eq!(parse_duration("1.5h"), Ok(HOUR + 30 * MINUTE));
    }

    #[test]
    fn parse_duration_1_dot_5_ok() {
        assert_eq!(parse_duration("1.5"), Ok(3 * SECOND / 2));
    }

    #[test]
    fn parse_duration_0_dot_5_m_ok() {
        assert_eq!(parse_duration("0.5m"), Ok(30 * SECOND));
    }

    #[test]
    fn parse_duration_dot_5_h_ok() {
        assert_eq!(parse_duration(".5h"), Ok(30 * MINUTE));
    }

    #[test]
    fn parse_duration_1_dot_h_ok() {
        assert_eq!(parse_duration("1.h"), Ok(HOUR));
    }

    #[test]
    fn parse_duration_2_dot_01_s_ok() {
        assert_eq!(parse_duration("2.01s"), Ok(2 * SECOND + 10_000_000));
    }

    #[test]
    fn parse_duration_1_h_30_dot_5_ok() {
        assert_eq!(
            parse_duration("1h30.5"),
            Ok(HOUR + 30 * MINUTE + 30 * SECOND)
        );
    }

    #[test]
    fn parse_duration_0_dot_1234567891_s_ok() {
        assert_eq!(parse_duration("0.1234567891s"), Ok(123_456_789));
    }

    #[test]
    fn parse_duration_0_dot_0000000009s_ok() {
        assert_eq!(parse_duration("0.0000000009s"), Ok(0));
    }

    #[test]
    fn parse_duration_1_h_dot_5_m_ok() {
        assert_eq!(parse_duration("1h.5m"), Ok(HOUR + 30 * SECOND));
    }

    #[test]
    fn parse_duration_dot_returns_missing_number() {
        assert_eq!(parse_duration("."), Err(DurationError::MissingNumber));
    }

    #[test]
    fn parse_duration_dot_h_returns_missing_number() {
        assert_eq!(parse_duration(".h"), Err(DurationError::MissingNumber));
    }

    #[test]
    fn parse_duration_1_dot_5_dot_5_h_returns_extra_point() {
        assert_eq!(
            parse_duration("1.5.5h"),
            Err(DurationError::ExtraPoint(String::from(".5h")))
        );
    }

    #[test]
    fn parse_duration_max_seconds_dot_8_s_returns_too_large() {
        assert_eq!(
            parse_duration("18446744073.8s"),
            Err(DurationError::TooLarge)
        );
    }

    #[test]
    fn parse_duration_5_emoji_returns_unknown_unit() {
        assert_eq!(
            parse_duration("5\u{1F642}"),
            Err(DurationError::UnknownUnit(String::from("\u{1F642}")))
        );
    }

    #[test]
    fn split_duration_1_h_30_m_returns_tuple_with_correctly_parsed_values() {
        assert_eq!(split_duration("1h30m"), ("1", "h", "30m"));
    }

    #[test]
    fn split_duration_1_dot_5_h_30_m_returns_tuple_with_correctly_parsed_values() {
        assert_eq!(split_duration("1.5h30m"), ("1.5", "h", "30m"));
    }

    #[test]
    fn empty_message_returns_correct_output() {
        assert_eq!(DurationError::Empty.to_string(), "the duration is empty");
    }

    #[test]
    fn missing_number_message_returns_correct_output() {
        assert_eq!(
            DurationError::MissingNumber.to_string(),
            "expected a number"
        );
    }

    #[test]
    fn unknown_unit_message_quotes_the_unit() {
        assert_eq!(
            DurationError::UnknownUnit(String::from("x")).to_string(),
            "unknown unit \"x\", expected s, m, h or d"
        )
    }

    #[test]
    fn unknown_unit_message_escapes_a_tab() {
        assert_eq!(
            DurationError::UnknownUnit(String::from("x\ty")).to_string(),
            "unknown unit \"x\\ty\", expected s, m, h or d"
        );
    }

    #[test]
    fn too_large_message_returns_correct_output() {
        assert_eq!(
            DurationError::TooLarge.to_string(),
            "too large, the maximum is about 584 years"
        );
    }

    #[test]
    fn missing_unit_message_returns_correct_output() {
        assert_eq!(
            DurationError::MissingUnit.to_string(),
            "a number after seconds needs a unit"
        );
    }

    #[test]
    fn extra_point_message_returns_correct_output() {
        assert_eq!(
            DurationError::ExtraPoint(String::from(".5h")).to_string(),
            "a number can only have one point, found \".5h\""
        );
    }

    #[test]
    fn sleep_until_deadline_200_ms_tick_50_ms_takes_200_ms() {
        let start = Instant::now();
        let deadline = start + Duration::from_millis(200);
        let mut recorder = Recorder::default();
        sleep_until(deadline, Duration::from_millis(50), &mut recorder);
        let elapsed = start.elapsed();

        assert!(elapsed >= Duration::from_millis(200));
    }

    #[test]
    fn sleep_until_passed_deadline_finishes_without_ticks() {
        let deadline = Instant::now();
        let mut recorder = Recorder::default();
        sleep_until(deadline, Duration::from_millis(50), &mut recorder);

        assert!(recorder.ticks.is_empty());
        assert!(recorder.finished);
    }

    #[test]
    fn sleep_until_ticks_with_time_left_then_finishes() {
        let wait = Duration::from_millis(100);
        let deadline = Instant::now() + wait;
        let mut recorder = Recorder::default();
        sleep_until(deadline, Duration::from_millis(50), &mut recorder);

        assert!(!recorder.ticks.is_empty());
        for remaining in &recorder.ticks {
            assert!(*remaining <= wait);
        }
        assert!(recorder.finished);
    }

    #[test]
    fn largest_duration_deadline_fits_in_instant() {
        let largest = Duration::from_nanos(u64::MAX);
        assert!(Instant::now().checked_add(largest).is_some());
    }

    #[test]
    fn wait_from_10_until_14_30_7_dec_2026() {
        let now = brussels("2026-12-07T10:00");
        assert_eq!(
            until_clock_time(&now, time("14:30")).unwrap(),
            Duration::from_secs(4 * 3600 + 30 * 60)
        )
    }

    #[test]
    fn wait_from_15_until_14_30_7_dec_2026() {
        let now = brussels("2026-12-07T15:00");
        assert_eq!(
            until_clock_time(&now, time("14:30")).unwrap(),
            Duration::from_secs(23 * 3600 + 30 * 60)
        )
    }

    #[test]
    fn wait_from_14_30_until_14_30_7_dec_2026() {
        let now = brussels("2026-12-07T14:30");
        assert_eq!(
            until_clock_time(&now, time("14:30")).unwrap(),
            Duration::from_secs(24 * 3600)
        )
    }

    #[test]
    fn wait_from_15_until_14_30_dst_forward_adjustment() {
        let now = brussels("2026-03-28T15:00");
        assert_eq!(
            until_clock_time(&now, time("14:30")).unwrap(),
            Duration::from_secs(22 * 3600 + 30 * 60)
        )
    }

    #[test]
    fn wait_from_15_until_14_30_dst_backward_adjustment() {
        let now = brussels("2026-10-24T15:00");
        assert_eq!(
            until_clock_time(&now, time("14:30")).unwrap(),
            Duration::from_secs(24 * 3600 + 30 * 60)
        )
    }

    #[test]
    fn clock_times_that_parse() {
        for input in [
            ["14:30", "14:30"],
            ["9:05", "09:05"],
            ["00:00", "00:00"],
            ["23:59", "23:59"],
            ["14:30:00", "14:30:00"],
            ["14:13:15", "14:13:15"],
            ["9:05:59", "09:05:59"],
            ["23:59:59", "23:59:59"],
        ] {
            assert_eq!(
                parse_clock_time(input[0]),
                Some(time(input[1])),
                "input: {input:?}"
            );
        }
    }

    #[test]
    fn clock_times_that_do_not_parse() {
        for input in [
            "24:00",
            "14:60",
            "14:5",
            "1430",
            "014:50",
            "23:200",
            "14:005",
            ":",
            "+10:00",
            "+1:30",
            "1:+3",
            "-0:30",
            "14:30:60",
            "14:30:100",
            "14::15",
            "14:30:+15",
            "14:30:-15",
            "14:30:5",
            "14:30:005",
            "14:30:",
            "14:30:15:00",
            "",
            "\u{0665}:30",
        ] {
            assert_eq!(parse_clock_time(input), None, "input: {input:?}");
        }
    }

    #[test]
    fn fold_from_before_both_passes() {
        let now = brussels("2026-10-25T01:50+02:00");
        assert_eq!(
            until_clock_time(&now, time("02:30")).unwrap(),
            Duration::from_secs(40 * 60)
        );
    }

    #[test]
    fn fold_from_first_pass_after_target_time() {
        let now = brussels("2026-10-25T02:45+02:00");
        assert_eq!(
            until_clock_time(&now, time("02:30")).unwrap(),
            Duration::from_secs(45 * 60)
        );
    }

    #[test]
    fn fold_from_second_pass_before_target_time() {
        let now = brussels("2026-10-25T02:15+01:00");
        assert_eq!(
            until_clock_time(&now, time("02:30")).unwrap(),
            Duration::from_secs(15 * 60)
        );
    }

    #[test]
    fn fold_from_after_both_passes() {
        let now = brussels("2026-10-25T02:45+01:00");
        assert_eq!(
            until_clock_time(&now, time("02:30")).unwrap(),
            Duration::from_secs(23 * 3600 + 45 * 60)
        );
    }

    #[test]
    fn fold_from_precisely_first_pass() {
        let now = brussels("2026-10-25T02:30+02:00");
        assert_eq!(
            until_clock_time(&now, time("02:30")).unwrap(),
            Duration::from_secs(3600)
        );
    }

    #[test]
    fn gap_before_jump_wakes_at_03_30() {
        let now = brussels("2026-03-29T01:50+01:00");
        assert_eq!(
            until_clock_time(&now, time("02:30")).unwrap(),
            Duration::from_secs(40 * 60)
        );
    }

    // Because Lord Howe Island wants to be sooooo special zizz has to test this edge case too
    #[test]
    fn fold_30_min_lord_howe_timezone() {
        let now = "2027-04-04T01:50+11:00[Australia/Lord_Howe]"
            .parse()
            .unwrap();
        assert_eq!(
            until_clock_time(&now, time("01:45")).unwrap(),
            Duration::from_secs(25 * 60)
        );
    }

    #[test]
    fn date_times_that_parse() {
        for input in [
            ("2026-12-24T08:00", civil::date(2026, 12, 24).at(8, 0, 0, 0)),
            ("2026-12-24T8:00", civil::date(2026, 12, 24).at(8, 0, 0, 0)),
            (
                "2026-12-24T08:30",
                civil::date(2026, 12, 24).at(8, 30, 0, 0),
            ),
            (
                "2026-12-24T08:30:15",
                civil::date(2026, 12, 24).at(8, 30, 15, 0),
            ),
            ("2028-02-29T08:00", civil::date(2028, 2, 29).at(8, 0, 0, 0)),
        ] {
            assert_eq!(parse_date_time(input.0), Some(input.1), "input: {input:?}");
        }
    }

    #[test]
    fn date_times_that_do_not_parse() {
        for input in [
            "2026-12-2408:00",
            "2026-12-24 08:00",
            "2026-12-24t08:00",
            "2026-12-24TT08:00",
            "20262-12-24T08:00",
            "226-12-24T08:00",
            "26-12-24T08:00",
            "6-12-24T08:00",
            "0-12-24T08:00",
            "2026-1-24T08:00",
            "2026-13-24T08:00",
            "2026-00-24T08:00",
            "2026-12-4T08:00",
            "2026-12-32T08:00",
            "2026-12-00T08:00",
            "+2026-12-24T08:00",
            "2026-+12-24T08:00",
            "2026-12-+24T08:00",
            "2026-12s24T08:00",
            "2026-02-29T08:00",
            "2026-12-24T",
            "2026-12-24T24:00",
            "2026-12-24T08:00+01:00",
            "2026-12-24T08:00Z",
            "2026-12-24T25:00",
            "2026-12-24T08:60",
            "2026-12-24T-08:00",
            "2026-12-24T+08:00",
            "02026-12-24T08:00",
            "2026-012-24T08:00",
            "2026-12-024T08:00",
        ] {
            assert_eq!(parse_date_time(input), None, "input: {input:?}");
        }
    }

    #[test]
    fn until_future_date_time() {
        let now = brussels("2026-12-07T10:00");
        assert_eq!(
            until_date_time(&now, civil::date(2026, 12, 24).at(8, 0, 0, 0)).unwrap(),
            Some(Duration::from_secs((16 * 24 + 22) * 3600))
        );
    }

    #[test]
    fn until_past_date_time() {
        let now = brussels("2026-12-07T10:00");
        assert_eq!(
            until_date_time(&now, civil::date(2026, 12, 7).at(9, 0, 0, 0)).unwrap(),
            None
        );
    }

    #[test]
    fn until_now_date_time() {
        let now = brussels("2026-12-07T10:00");
        assert_eq!(
            until_date_time(&now, civil::date(2026, 12, 7).at(10, 0, 0, 0)).unwrap(),
            None
        );
    }

    #[test]
    fn countdown_text_rounds_up() {
        assert_eq!(countdown_text(Duration::from_millis(4200)), "5s left");
    }

    #[test]
    fn countdown_text_whole_second() {
        assert_eq!(countdown_text(Duration::from_secs(3)), "3s left");
    }

    #[test]
    fn countdown_text_min_shows_1_s() {
        assert_eq!(countdown_text(Duration::from_nanos(1)), "1s left");
    }

    #[test]
    fn ticks_count_down_while_sleeping() {
        let mut recorder = Recorder::default();
        let deadline = Instant::now() + Duration::from_millis(200);

        sleep_until(deadline, Duration::from_millis(50), &mut recorder);

        assert!(
            recorder.ticks.len() >= 2,
            "expected multiple ticks, got {:?}",
            recorder.ticks
        );
        assert!(recorder.ticks.windows(2).all(|pair| pair[0] > pair[1]));
        assert!(recorder.finished);
    }
}
