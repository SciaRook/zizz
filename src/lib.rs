const MINUTE: u64 = 60;
const HOUR: u64 = 60 * MINUTE;
const DAY: u64 = 24 * HOUR;

/// Every way a duration can fail to parse
#[derive(Debug, PartialEq)]
pub enum DurationError {
    /// The input was empty
    Empty,
    /// The input did not start with a digit
    MissingNumber,
    ///The text after the number is not a unit zizz knows
    UnknownUnit(String),
    /// The duration does not fit in a `u64` number of seconds
    TooLarge,
    /// A unit is missing
    MissingUnit,
}

fn bare_number_unit(previous: Option<u64>) -> Option<u64> {
    match previous {
        None => Some(1),
        Some(DAY) => Some(HOUR),
        Some(HOUR) => Some(MINUTE),
        Some(MINUTE) => Some(1),
        _ => None,
    }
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
    for c in duration.chars() {
        if c.is_ascii_digit() {
            end += c.len_utf8();
        } else {
            break;
        }
    }

    let (digits, after_digits) = duration.split_at(end);
    end = 0;
    for c in after_digits.chars() {
        if !c.is_ascii_digit() {
            end += c.len_utf8();
        } else {
            break;
        }
    }

    let (unit, after_unit) = after_digits.split_at(end);

    (digits, unit, after_unit)
}

/// Seconds in a duration such as `90`, `30s`, `5m`, or `2h`.
///
/// ```
/// assert_eq!(zizz::parse_duration("5m"), Ok(300));
/// ```
///
/// You are also able to parse compound durations such as `1h30m`.
/// ```
/// assert_eq!(zizz::parse_duration("1h30m"), Ok(5400));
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
        let (digits, unit, after_unit) = split_duration(rest);

        if digits.is_empty() {
            return Err(DurationError::MissingNumber);
        }

        let number = match digits.parse::<u64>() {
            Ok(n) => n,
            Err(_) => return Err(DurationError::TooLarge),
        };

        let mult = match unit.trim() {
            "" => bare_number_unit(previous).ok_or(DurationError::MissingUnit)?,
            "s" | "sec" | "secs" | "second" | "seconds" => 1,
            "m" | "min" | "mins" | "minute" | "minutes" => MINUTE,
            "h" | "hr" | "hour" | "hours" => HOUR,
            "d" | "day" | "days" => DAY,
            other => return Err(DurationError::UnknownUnit(String::from(other))),
        };

        rest = after_unit;
        previous = Some(mult);
        let seconds = number.checked_mul(mult).ok_or(DurationError::TooLarge)?;
        total = total.checked_add(seconds).ok_or(DurationError::TooLarge)?;
    }

    Ok(total)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_duration_90_ok() {
        assert_eq!(parse_duration("90"), Ok(90));
    }

    #[test]
    fn parse_duration_0_s_ok() {
        assert_eq!(parse_duration("0s"), Ok(0));
    }

    #[test]
    fn parse_duration_30_s_ok() {
        assert_eq!(parse_duration("30s"), Ok(30));
    }

    #[test]
    fn parse_duration_1_sec_ok() {
        assert_eq!(parse_duration("1sec"), Ok(1));
    }

    #[test]
    fn parse_duration_2_secs_ok() {
        assert_eq!(parse_duration("2secs"), Ok(2));
    }

    #[test]
    fn parse_duration_1_second_ok() {
        assert_eq!(parse_duration("1second"), Ok(1));
    }

    #[test]
    fn parse_duration_2_seconds_ok() {
        assert_eq!(parse_duration("2seconds"), Ok(2));
    }

    #[test]
    fn parse_duration_5_m_ok() {
        assert_eq!(parse_duration("5m"), Ok(300));
    }

    #[test]
    fn parse_duration_1_min_ok() {
        assert_eq!(parse_duration("1min"), Ok(60));
    }

    #[test]
    fn parse_duration_2_mins_ok() {
        assert_eq!(parse_duration("2mins"), Ok(120));
    }

    #[test]
    fn parse_duration_1_minute_ok() {
        assert_eq!(parse_duration("1minute"), Ok(60));
    }

    #[test]
    fn parse_duration_2_minutes_ok() {
        assert_eq!(parse_duration("2minutes"), Ok(120));
    }

    #[test]
    fn parse_duration_5_space_m_ok() {
        assert_eq!(parse_duration("5 m"), Ok(300));
    }

    #[test]
    fn parse_duration_2_h_ok() {
        assert_eq!(parse_duration("2h"), Ok(7200));
    }

    #[test]
    fn parse_duration_1_hr_ok() {
        assert_eq!(parse_duration("1hr"), Ok(3600));
    }

    #[test]
    fn parse_duration_1_hour_ok() {
        assert_eq!(parse_duration("1hour"), Ok(3600));
    }

    #[test]
    fn parse_duration_2_hours_ok() {
        assert_eq!(parse_duration("2hours"), Ok(7200));
    }

    #[test]
    fn parse_duration_5_d_ok() {
        assert_eq!(parse_duration("5d"), Ok(432000));
    }

    #[test]
    fn parse_duration_1_day_ok() {
        assert_eq!(parse_duration("1day"), Ok(86400));
    }

    #[test]
    fn parse_duration_2_days_ok() {
        assert_eq!(parse_duration("2days"), Ok(172800));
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
        assert_eq!(parse_duration("1h30"), Ok(5400));
    }

    #[test]
    fn parse_duration_1_h_30_m_ok() {
        assert_eq!(parse_duration("1h30m"), Ok(5400));
    }

    #[test]
    fn parse_duration_1_h_30_m_15_s_ok() {
        assert_eq!(parse_duration("1h30m15s"), Ok(5415));
    }

    #[test]
    fn parse_duration_1_hour_30_minutes_ok() {
        assert_eq!(parse_duration("1hour30minutes"), Ok(5400));
    }

    #[test]
    fn parse_duration_1_h_space_30_m_ok() {
        assert_eq!(parse_duration("1h 30m"), Ok(5400));
    }

    #[test]
    fn parse_duration_30_m_1_h_ok() {
        assert_eq!(parse_duration("30m1h"), Ok(5400));
    }

    #[test]
    fn parse_duration_1_h_1_h_ok() {
        assert_eq!(parse_duration("1h1h"), Ok(7200));
    }

    #[test]
    fn parse_duration_1_d_12_ok() {
        assert_eq!(parse_duration("1d12"), Ok(129600));
    }

    #[test]
    fn parse_duration_1_h_30_m_15_ok() {
        assert_eq!(parse_duration("1h30m15"), Ok(5415));
    }

    #[test]
    fn parse_duration_1_h_space_30_ok() {
        assert_eq!(parse_duration("1h 30"), Ok(5400));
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
            parse_duration("18446744073709551615s1s"),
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
    fn parse_duration_u64_max_ok() {
        assert_eq!(parse_duration("18446744073709551615"), Ok(u64::MAX));
    }

    #[test]
    fn parse_duration_u64_max_m_returns_too_large() {
        assert_eq!(
            parse_duration("18446744073709551615m"),
            Err(DurationError::TooLarge)
        );
    }

    #[test]
    fn parse_duration_5_emoji_returns_unknown_unit() {
        assert_eq!(
            parse_duration("5�"),
            Err(DurationError::UnknownUnit(String::from("�")))
        );
    }

    #[test]
    fn split_duration_returns_tuple_with_correctly_parsed_values() {
        assert_eq!(split_duration("1h30m"), ("1", "h", "30m"));
    }
}
