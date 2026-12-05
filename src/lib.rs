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
}

/// Seconds in a duration such as `90`, `30s`, `5m`, or `2h`.
///
/// ```
/// assert_eq!(zizz::parse_duration("5m"), Ok(300));
/// ```
///
/// Callers must trim their inputs. No leading whitespace is allowed.
///
/// ```
/// use zizz::{parse_duration, DurationError};
///
/// assert_eq!(zizz::parse_duration(" 5m"), Err(DurationError::MissingNumber))
/// ```
pub fn parse_duration(input: &str) -> Result<u64, DurationError> {
    if input.is_empty() {
        return Err(DurationError::Empty);
    }

    let mut end = 0;
    for c in input.chars() {
        if c.is_ascii_digit() {
            end += 1;
        } else {
            break;
        }
    }

    let (digits, unit) = input.split_at(end);

    if digits.is_empty() {
        return Err(DurationError::MissingNumber);
    }

    let number = match digits.parse::<u64>() {
        Ok(n) => n,
        Err(_) => return Err(DurationError::TooLarge),
    };

    let mult = match unit.trim() {
        "" | "s" | "sec" | "secs" | "second" | "seconds" => 1,
        "m" | "min" | "mins" | "minute" | "minutes" => 60,
        "h" | "hr" | "hour" | "hours" => 3600,
        "d" | "day" | "days" => 86400,
        other => return Err(DurationError::UnknownUnit(String::from(other))),
    };

    match number.checked_mul(mult) {
        Some(result) => Ok(result),
        None => Err(DurationError::TooLarge),
    }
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
    fn parse_duration_1_h_30_m_returns_unknown_unit() {
        assert_eq!(
            parse_duration("1h30m"),
            Err(DurationError::UnknownUnit(String::from("h30m")))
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
}
