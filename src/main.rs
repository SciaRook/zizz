use jiff::{ZonedDateTime, civil};
use std::env;
use std::process::ExitCode;
use std::time::{Duration, Instant};
use zizz::{DurationError, parse_duration, sleep_until};

/// How often zizz wakes up while sleeping
const TICK: Duration = Duration::from_millis(50);
const USAGE: &str = "usage: zizz [--dry-run] <duration>";

#[derive(Debug, PartialEq)]
enum Command {
    Version,
    DryRun(u64),
    Sleep(u64),
    Usage,
    InvalidDuration(String, DurationError),
    Help,
}

fn banner() -> String {
    format!("{} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"))
}

/// The command for a flag zizz knows, or `None` if `arg` is not one
fn flag(arg: &str) -> Option<Command> {
    match arg {
        "--version" => Some(Command::Version),
        "--help" | "-h" => Some(Command::Help),
        _ => None,
    }
}

/// Check for dry run flag
fn is_dry_run_flag(arg: &str) -> bool {
    matches!(arg, "--dry-run")
}

/// The command for a duration argument, or why it is invalid
fn duration_command(arg: &str, dry_run: bool) -> Command {
    let time_val = arg.trim();
    match parse_duration(time_val) {
        Ok(nanos) if dry_run => Command::DryRun(nanos),
        Ok(nanos) => Command::Sleep(nanos),
        Err(error) => Command::InvalidDuration(time_val.to_string(), error),
    }
}

/// How long from `now` until a clock in `now`'s time zone next shows `target`.
pub fn until_clock_time(now: &ZonedDateTime, target: civil::Time) -> Result<Duration, jiff::Error> {
    // 1. Take today's date from `now` and put `target` on it: today at 14:30 in `now`'s time zone
    // 2. If that moment is not after now, do the same with tomorrow's date
    // 3. Return the time from `now` to that moment

    let time_zone = now.time_zone().clone();

    let mut target_time = now
        .date()
        .to_datetime(target)
        .to_zoned_datetime(time_zone.clone())?;

    if target_time <= *now {
        let tomorrow = now.date().tomorrow()?;
        target_time = tomorrow.to_datetime(target).to_zoned_datetime(time_zone)?;
    }
    Ok(now.duration_until(&target_time).unsigned_abs())
}

/// Decides what zizz should do with its arguments
fn command(args: &[String]) -> Command {
    match (args.get(1), args.get(2), args.get(3)) {
        (Some(arg), None, None) => {
            // `zizz --help` or `zizz 5m`
            if let Some(cmd) = flag(arg) {
                cmd
            } else if is_dry_run_flag(arg) {
                Command::Usage
            } else {
                duration_command(arg, false)
            }
        }

        // `zizz --dry-run 5m`
        (Some(dry_run_arg), Some(arg), None) if is_dry_run_flag(dry_run_arg) => {
            duration_command(arg, true)
        }

        // Anything else
        _ => Command::Usage,
    }
}

