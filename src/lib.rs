use std::num::ParseIntError;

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

/// Seconds from a bare number such as `90`
///
/// ```
/// assert_eq!(zizz::parse_seconds("90"), Ok(90));
/// ```
pub fn parse_seconds(input: &str) -> Result<u64, ParseIntError> {
    if input.starts_with("+") {
        return "+".parse::<u64>();
    }
    input.parse()
}

/// Seconds in a duration such as `90`, `30s`, `5m`, or `2h`
///
/// ```
/// assert_eq!(zizz::parse_duration("5m"), Ok(300));
/// ```
pub fn parse_duration(input: &str) -> Result<u64, DurationError> {
    if input.is_empty() {
        return Err(DurationError::Empty);
    }

    let mut end = 0;
    for char in input.chars() {
        if char.is_ascii_digit() {
            end += 1;
        } else {
            break;
        }
    }

    let (digits, unit) = input.split_at(end);

    if digits.is_empty() {
        return Err(DurationError::MissingNumber);
    }

    let number;
    let mult;
    match digits.parse::<u64>() {
        Ok(n) => {
            number = n;
            match unit.trim() {
                "" | "s" | "second" | "seconds" => mult = 1,
                "m" | "min" | "mins" => mult = 60,
                "h" | "hour" | "hours" => mult = 3600,
                "d" | "day" | "days" => mult = 86400,
                other => return Err(DurationError::UnknownUnit(String::from(other))),
            }
        }
        Err(_) => return Err(DurationError::TooLarge),
    }

    match number.checked_mul(mult) {
        Some(result) => Ok(result),
        None => Err(DurationError::TooLarge),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::num::IntErrorKind;

    #[test]
    fn parse_90_seconds_gives_ok_result() {
        assert_eq!(parse_seconds("90"), Ok(90));
    }

    #[test]
    fn parse_plus_90_seconds_gives_invalid_digit_error() {
        assert_eq!(
            parse_seconds("+90").unwrap_err().kind(),
            &IntErrorKind::InvalidDigit
        );
    }

    #[test]
    fn parse_empty_seconds_gives_empty_error() {
        assert_eq!(parse_seconds("").unwrap_err().kind(), &IntErrorKind::Empty);
    }

    #[test]
    fn parse_5m_seconds_gives_invalid_digit_error() {
        assert_eq!(
            parse_seconds("5m").unwrap_err().kind(),
            &IntErrorKind::InvalidDigit
        );
    }

    #[test]
    fn parse_absurdly_large_seconds_gives_pos_overflow_error() {
        assert_eq!(
            parse_seconds("18446744073709551616").unwrap_err().kind(),
            &IntErrorKind::PosOverflow
        );
    }

    #[test]
    fn parse_duration_90_ok() {
        assert_eq!(parse_duration("90"), Ok(90));
    }

    #[test]
    fn parse_duration_30_s_ok() {
        assert_eq!(parse_duration("30s"), Ok(30));
    }

    #[test]
    fn parse_duration_5_m_ok() {
        assert_eq!(parse_duration("5m"), Ok(300));
    }

    #[test]
    fn parse_duration_1_minute_ok() {
        assert_eq!(parse_duration("1min"), Ok(60));
    }

    #[test]
    fn parse_duration_2_minutes_ok() {
        assert_eq!(parse_duration("2mins"), Ok(120));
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
    fn parse_duration_1_hour_ok() {
        assert_eq!(parse_duration("1hour"), Ok(3600));
    }

    #[test]
    fn parse_duration_2_hours_ok() {
        assert_eq!(parse_duration("2hours"), Ok(7200));
    }

    #[test]
    fn parse_duration_0_s_ok() {
        assert_eq!(parse_duration("0s"), Ok(0));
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
    fn parse_duration_5_d_ok() {
        assert_eq!(parse_duration("5d"), Ok(432000));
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
