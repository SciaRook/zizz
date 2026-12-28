use super::*;
use clap::error::ErrorKind;
use zizz::{HOUR, MINUTE, SECOND};

/// Builds an argument list the way `env::args` would
fn argv(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| (*s).to_string()).collect()
}

#[test]
fn parse_valid_commands() {
    use ColorChoice::*;
    use Command::*;
    use DurationError::*;
    use Format::*;
    use Style::*;
    use Wait::*;

    let look = Look::default();
    let always = Look {
        color: Some(Always),
        ..look
    };
    let never = Look {
        color: Some(Never),
        ..look
    };
    let bar = Look {
        style: Some(Bar),
        ..look
    };
    let spinner = Look {
        style: Some(Spinner),
        ..look
    };
    let clock = Look {
        format: Some(Clock),
        ..look
    };
    let ascii = Look {
        charset: Some(CharsetChoice::Ascii),
        ..look
    };
    let quiet = Look {
        quiet: Some(true),
        ..look
    };
    let quiet_bar = Look {
        quiet: Some(true),
        style: Some(Bar),
        ..look
    };
    let not_quiet = Look {
        quiet: Some(false),
        ..look
    };

    let cases = [
        // Durations
        (&["zizz", "90"][..], Sleep(For(90 * SECOND), look)),
        (&["zizz", " 90 "], Sleep(For(90 * SECOND), look)),
        (&["zizz", "5m"], Sleep(For(5 * MINUTE), look)),
        (
            &["zizz", "18446744073"],
            Sleep(For(18446744073 * SECOND), look),
        ),
        (&["zizz", "1h30m"], Sleep(For(HOUR + 30 * MINUTE), look)),
        (&["zizz", "1.5h"], Sleep(For(HOUR + 30 * MINUTE), look)),
        // Clock times
        (
            &["zizz", "14:30"],
            Sleep(Until(civil::time(14, 30, 0, 0)), look),
        ),
        (
            &["zizz", " 14:30 "],
            Sleep(Until(civil::time(14, 30, 0, 0)), look),
        ),
        // Datetimes
        (
            &["zizz", "2026-12-24T08:00"],
            Sleep(
                UntilDateTime(civil::date(2026, 12, 24).at(8, 0, 0, 0)),
                look,
            ),
        ),
        // Color options
        (
            &["zizz", "--color", "auto", "5m"],
            Sleep(
                For(5 * MINUTE),
                Look {
                    color: Some(Auto),
                    ..look
                },
            ),
        ),
        (
            &["zizz", "--color=always", "5m"],
            Sleep(For(5 * MINUTE), always),
        ),
        (
            &["zizz", "5m", "--color", "never"],
            Sleep(For(5 * MINUTE), never),
        ),
        (
            &["zizz", "--color=ALWAYS", "5m"],
            Sleep(For(5 * MINUTE), always),
        ),
        // Dry runs
        (&["zizz", "--dry-run", "5m"], DryRun(For(5 * MINUTE))),
        (&["zizz", "5m", "--dry-run"], DryRun(For(5 * MINUTE))),
        (&["zizz", "-n", "5m"], DryRun(For(5 * MINUTE))),
        (
            &["zizz", "--dry-run", "--color=always", "5m"],
            DryRun(For(5 * MINUTE)),
        ),
        (
            &["zizz", "--dry-run", "14:30"],
            DryRun(Until(civil::time(14, 30, 0, 0))),
        ),
        (
            &["zizz", "--dry-run", "2026-12-24T08:00:00"],
            DryRun(UntilDateTime(civil::date(2026, 12, 24).at(8, 0, 0, 0))),
        ),
        // Domain validation errors
        (
            &["zizz", "--", "-90"],
            InvalidDuration("-90".into(), MissingNumber),
        ),
        (
            &["zizz", " 5x "],
            InvalidDuration("5x".into(), UnknownUnit("x".into())),
        ),
        (&["zizz", ""], InvalidDuration(String::new(), Empty)),
        (
            &["zizz", "18446744073709551616"],
            InvalidDuration("18446744073709551616".into(), TooLarge),
        ),
        (
            &["zizz", "--dry-run", "5x"],
            InvalidDuration("5x".into(), UnknownUnit("x".into())),
        ),
        (
            &["zizz", "5T"],
            InvalidDuration("5T".into(), UnknownUnit("T".into())),
        ),
        (&["zizz", "25:00"], InvalidClockTime("25:00".into())),
        (&["zizz", "1h:30"], InvalidClockTime("1h:30".into())),
        (
            &["zizz", "2026-13-24T08:00"],
            InvalidDateTime("2026-13-24T08:00".into()),
        ),
        (
            &["zizz", "2026-12-24T"],
            InvalidDateTime("2026-12-24T".into()),
        ),
        (
            &["zizz", "2026-12-24t08:00"],
            InvalidDateTime("2026-12-24t08:00".into()),
        ),
        (&["zizz", "14:30T"], InvalidDateTime("14:30T".into())),
        (
            &["zizz", "--style", "bar", "5m"],
            Sleep(For(5 * MINUTE), bar),
        ),
        (
            &["zizz", "--style", "spinner", "5m"],
            Sleep(For(5 * MINUTE), spinner),
        ),
        (
            &["zizz", "--format", "clock", "5m"],
            Sleep(For(5 * MINUTE), clock),
        ),
        (
            &["zizz", "--format=SECONDS", "--style=bar", "5m"],
            Sleep(
                For(5 * MINUTE),
                Look {
                    format: Some(Seconds),
                    ..bar
                },
            ),
        ),
        (
            &["zizz", "--charset=ascii", "5m"],
            Sleep(For(5 * MINUTE), ascii),
        ),
        (&["zizz", "-q", "5m"], Sleep(For(5 * MINUTE), quiet)),
        (&["zizz", "--quiet", "5m"], Sleep(For(5 * MINUTE), quiet)),
        (
            &["zizz", "-q", "--style", "bar", "5m"],
            Sleep(For(5 * MINUTE), quiet_bar),
        ),
        (&["zizz", "-qn", "5m"], DryRun(For(5 * MINUTE))),
        (
            &["zizz", "--no-quiet", "5m"],
            Sleep(For(5 * MINUTE), not_quiet),
        ),
        (
            &["zizz", "-q", "--no-quiet", "5m"],
            Sleep(For(5 * MINUTE), not_quiet),
        ),
        (
            &["zizz", "--no-quiet", "-q", "5m"],
            Sleep(For(5 * MINUTE), quiet),
        ),
    ];

    for (args, expected) in cases {
        assert_eq!(parse(&argv(args)).unwrap(), expected, "args: {args:?}");
    }
}

