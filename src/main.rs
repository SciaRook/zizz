use std::env;
use std::process;

fn banner() -> String {
    format!("{} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"))
}

/// A single operand with whitespace removed
/// 
/// Caller guarantees `args` has two elements
fn operand(args: &[String]) -> &str {
    args[1].trim()
}

/// The line zizz prints for a valid operand
fn describe(input: &str) -> String {
    format!("would sleep for {input}")
}

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() != 2 {
        eprintln!("usage: zizz <duration>");
        process::exit(2);
    }

    if args[1] == "--version" {
        println!("{}", banner());
    } else {
        let time_str = operand(&args);
        println!("{}", describe(time_str));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn banner_is_name_space_version() {
        assert_eq!(banner(), concat!("zizz ", env!("CARGO_PKG_VERSION")));
    }

    #[test]
    fn operand_returns_second_element_instead_of_program_name() {
        let args = vec![String::from("zizz"), String::from("5m")];
        assert_eq!(operand(&args), "5m");
    }

    #[test]
    fn operand_strips_whitespaces() {
        let args = vec![String::from("zizz"), String::from("    5m      ")];
        assert_eq!(operand(&args), "5m");
    }

    #[test]
    fn describe_produces_expected_outputs() {
        let time_val: &str = "5m";
        assert_eq!(describe(time_val), "would sleep for 5m");
    }
}
