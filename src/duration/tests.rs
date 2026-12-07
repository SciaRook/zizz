use super::*;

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
