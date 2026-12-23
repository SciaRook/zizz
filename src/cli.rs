//! Command-line argument definitions and parsing into structured wait commands.

use clap::{Args, Parser, ValueEnum};
use jiff::civil;
use zizz::{DurationError, TimeFormat, parse_clock_time, parse_date_time, parse_duration};

#[derive(Debug, PartialEq)]
pub enum Wait {
    /// A number of nanoseconds, from `zizz 5m`.
    For(u64),
    /// A given clock time, from `zizz 14:30`.
    Until(civil::Time),
    /// A given date-time, from `zizz 2026-07-12T10:00`.
    UntilDateTime(civil::DateTime),
}

#[derive(Debug, PartialEq)]
pub enum Command {
    DryRun(Wait),
    Sleep(Wait, Look),
    InvalidDuration(String, DurationError),
    InvalidClockTime(String),
    InvalidDateTime(String),
}

/// How zizz draws while it sleeps, from the flags.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Args)]
pub struct Look {
    /// When to use terminal colors and text styling.
    #[arg(long, value_enum, default_value_t = ColorChoice::Auto, ignore_case = true)]
    pub color: ColorChoice,

    /// What to draw while sleeping.
    #[arg(long, value_enum, default_value_t = Style::Countdown, ignore_case = true)]
    pub style: Style,

    /// How to write the time left.
    #[arg(long, value_enum, default_value_t = Format::Human, ignore_case = true)]
    pub format: Format,

    /// Which characters to draw the bar and spinner with.
    #[arg(long, value_enum, default_value_t, ignore_case = true)]
    pub charset: CharsetChoice,

    /// Draw nothing while sleeping, similar behaviour to `sleep`.
    #[arg(short, long)]
    pub quiet: bool,
}

/// Controls when terminal styling (bold/dim) is emitted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, ValueEnum)]
pub enum ColorChoice {
    /// Emit styling if stderr is a terminal and `NO_COLOR` is not set.
    #[default]
    Auto,
    /// Always emit styling, overriding `NO_COLOR`.
    Always,
    /// Never emit styling.
    Never,
}

/// What zizz draws while it sleeps.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, ValueEnum)]
pub enum Style {
    /// The time left, such as `1m 30s left`.
    #[default]
    Countdown,
    /// A progress bar, then the time left.
    Bar,
    /// A spinner, then the time left.
    Spinner,
}

/// How zizz writes the time left.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, ValueEnum)]
pub enum Format {
    /// Hours, minutes and seconds, such as `1m 30s left`.
    #[default]
    Human,
    /// Like a clock, such as `1:30 left`.
    Clock,
    /// Seconds only, such as `90s left`.
    Seconds,
}

/// Which characters zizz may draw.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, ValueEnum)]
pub enum CharsetChoice {
    /// Pick for this terminal.
    #[default]
    Auto,
    /// Block elements for the bar, braille for the spinner.
    Unicode,
    /// Only ASCII, for fonts without special characters.
    Ascii,
}

// The library's time format stays free of clap. This is the one place
// the two meet.
impl From<Format> for TimeFormat {
    fn from(format: Format) -> Self {
        match format {
            Format::Human => TimeFormat::Human,
            Format::Clock => TimeFormat::Clock,
            Format::Seconds => TimeFormat::Seconds,
        }
    }
}

/// Sleep for a duration, until a clock time, or until a date-time
#[derive(Parser)]
#[command(
    version,
    bin_name = "zizz",
    after_help = "Examples:\n  zizz 90\n  zizz 1h30m\n  zizz 14:30\n  zizz --dry-run 2026-12-24T08:00"
)]
struct Cli {
    /// Print what zizz would wait for, without waiting.
    #[arg(short = 'n', long)]
    dry_run: bool,

    #[command(flatten)]
    look: Look,

    /// A duration, a clock time, or a date-time.
    wait: String,
}

/// Decides what zizz should do with its arguments.
pub fn parse(args: &[String]) -> Result<Command, clap::Error> {
    Cli::try_parse_from(args).map(|cli| wait_command(&cli.wait, cli.dry_run, cli.look))
}

/// The command for what to wait for.
fn wait_command(arg: &str, dry_run: bool, look: Look) -> Command {
    let parsed = if arg.contains(['T', 't']) && (arg.contains('-') || arg.contains(':')) {
        parse_date_time_wait(arg)
    } else if arg.contains(':') {
        parse_clock_wait(arg)
    } else {
        parse_duration_wait(arg)
    };

    match parsed {
        Ok(wait) if dry_run => Command::DryRun(wait),
        Ok(wait) => Command::Sleep(wait, look),
        Err(err) => err,
    }
}

/// The command for a clock time argument, or why it is invalid.
fn parse_clock_wait(arg: &str) -> Result<Wait, Command> {
    let time_val = arg.trim();
    parse_clock_time(time_val)
        .map(Wait::Until)
        .ok_or_else(|| Command::InvalidClockTime(time_val.to_string()))
}

/// The command for a duration argument, or why it is invalid.
fn parse_duration_wait(arg: &str) -> Result<Wait, Command> {
    let time_val = arg.trim();
    parse_duration(time_val)
        .map(Wait::For)
        .map_err(|error| Command::InvalidDuration(time_val.to_string(), error))
}

/// The command for a datetime argument, or why it is invalid.
fn parse_date_time_wait(arg: &str) -> Result<Wait, Command> {
    let datetime_val = arg.trim();
    parse_date_time(datetime_val)
        .map(Wait::UntilDateTime)
        .ok_or_else(|| Command::InvalidDateTime(datetime_val.to_string()))
}

#[cfg(test)]
mod tests;
