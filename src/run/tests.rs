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
