use super::*;
use jiff::civil;
use zizz::SECOND;

#[test]
fn describe_formats_wait_variants() {
    let cases = [
        (Wait::For(90 * SECOND), "would sleep for 90s"),
        (
            Wait::Until(civil::time(14, 30, 0, 0)),
            "would sleep until 14:30:00",
        ),
        (
            Wait::UntilDateTime(civil::date(2026, 12, 24).at(8, 0, 0, 0)),
            "would sleep until 2026-12-24T08:00:00",
        ),
    ];

    for (wait, expected) in cases {
        assert_eq!(describe(&wait), expected, "wait: {wait:?}");
    }
}

#[test]
fn select_mode_precedence() {
    use ColorChoice::*;
    use Mode::*;

    let cases = [
        // Auto respects NO_COLOR when escapes are available
        (Auto, true, false, Styled),
        (Auto, true, true, Ansi),
        // Always overrides NO_COLOR when escapes are available
        (Always, true, false, Styled),
        (Always, true, true, Styled),
        // Never disables styling even without NO_COLOR
        (Never, true, false, Ansi),
        (Never, true, true, Ansi),
        // Unavailable escpes always fall back to Spaces
        (Auto, false, false, Spaces),
        (Auto, false, true, Spaces),
        (Always, false, false, Spaces),
        (Always, false, true, Spaces),
        (Never, false, false, Spaces),
        (Never, false, true, Spaces),
    ];

    for (color, escapes, no_color, expected) in cases {
        assert_eq!(
            select_mode(color, escapes, no_color),
            expected,
            "color: {color:?}, escapes: {escapes}, no_color: {no_color}"
        );
    }
}

#[test]
fn select_charset_cases() {
    assert_eq!(select_charset(CharsetChoice::Auto), Charset::Unicode);
    assert_eq!(select_charset(CharsetChoice::Unicode), Charset::Unicode);
    assert_eq!(select_charset(CharsetChoice::Ascii), Charset::Ascii);
}
