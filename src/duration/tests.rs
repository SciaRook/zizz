use super::*;

#[test]
fn parse_duration_valid_inputs() {
    let cases = [
        // Basic and units
        ("90", 90 * SECOND),
        ("0", 0),
        ("30", 30 * SECOND),
        ("0.0s", 0),
        ("0h0m0s", 0),
        ("0d", 0),
        ("1sec", SECOND),
        ("2secs", 2 * SECOND),
        ("1second", SECOND),
        ("2seconds", 2 * SECOND),
        ("5m", 5 * MINUTE),
        ("1min", MINUTE),
        ("2mins", 2 * MINUTE),
        ("1minute", MINUTE),
        ("2minutes", 2 * MINUTE),
        ("5 m", 5 * MINUTE),
        ("5m ", 5 * MINUTE),
        ("2h", 2 * HOUR),
        ("1hr", HOUR),
        ("1hour", HOUR),
        ("2hours", 2 * HOUR),
        ("5d", 5 * DAY),
        ("1day", DAY),
        ("2days", 2 * DAY),
        // Compound durations
        ("1h30", HOUR + 30 * MINUTE),
        ("1h30m", HOUR + 30 * MINUTE),
        ("1h30m15s", HOUR + 30 * MINUTE + 15 * SECOND),
        ("1hour30minutes", HOUR + 30 * MINUTE),
        ("1h 30m", HOUR + 30 * MINUTE),
        ("30m1h", 30 * MINUTE + HOUR),
        ("1h1h", HOUR + HOUR),
        ("1d12", DAY + 12 * HOUR),
        ("1h30m15", HOUR + 30 * MINUTE + 15 * SECOND),
        ("1h 30", HOUR + 30 * MINUTE),
        // Boundaries and decimals
        ("18446744073", 18446744073 * SECOND),
        ("1.5h", HOUR + 30 * MINUTE),
        ("1.5", 3 * SECOND / 2),
        ("0.5m", 30 * SECOND),
        (".5h", 30 * MINUTE),
        ("1.h", HOUR),
        ("2.01s", 2 * SECOND + 10_000_000),
        ("1h30.5", HOUR + 30 * MINUTE + 30 * SECOND),
        ("0.1234567891s", 123_456_789),
        ("0.0000000009s", 0),
        ("1h.5m", HOUR + 30 * SECOND),
        ("1.5h30m", HOUR + 60 * MINUTE),
    ];

    for (input, expected) in cases {
        assert_eq!(
            parse_duration(input),
            Ok(expected),
            "failed on input: {input:?}"
        );
    }
}

#[test]
fn parse_duration_errors() {
    use DurationError::*;

    let cases = [
        (" 5m", MissingNumber),
        ("", Empty),
        ("m", MissingNumber),
        ("+90", MissingNumber),
        ("5x", UnknownUnit("x".into())),
        ("5M", UnknownUnit("M".into())),
        ("5ms", UnknownUnit("ms".into())),
        ("5us", UnknownUnit("us".into())),
        ("5ns", UnknownUnit("ns".into())),
        ("5w", UnknownUnit("w".into())),
        ("5y", UnknownUnit("y".into())),
        ("30s15", MissingUnit),
        ("90 30", MissingUnit),
        ("1h30x", UnknownUnit("x".into())),
        ("5é", UnknownUnit("é".into())),
        ("18446744073s1s", TooLarge),
        ("18446744073709551616", TooLarge),
        ("18446744074", TooLarge),
        ("18446744073709551615", TooLarge),
        ("18446744073709551615m", TooLarge),
        (".", MissingNumber),
        (".h", MissingNumber),
        ("1h30.5.5m", ExtraPoint(".5m".into())),
        ("1.5.5h", ExtraPoint(".5h".into())),
        ("18446744073.8s", TooLarge),
        ("5\u{1F642}", UnknownUnit("\u{1F642}".into())),
    ];

    for (input, expected) in cases {
        assert_eq!(
            parse_duration(input),
            Err(expected),
            "failed on input: {input:?}"
        );
    }
}

#[test]
fn split_duration_valid_inputs() {
    let cases = [
        ("1h30m", ("1", "h", "30m")),
        ("1.5h30m", ("1.5", "h", "30m")),
    ];

    for (input, expected) in cases {
        assert_eq!(
            split_duration(input),
            expected,
            "failed on input: {input:?}"
        );
    }
}

#[test]
fn duration_error_messages() {
    use DurationError::*;

    let cases = [
        (Empty, "the duration is empty"),
        (MissingNumber, "expected a number"),
        (
            UnknownUnit("x".into()),
            "unknown unit \"x\", expected s, m, h or d",
        ),
        (
            UnknownUnit("x\ty".into()),
            "unknown unit \"x\\ty\", expected s, m, h or d",
        ),
        (TooLarge, "too large, the maximum is about 584 years"),
        (MissingUnit, "a number after seconds needs a unit"),
        (
            ExtraPoint(".5h".into()),
            "a number can only have one point, found \".5h\"",
        ),
    ];

    for (err, expected) in cases {
        assert_eq!(err.to_string(), expected, "failed on error: {err:?}");
    }
}
