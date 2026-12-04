use std::num::ParseIntError;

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
}
