//! Command-line argument definitions and parsing into structured wait commands.

use clap::{Args, Parser, ValueEnum};
use jiff::civil;
use serde::Deserialize;
use zizz::{
    Animation, DurationError, TimeFormat, parse_clock_time, parse_date_time, parse_duration,
};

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

/// How zizz draws while it sleeps, from the flags or the config file.
///
/// `None` means "not set here": another layer sets it, or the default decides.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Args, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Look {
    /// When to use terminal colors and text styling [default: auto].
    #[arg(long, value_enum, ignore_case = true)]
    pub color: Option<ColorChoice>,

    /// What to draw while sleeping [default: countdown].
    #[arg(long, value_enum, ignore_case = true)]
    pub style: Option<Style>,

    /// How to write the time left [default: human].
    #[arg(long, value_enum, ignore_case = true)]
    pub format: Option<Format>,

    /// Which characters to draw the bar and spinner with [default: auto].
    #[arg(long, value_enum, ignore_case = true)]
    pub charset: Option<CharsetChoice>,

    /// Set by `--quiet` and `--no-quiet` on [`Cli`], since clap can't map
    /// two flags onto one field.
    #[arg(skip)]
    pub quiet: Option<bool>,
}

impl Look {
    /// Fills everything not set in `self` from `fallback`.
    pub fn or(self, fallback: Look) -> Look {
        Look {
            color: self.color.or(fallback.color),
            style: self.style.or(fallback.style),
            format: self.format.or(fallback.format),
            charset: self.charset.or(fallback.charset),
            quiet: self.quiet.or(fallback.quiet),
        }
    }
}

/// Controls when terminal styling (bold/dim) is emitted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, ValueEnum, Deserialize)]
#[serde(rename_all = "lowercase")]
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
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, ValueEnum, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Style {
    /// The time left, such as `1m 30s left`.
    #[default]
    Countdown,
    /// A progress bar, then the time left.
    Bar,
    /// A spinner, then the time left.
    Spinner,
    /// A row of dots that fill up, then the time left.
    Dots,
    /// One character that fills up like a pie, then the time left.
    Pie,
    /// A ball bouncing between brackets, then the time left.
    Bounce,
    /// A battery that drains as time runs out, then the time left.
    Battery,
    /// A battery that charges up as time passes, then the time left.
    Charge,
    /// A bar whose filled part ripples like a wave, then the time left.
    Wave,
}

/// How zizz writes the time left.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, ValueEnum, Deserialize)]
#[serde(rename_all = "lowercase")]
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
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, ValueEnum, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CharsetChoice {
    /// Pick for this terminal.
    #[default]
    Auto,
    /// Block elements for the bar, braille for the spinner.
    Unicode,
    /// Only ASCII, for fonts without special characters.
    Ascii,
}

impl From<Style> for Animation {
    fn from(style: Style) -> Self {
        match style {
            Style::Countdown => Animation::Plain,
            Style::Bar => Animation::Bar,
            Style::Spinner => Animation::Spinner,
            Style::Dots => Animation::Dots,
            Style::Pie => Animation::Pie,
            Style::Bounce => Animation::Bounce,
            Style::Battery => Animation::Battery,
            Style::Charge => Animation::Charge,
            Style::Wave => Animation::Wave,
        }
    }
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

    /// Draw nothing while sleeping, similar behaviour to `sleep`.
    #[arg(short, long, overrides_with = "no_quiet")]
    quiet: bool,

    /// Draw as usual, even if `ZIZZ_QUIET` or the config file says quiet.
    #[arg(long, overrides_with = "quiet")]
    no_quiet: bool,

    /// A duration, a clock time, or a date-time.
    wait: String,
}

/// Decides what zizz should do with its arguments.
pub fn parse(args: &[String]) -> Result<Command, clap::Error> {
    Cli::try_parse_from(args).map(|cli| {
        let quiet = match (cli.quiet, cli.no_quiet) {
            (true, _) => Some(true),
            (_, true) => Some(false),
            _ => None,
        };
        wait_command(&cli.wait, cli.dry_run, Look { quiet, ..cli.look })
    })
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
