use std::env;
use std::num::ParseIntError;
use std::process;

const USAGE: &str = "usage: zizz <duration>";

#[derive(Debug, PartialEq)]
enum Command {
    Version,
    Sleep(u64),
    Usage,
    InvalidDuration(String),
    Help,
}

fn banner() -> String {
    format!("{} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"))
}

/// Seconds from a bare number such as `90`
fn parse_seconds(input: &str) -> Result<u64, ParseIntError> {
    if input.starts_with("+") {
        return "+".parse::<u64>();
    }
    input.parse()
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
                match parse_seconds(time_val) {
                    Ok(seconds) => Command::Sleep(seconds),
                    Err(_) => Command::InvalidDuration(time_val.to_string()),
                }
            }
        }
        _ => Command::Usage,
    }
}

/// The line zizz prints for a valid duration
fn describe(seconds: u64) -> String {
    format!("would sleep for {seconds} seconds")
}

fn main() {
    let args: Vec<String> = env::args().collect();

    match command(&args) {
        Command::Version => println!("{}", banner()),
        Command::Sleep(seconds) => println!("{}", describe(seconds)),
        Command::Usage => {
            eprintln!("{}", USAGE);
            process::exit(2);
        }
        Command::InvalidDuration(input) => {
            eprintln!("zizz: invalid duration: {input:?}");
            process::exit(2);
        }
        Command::Help => {
            println!("{}", USAGE);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::num::IntErrorKind;

    use super::*;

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
        assert_eq!(command(&argv(&["zizz", "90"])), Command::Sleep(90));
    }

    #[test]
    fn seconds_with_surrounding_whitespace() {
        assert_eq!(command(&argv(&["zizz", " 90 "])), Command::Sleep(90));
    }

    #[test]
    fn unit_suffix_is_not_supported_yet() {
        assert_eq!(
            command(&argv(&["zizz", "5m"])),
            Command::InvalidDuration(String::from("5m"))
        );
    }

    #[test]
    fn negative_is_invalid() {
        assert_eq!(
            command(&argv(&["zizz", "-90"])),
            Command::InvalidDuration(String::from("-90"))
        );
    }

    #[test]
    fn empty_operand_is_invalid() {
        assert_eq!(
            command(&argv(&["zizz", ""])),
            Command::InvalidDuration(String::new())
        );
    }

    #[test]
    fn too_large_for_u64_is_invalid() {
        assert_eq!(
            command(&argv(&["zizz", "18446744073709551616"])),
            Command::InvalidDuration(String::from("18446744073709551616"))
        );
    }

    #[test]
    fn largest_u64_is_valid() {
        assert_eq!(
            command(&argv(&["zizz", "18446744073709551615"])),
            Command::Sleep(u64::MAX)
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
        assert_eq!(describe(90), "would sleep for 90 seconds");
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
