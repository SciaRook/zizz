use std::env;
use std::num::ParseIntError;
use std::process;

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
    input.parse()
}

/// Decides what zizz should do with its arguments
fn command(args: &[String]) -> Command {
    match (args.get(1), args.get(2)) {
        (Some(arg), None) if arg == "--version" => Command::Version,
        (Some(arg), None) if arg == "--help" || arg == "-h" => Command::Help,
        (Some(arg), None) => {
            let time_val = arg.trim();
            match parse_seconds(time_val) {
                Ok(seconds) => Command::Sleep(seconds),
                Err(_) => Command::InvalidDuration(time_val.to_string()),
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

    let usage_text: &str = "usage: zizz <duration>";

    match command(&args) {
        Command::Version => println!("{}", banner()),
        Command::Sleep(seconds) => println!("{}", describe(seconds)),
        Command::Usage => {
            eprintln!("{}", usage_text);
            process::exit(2);
        }
        Command::InvalidDuration(input) => {
            eprintln!("zizz: invalid duration: {input:?}");
            process::exit(2);
        }
        Command::Help => {
            println!("{}", usage_text);
            process::exit(0);
        }
    }
}

#[cfg(test)]
mod tests {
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
}
