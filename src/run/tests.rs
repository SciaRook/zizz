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
    use Charset::{Ascii, Unicode};

    let cases = [
        (CharsetChoice::Auto, Unicode, Unicode),
        (CharsetChoice::Auto, Ascii, Ascii),
        (CharsetChoice::Unicode, Ascii, Unicode),
        (CharsetChoice::Ascii, Unicode, Ascii),
    ];

    for (choice, guessed, expected) in cases {
        assert_eq!(
            select_charset(choice, guessed),
            expected,
            "{choice:?}, guessed {guessed:?}"
        );
    }
}

#[test]
fn guess_charset_cases() {
    use Charset::{Ascii, Unicode};

    let cases = [
        // Windows
        (true, &[][..], Ascii),
        (true, &[("WT_SESSION", "1b5e")], Unicode),
        (true, &[("TERM_PROGRAM", "vscode")], Unicode),
        (true, &[("TERM_PROGRAM", "")], Ascii),
        (true, &[("LANG", "en_US.UTF-8")], Ascii),
        // Unix
        (false, &[], Unicode),
        (false, &[("LANG", "en_US.UTF-8")], Unicode),
        (false, &[("LANG", "de_DE.utf8")], Unicode),
        (false, &[("LANG", "C")], Ascii),
        (false, &[("LC_ALL", "C"), ("LANG", "en_US.UTF-8")], Ascii),
        (false, &[("LC_ALL", ""), ("LANG", "en_US.UTF-8")], Unicode),
        (false, &[("TERM", "linux"), ("LANG", "en_US.UTF-8")], Ascii),
    ];

    for (windows, vars, expected) in cases {
        let var = |name: &str| {
            vars.iter()
                .find(|(key, _)| *key == name)
                .map(|(_, value)| value.to_string())
        };
        assert_eq!(
            guess_charset(windows, var),
            expected,
            "windows: {windows}, {vars:?}"
        );
    }
}

#[test]
fn should_draw_cases() {
    let cases = [
        (true, false, None, true),
        (true, false, Some("xterm-256color"), true),
        (false, false, None, false),
        (true, true, None, false),
        (true, false, Some("dumb"), false),
        (false, false, Some("dumb"), false),
    ];

    for (terminal, quiet, term, expected) in cases {
        assert_eq!(
            should_draw(terminal, quiet, term),
            expected,
            "terminal: {terminal}, quiet: {quiet}, TERM: {term:?}"
        );
    }
}

#[test]
fn panic_restore_cases() {
    assert_eq!(panic_restore(&Mode::Styled), "\r\x1b[K\x1b[?25h");
    assert_eq!(panic_restore(&Mode::Ansi), "\r\x1b[K\x1b[?25h");
    assert_eq!(panic_restore(&Mode::Spaces), "\n");
}
