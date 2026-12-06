use std::env;
use std::process::ExitCode;
use std::time::Duration;
use zizz::{DurationError, parse_duration};

const USAGE: &str = "usage: zizz <duration>";

#[derive(Debug, PartialEq)]
enum Command {
    Version,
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

/// Decides what zizz should do with its arguments
fn command(args: &[String]) -> Command {
    match (args.get(1), args.get(2)) {
        (Some(arg), None) => {
            if let Some(cmd) = flag(arg) {
                cmd
            } else {
                let time_val = arg.trim();
                match parse_duration(time_val) {
                    Ok(nanos) => Command::Sleep(nanos),
                    Err(error) => Command::InvalidDuration(time_val.to_string(), error),
                }
            }
        }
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
        },
        Command::Sleep(nanos) => {
            println!("{}", describe(nanos));
            ExitCode::SUCCESS
        },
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
    fn negative_is_invalid() {
        assert_eq!(
            command(&argv(&["zizz", "-90"])),
            Command::InvalidDuration(String::from("-90"), DurationError::MissingNumber)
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
    fn flag_command_returns_expected_commands() {
        assert_eq!(flag("--version"), Some(Command::Version));
        assert_eq!(flag("--help"), Some(Command::Help));
        assert_eq!(flag("-h"), Some(Command::Help));
    }

    #[test]
    fn empty_flag_returns_none() {
        assert_eq!(flag(""), None);
    }
}
