//! Parsing and error types for human-readable duration strings (e.g., `90`, `5m`, `1h30m`).

use std::fmt;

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

/// The unit multiplier in nanoseconds for a number written without a unit,
/// such as the `90` in `90` (seconds) or the `30` in `1h30` (minutes).
///
/// Defaults to `SECOND` when there is no preceding unit, and returns `None`
/// after `SECOND` since no smaller unit exists.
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

#[cfg(test)]
mod tests;