#[test]
fn parse_clap_errors() {
    use ErrorKind::*;

    let cases = [
        (&["zizz", "--version"][..], DisplayVersion),
        (&["zizz", "-V"], DisplayVersion),
        (&["zizz", "--version", "5m"], DisplayVersion),
        (&["zizz", "--help"], DisplayHelp),
        (&["zizz", "-h"], DisplayHelp),
        (&["zizz", "--help"], DisplayHelp),
        (&["zizz"], MissingRequiredArgument),
        (&["zizz", "--dry-run"], MissingRequiredArgument),
        (&["zizz", "--color=always"], MissingRequiredArgument),
        (&["zizz", "--color", "5m"], InvalidValue),
        (&["zizz", "--color=sometimes", "5m"], InvalidValue),
        (&["zizz", "-90"], UnknownArgument),
        (&["zizz", "1", "2"], UnknownArgument),
        (&["zizz", "--dry-run", "5m", "6m"], UnknownArgument),
        (&["zizz", "-d", "5m"], UnknownArgument),
        (&["zizz", "--style=wobble", "5m"], InvalidValue),
        (&["zizz", "--format=minutes", "5m"], InvalidValue),
        (&["zizz", "--charset=utf8", "5m"], InvalidValue),
    ];

    for (args, expected_kind) in cases {
        assert_eq!(
            parse(&argv(args)).unwrap_err().kind(),
            expected_kind,
            "args: {args:?}"
        );
    }
}

#[test]
fn format_converts_to_time_format() {
    let cases = [
        (Format::Human, TimeFormat::Human),
        (Format::Clock, TimeFormat::Clock),
        (Format::Seconds, TimeFormat::Seconds),
    ];

    for (format, expected) in cases {
        assert_eq!(TimeFormat::from(format), expected);
    }
}

#[test]
fn cli_definition_is_valid() {
    use clap::CommandFactory;
    Cli::command().debug_assert();
}
