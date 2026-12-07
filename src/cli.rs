//! Command-line argument definitions and parsing into structured wait commands.

use clap::Parser;
use jiff::civil;
use zizz::{DurationError, parse_clock_time, parse_date_time, parse_duration};

#[derive(Debug, PartialEq)]
pub enum Wait {
    /// A number of nanoseconds, from `zizz 5m`
    For(u64),
    /// A given date/time, from `zizz 14:30`
    Until(civil::Time),
    /// A given datetime, from `zizz 2026-07-12T10:00`
    UntilDateTime(civil::DateTime),
}

#[derive(Debug, PartialEq)]
pub enum Command {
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

/// Decides what zizz should do with its arguments
pub fn parse(args: &[String]) -> Result<Command, clap::Error> {
    Cli::try_parse_from(args).map(|cli| wait_command(&cli.wait, cli.dry_run))
}

/// The command for what to wait for
fn wait_command(arg: &str, dry_run: bool) -> Command {
    let parsed = if arg.contains(['T', 't']) && (arg.contains('-') || arg.contains(':')) {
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

#[cfg(test)]
mod tests;
