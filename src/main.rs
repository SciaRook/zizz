use clap::Parser;
use jiff::{ZonedDateTime, civil};
use std::env;
use std::process::ExitCode;
use std::time::{Duration, Instant};
use zizz::{
    Countdown, DurationError, parse_clock_time, parse_date_time, parse_duration, sleep_until,
    until_clock_time, until_date_time,
};

/// How often zizz wakes up while sleeping
const TICK: Duration = Duration::from_millis(50);

#[derive(Debug, PartialEq)]
enum Wait {
    /// A number of nanoseconds, from `zizz 5m`
    For(u64),
    /// A given date/time, from `zizz 14:30`
    Until(civil::Time),
    /// A given datetime, from `zizz 2026-07-12T10:00`
    UntilDateTime(civil::DateTime),
}

#[derive(Debug, PartialEq)]
enum Command {
    DryRun(Wait),
    Sleep(Wait),
    InvalidDuration(String, DurationError),
    InvalidClockTime(String),
    InvalidDateTime(String),
}

/// Sleep for a duration, until a clock time, or until a date and time
#[derive(Parser)]
#[command(
    version,
    bin_name = "zizz",
    after_help = "Examples:\n  zizz 90\n  zizz 1h30m\n  zizz 14:30\n  zizz --dry-run 2026-12-24T08:00"
)]
struct Cli {
    /// Print what zizz would wait for, without waiting
    #[arg(short = 'n', long)]
    dry_run: bool,

    /// A duration (5m), a clock time (14:30) or a date and time (2026-12-24T08:00)
    wait: String,
}

/// The command for a clock time argument, or why it is invalid
fn parse_clock_wait(arg: &str) -> Result<Wait, Command> {
    let time_val = arg.trim();
    parse_clock_time(time_val)
        .map(Wait::Until)
        .ok_or_else(|| Command::InvalidClockTime(time_val.to_string()))
}

/// The command for a duration argument, or why it is invalid
fn parse_duration_wait(arg: &str) -> Result<Wait, Command> {
    let time_val = arg.trim();
    parse_duration(time_val)
        .map(Wait::For)
        .map_err(|error| Command::InvalidDuration(time_val.to_string(), error))
}

/// The command for a datetime argument, or why it is invalid
fn parse_date_time_wait(arg: &str) -> Result<Wait, Command> {
    let datetime_val = arg.trim();
    parse_date_time(datetime_val)
        .map(Wait::UntilDateTime)
        .ok_or_else(|| Command::InvalidDateTime(datetime_val.to_string()))
}

/// The command for what to wait for
fn wait_command(arg: &str, dry_run: bool) -> Command {
    let parsed = if arg.contains('T') && (arg.contains('-') || arg.contains(':')) {
        parse_date_time_wait(arg)
    } else if arg.contains(':') {
        parse_clock_wait(arg)
    } else {
        parse_duration_wait(arg)
    };

    match parsed {
        Ok(wait) if dry_run => Command::DryRun(wait),
        Ok(wait) => Command::Sleep(wait),
        Err(err) => err,
    }
}

/// Decides what zizz should do with its arguments
fn command(args: &[String]) -> Result<Command, clap::Error> {
    Cli::try_parse_from(args).map(|cli| wait_command(&cli.wait, cli.dry_run))
}