/// The line zizz prints for a valid duration
fn describe(nanos: u64) -> String {
    format!("would sleep for {:?}", Duration::from_nanos(nanos))
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().collect();

    match command(&args) {
        Command::Version => {
            println!("{}", banner());
            ExitCode::SUCCESS
        }
        Command::DryRun(nanos) => {
            println!("{}", describe(nanos));
            ExitCode::SUCCESS
        }
        Command::Sleep(nanos) => {
            let deadline = Instant::now() + Duration::from_nanos(nanos);
            sleep_until(deadline, TICK);
            ExitCode::SUCCESS
        }
        Command::Usage => {
            eprintln!("{}", USAGE);
            ExitCode::from(2)
        }
        Command::InvalidDuration(input, error) => {
            eprintln!("zizz: invalid duration {input:?}: {error}");
            ExitCode::from(2)
        }
        Command::Help => {
            println!("{}", USAGE);
            ExitCode::SUCCESS
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use zizz::{HOUR, MINUTE, SECOND};

    /// Builds an argument list the way `env::args` would
    fn argv(items: &[&str]) -> Vec<String> {
        let mut args = Vec::new();
        for item in items {
            args.push(item.to_string());
        }
        args
    }

    fn brussels(text: &str) -> ZonedDateTime {
        format!("{text}[Europe/Brussels]").parse().unwrap()
    }

    fn time(text: &str) -> civil::Time {
        text.parse().unwrap()
    }

    #[test]
    fn banner_is_name_space_version() {
        assert_eq!(banner(), concat!("zizz ", env!("CARGO_PKG_VERSION")));
    }

    #[test]
    fn version_flag() {
        assert_eq!(command(&argv(&["zizz", "--version"])), Command::Version);
    }

    #[test]
    fn bare_seconds() {
        assert_eq!(command(&argv(&["zizz", "90"])), Command::Sleep(90 * SECOND));
    }

    #[test]
    fn seconds_with_surrounding_whitespace() {
        assert_eq!(
            command(&argv(&["zizz", " 90 "])),
            Command::Sleep(90 * SECOND)
        );
    }

    #[test]
    fn unit_suffix_gives_expected_output() {
        assert_eq!(command(&argv(&["zizz", "5m"])), Command::Sleep(5 * MINUTE));
    }

    #[test]
    fn negative_duration_returns_invalid_duration() {
        assert_eq!(
            command(&argv(&["zizz", "-90"])),
            Command::InvalidDuration(String::from("-90"), DurationError::MissingNumber)
        );
    }

    #[test]
    fn invalid_duration_error_strips_whitespace() {
        assert_eq!(
            command(&argv(&["zizz", " 5x "])),
            Command::InvalidDuration(
                String::from("5x"),
                DurationError::UnknownUnit(String::from("x"))
            )
        );
    }

    #[test]
    fn empty_operand_is_invalid() {
        assert_eq!(
            command(&argv(&["zizz", ""])),
            Command::InvalidDuration(String::new(), DurationError::Empty)
        );
    }

    #[test]
    fn too_large_for_u64_is_invalid() {
        assert_eq!(
            command(&argv(&["zizz", "18446744073709551616"])),
            Command::InvalidDuration(
                String::from("18446744073709551616"),
                DurationError::TooLarge
            )
        );
    }

    #[test]
    fn max_seconds_value_is_valid() {
        assert_eq!(
            command(&argv(&["zizz", "18446744073"])),
            Command::Sleep(18446744073 * SECOND)
        );
    }

    #[test]
    fn compound_duration_is_valid() {
        assert_eq!(
            command(&argv(&["zizz", "1h30m"])),
            Command::Sleep(HOUR + 30 * MINUTE)
        );
    }

    #[test]
    fn decimalised_duration_is_valid() {
        assert_eq!(
            command(&argv(&["zizz", "1.5h"])),
            Command::Sleep(HOUR + 30 * MINUTE)
        );
    }

    #[test]
    fn no_operand_is_usage() {
        assert_eq!(command(&argv(&["zizz"])), Command::Usage);
    }

    #[test]
    fn two_operands_is_usage() {
        assert_eq!(command(&argv(&["zizz", "1", "2"])), Command::Usage);
    }

    #[test]
    fn describe_formats_line() {
        assert_eq!(describe(90 * SECOND), "would sleep for 90s");
    }

    #[test]
    fn help_flag() {
        assert_eq!(command(&argv(&["zizz", "--help"])), Command::Help);
        assert_eq!(command(&argv(&["zizz", "-h"])), Command::Help);
    }

    #[test]
    fn dry_run_5_m_ok() {
        assert_eq!(
            command(&argv(&["zizz", "--dry-run", "5m"])),
            Command::DryRun(5 * MINUTE)
        );
    }

    #[test]
    fn dry_run_5_x_returns_invalid_duration() {
        assert_eq!(
            command(&argv(&["zizz", "--dry-run", "5x"])),
            Command::InvalidDuration(
                String::from("5x"),
                DurationError::UnknownUnit(String::from("x"))
            )
        );
    }

    #[test]
    fn dry_run_5_m_6_m_returns_usage() {
        assert_eq!(
            command(&argv(&["zizz", "--dry-run", "5m", "6m"])),
            Command::Usage
        );
    }

    #[test]
    fn version_5m_returns_usage() {
        assert_eq!(command(&argv(&["zizz", "--version", "5m"])), Command::Usage);
    }

    #[test]
    fn dry_run_with_no_duration_returns_usage() {
        assert_eq!(command(&argv(&["zizz", "--dry-run"])), Command::Usage);
    }

    #[test]
    fn flag_command_returns_expected_commands() {
        assert_eq!(flag("--version"), Some(Command::Version));
        assert_eq!(flag("--help"), Some(Command::Help));
        assert_eq!(flag("-h"), Some(Command::Help));
    }

    #[test]
    fn empty_flag_returns_none() {
        assert_eq!(flag(""), None);
    }

    #[test]
    fn wait_from_10_until_14_30_7_dec_2026() {
        let now = brussels("2026-12-07T10:00");
        assert_eq!(
            until_clock_time(&now, time("14:30")).unwrap(),
            Duration::from_secs(4 * 3600 + 30 * 60)
        )
    }

    #[test]
    fn wait_from_15_until_14_30_7_dec_2026() {
        let now = brussels("2026-12-07T15:00");
        assert_eq!(
            until_clock_time(&now, time("14:30")).unwrap(),
            Duration::from_secs(23 * 3600 + 30 * 60)
        )
    }

    #[test]
    fn wait_from_14_30_until_14_30_7_dec_2026() {
        let now = brussels("2026-12-07T14:30");
        assert_eq!(
            until_clock_time(&now, time("14:30")).unwrap(),
            Duration::from_secs(24 * 3600)
        )
    }

    #[test]
    fn wait_from_15_until_14_30_dst_forward_adjustment() {
        let now = brussels("2026-03-28T15:00");
        assert_eq!(
            until_clock_time(&now, time("14:30")).unwrap(),
            Duration::from_secs(22 * 3600 + 30 * 60)
        )
    }

    #[test]
    fn wait_from_15_until_14_30_dst_backward_adjustment() {
        let now = brussels("2026-10-24T15:00");
        assert_eq!(
            until_clock_time(&now, time("14:30")).unwrap(),
            Duration::from_secs(24 * 3600 + 30 * 60)
        )
    }
}