/// The line zizz prints for a valid duration
fn describe(wait: &Wait) -> String {
    match wait {
        Wait::For(nanos) => {
            format!("would sleep for {:?}", Duration::from_nanos(*nanos))
        }
        Wait::Until(time) => {
            format!("would sleep until {time}")
        }
        Wait::UntilDateTime(datetime) => {
            format!("would sleep until {datetime}")
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().collect();

    let cmd = match command(&args) {
        Ok(cmd) => cmd,
        Err(error) => {
            let _ = error.print();
            return ExitCode::from(error.exit_code() as u8);
        }
    };

    let mut output = Countdown::default();
    match cmd {
        Command::DryRun(wait) => {
            println!("{}", describe(&wait));
            ExitCode::SUCCESS
        }
        Command::Sleep(Wait::For(nanos)) => {
            let deadline = Instant::now() + Duration::from_nanos(nanos);
            sleep_until(deadline, TICK, &mut output);
            ExitCode::SUCCESS
        }
        Command::Sleep(Wait::Until(time)) => match until_clock_time(&ZonedDateTime::now(), time) {
            Ok(wait) => {
                sleep_until(Instant::now() + wait, TICK, &mut output);
                ExitCode::SUCCESS
            }
            Err(error) => {
                eprintln!("zizz: {error}");
                ExitCode::FAILURE
            }
        },
        Command::Sleep(Wait::UntilDateTime(date_time)) => {
            match until_date_time(&ZonedDateTime::now(), date_time) {
                Ok(Some(wait)) => {
                    sleep_until(Instant::now() + wait, TICK, &mut output);
                    ExitCode::SUCCESS
                }
                Ok(None) => {
                    eprintln!("zizz: {date_time} has already passed");
                    ExitCode::FAILURE
                }
                Err(_) => {
                    // Past dates return `Ok(None)`, `Err` only happens when `target` overflows jiff's max timestamp at the end of year 9999
                    eprintln!("zizz: {date_time} is too far in the future");
                    ExitCode::FAILURE
                }
            }
        }
        Command::InvalidDuration(input, error) => {
            eprintln!("zizz: invalid duration {input:?}: {error}");
            ExitCode::from(2)
        }
        Command::InvalidClockTime(input) => {
            eprintln!("zizz: invalid clock time {input:?}, expected H:MM or H:MM:SS");
            ExitCode::from(2)
        }
        Command::InvalidDateTime(date_time) => {
            eprintln!(
                "zizz: invalid date and time {date_time:?}, expected YYYY-MM-DDTH:MM or YYYY-MM-DDTH:MM:SS"
            );
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::error::ErrorKind;
    use zizz::{HOUR, MINUTE, SECOND};

    /// Builds an argument list the way `env::args` would
    fn argv(items: &[&str]) -> Vec<String> {
        let mut args = Vec::new();
        for item in items {
            args.push(item.to_string());
        }
        args
    }

    #[test]
    fn version_flag_returns_display_version() {
        assert_eq!(
            command(&argv(&["zizz", "--version"])).unwrap_err().kind(),
            ErrorKind::DisplayVersion
        );
        assert_eq!(
            command(&argv(&["zizz", "-V"])).unwrap_err().kind(),
            ErrorKind::DisplayVersion
        );
    }

    #[test]
    fn bare_seconds() {
        assert_eq!(
            command(&argv(&["zizz", "90"])).unwrap(),
            Command::Sleep(Wait::For(90 * SECOND))
        );
    }

    #[test]
    fn seconds_with_surrounding_whitespace() {
        assert_eq!(
            command(&argv(&["zizz", " 90 "])).unwrap(),
            Command::Sleep(Wait::For(90 * SECOND))
        );
    }

    #[test]
    fn unit_suffix_gives_expected_output() {
        assert_eq!(
            command(&argv(&["zizz", "5m"])).unwrap(),
            Command::Sleep(Wait::For(5 * MINUTE))
        );
    }

    #[test]
    fn dash_duration_returns_unknown_argument() {
        assert_eq!(
            command(&argv(&["zizz", "-90"])).unwrap_err().kind(),
            ErrorKind::UnknownArgument
        );
    }

    #[test]
    fn negative_duration_returns_invalid_duration() {
        assert_eq!(
            command(&argv(&["zizz", "--", "-90"])).unwrap(),
            Command::InvalidDuration(String::from("-90"), DurationError::MissingNumber)
        );
    }

    #[test]
    fn invalid_duration_error_strips_whitespace() {
        assert_eq!(
            command(&argv(&["zizz", " 5x "])).unwrap(),
            Command::InvalidDuration(
                String::from("5x"),
                DurationError::UnknownUnit(String::from("x"))
            )
        );
    }

    #[test]
    fn empty_operand_is_invalid() {
        assert_eq!(
            command(&argv(&["zizz", ""])).unwrap(),
            Command::InvalidDuration(String::new(), DurationError::Empty)
        );
    }

    #[test]
    fn too_large_for_u64_is_invalid() {
        assert_eq!(
            command(&argv(&["zizz", "18446744073709551616"])).unwrap(),
            Command::InvalidDuration(
                String::from("18446744073709551616"),
                DurationError::TooLarge
            )
        );
    }

    #[test]
    fn max_seconds_value_is_valid() {
        assert_eq!(
            command(&argv(&["zizz", "18446744073"])).unwrap(),
            Command::Sleep(Wait::For(18446744073 * SECOND))
        );
    }

    #[test]
    fn compound_duration_is_valid() {
        assert_eq!(
            command(&argv(&["zizz", "1h30m"])).unwrap(),
            Command::Sleep(Wait::For(HOUR + 30 * MINUTE))
        );
    }

    #[test]
    fn decimalised_duration_is_valid() {
        assert_eq!(
            command(&argv(&["zizz", "1.5h"])).unwrap(),
            Command::Sleep(Wait::For(HOUR + 30 * MINUTE))
        );
    }

    #[test]
    fn no_operand_returns_missing_required_argument() {
        assert_eq!(
            command(&argv(&["zizz"])).unwrap_err().kind(),
            ErrorKind::MissingRequiredArgument
        );
    }

    #[test]
    fn two_operands_returns_unknown_argument() {
        assert_eq!(
            command(&argv(&["zizz", "1", "2"])).unwrap_err().kind(),
            ErrorKind::UnknownArgument
        );
    }

    #[test]
    fn describe_wait_for_formats_line() {
        assert_eq!(describe(&Wait::For(90 * SECOND)), "would sleep for 90s");
    }

    #[test]
    fn help_flag_returns_display_help() {
        assert_eq!(
            command(&argv(&["zizz", "--help"])).unwrap_err().kind(),
            ErrorKind::DisplayHelp
        );
        assert_eq!(
            command(&argv(&["zizz", "-h"])).unwrap_err().kind(),
            ErrorKind::DisplayHelp
        );
    }

    #[test]
    fn dry_run_5_m_ok() {
        assert_eq!(
            command(&argv(&["zizz", "--dry-run", "5m"])).unwrap(),
            Command::DryRun(Wait::For(5 * MINUTE))
        );
    }

    #[test]
    fn dry_run_5_x_returns_invalid_duration() {
        assert_eq!(
            command(&argv(&["zizz", "--dry-run", "5x"])).unwrap(),
            Command::InvalidDuration(
                String::from("5x"),
                DurationError::UnknownUnit(String::from("x"))
            )
        );
    }

    #[test]
    fn dry_run_5_m_6_m_returns_unknown_argument() {
        assert_eq!(
            command(&argv(&["zizz", "--dry-run", "5m", "6m"]))
                .unwrap_err()
                .kind(),
            ErrorKind::UnknownArgument
        );
    }

    #[test]
    fn version_5m_returns_display_version() {
        assert_eq!(
            command(&argv(&["zizz", "--version", "5m"]))
                .unwrap_err()
                .kind(),
            ErrorKind::DisplayVersion
        );
    }

    #[test]
    fn dry_run_with_no_duration_returns_missing_required_argument() {
        assert_eq!(
            command(&argv(&["zizz", "--dry-run"])).unwrap_err().kind(),
            ErrorKind::MissingRequiredArgument
        );
    }

    #[test]
    fn wait_until_14_30_ok() {
        assert_eq!(
            command(&argv(&["zizz", "14:30"])).unwrap(),
            Command::Sleep(Wait::Until(civil::time(14, 30, 0, 0)))
        );
    }

    #[test]
    fn dry_run_wait_until_14_30_ok() {
        assert_eq!(
            command(&argv(&["zizz", "--dry-run", "14:30"])).unwrap(),
            Command::DryRun(Wait::Until(civil::time(14, 30, 0, 0)))
        );
    }

    #[test]
    fn wait_until_space_14_30_space_ok() {
        assert_eq!(
            command(&argv(&["zizz", " 14:30 "])).unwrap(),
            Command::Sleep(Wait::Until(civil::time(14, 30, 0, 0)))
        );
    }

    #[test]
    fn wait_until_25_00_returns_invalid_clock_time() {
        assert_eq!(
            command(&argv(&["zizz", "25:00"])).unwrap(),
            Command::InvalidClockTime(String::from("25:00"))
        );
    }

    #[test]
    fn wait_until_1_h_30_returns_invalid_clock_time() {
        assert_eq!(
            command(&argv(&["zizz", "1h:30"])).unwrap(),
            Command::InvalidClockTime(String::from("1h:30"))
        );
    }

    #[test]
    fn describe_wait_until_formats_line() {
        assert_eq!(
            describe(&Wait::Until(civil::time(14, 30, 0, 0))),
            "would sleep until 14:30:00"
        );
    }

    #[test]
    fn sleep_until_date_time_ok() {
        assert_eq!(
            command(&argv(&["zizz", "2026-12-24T08:00"])).unwrap(),
            Command::Sleep(Wait::UntilDateTime(
                civil::date(2026, 12, 24).at(8, 0, 0, 0)
            ))
        );
    }

    #[test]
    fn dry_run_wait_until_date_time() {
        assert_eq!(
            command(&argv(&["zizz", "--dry-run", "2026-12-24T08:00:00"])).unwrap(),
            Command::DryRun(Wait::UntilDateTime(
                civil::date(2026, 12, 24).at(8, 0, 0, 0)
            ))
        );
    }

    #[test]
    fn wait_until_impossible_date_time_returns_invalid_date_time() {
        assert_eq!(
            command(&argv(&["zizz", "2026-13-24T08:00"])).unwrap(),
            Command::InvalidDateTime(String::from("2026-13-24T08:00"))
        );
    }

    #[test]
    fn describe_wait_until_date_time_formats_line() {
        assert_eq!(
            describe(&Wait::UntilDateTime(
                civil::date(2026, 12, 24).at(8, 0, 0, 0)
            )),
            "would sleep until 2026-12-24T08:00:00"
        );
    }

    #[test]
    fn uppercase_t_unit_returns_unknown_unit() {
        assert_eq!(
            command(&argv(&["zizz", "5T"])).unwrap(),
            Command::InvalidDuration(
                String::from("5T"),
                DurationError::UnknownUnit(String::from("T"))
            )
        );
    }

    #[test]
    fn running_dash_n_5_m_ok() {
        assert_eq!(
            command(&argv(&["zizz", "-n", "5m"])).unwrap(),
            Command::DryRun(Wait::For(5 * MINUTE))
        );
    }

    #[test]
    fn running_5_m_dry_run_ok() {
        assert_eq!(
            command(&argv(&["zizz", "5m", "--dry-run"])).unwrap(),
            Command::DryRun(Wait::For(5 * MINUTE))
        );
    }

    #[test]
    fn running_dash_d_5_m_returns_unknown_argument() {
        assert_eq!(
            command(&argv(&["zizz", "-d", "5m"])).unwrap_err().kind(),
            ErrorKind::UnknownArgument
        );
    }
}
