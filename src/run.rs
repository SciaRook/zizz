//! Execution of parsed CLI commands, dry-run formatting, and process exit codes.

use jiff::ZonedDateTime;
use std::env;
use std::io::{self, IsTerminal, Write};
use std::panic;
use std::process::ExitCode;
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant, SystemTime};
use zizz::{
    Charset, Countdown, Mode, Output, Silent, Wake, count_down, enable_virtual_terminal, no_color,
    sleep_until_or_stop, terminal_width, until_clock_time, until_date_time,
};

use crate::cli::{CharsetChoice, ColorChoice, Command, Style, Wait};
use crate::config;

/// Target interval between countdown frame updates while sleeping.
const FRAME: Duration = Duration::from_millis(50);

/// Cells in the progress bar when the terminal doesn't say how wide it is.
const BAR_WIDTH: usize = 20;

/// Exit code sent after Ctrl-C (or SIGTERM/SIGHUP): 128 + SIGINT's number, 2.
const INTERRUPTED: u8 = 130;

/// Executes a parsed [`Command`] and returns the corresponding process [`ExitCode`].
pub fn execute(cmd: Command) -> ExitCode {
    match cmd {
        Command::DryRun(wait) => {
            println!("{}", describe(&wait));
            ExitCode::SUCCESS
        }
        Command::Sleep(wait, flags) => {
            let look = match config::load() {
                Ok(file) => flags.or(file),
                Err(error) => {
                    eprintln!("zizz: {error}");
                    return ExitCode::from(2);
                }
            };
            let (sender, stop) = mpsc::channel();
            // If this fails, Ctrl-C still ends zizz, only without cleaning up.
            let _ = ctrlc::set_handler(move || {
                let _ = sender.send(());
            });

            let draw = should_draw(
                io::stderr().is_terminal(),
                look.quiet.unwrap_or(false),
                env::var("TERM").ok().as_deref(),
            );
            let vt = if draw {
                enable_virtual_terminal()
            } else {
                None
            };
            let mut output: Box<dyn Output> = if draw {
                let mode = select_mode(look.color.unwrap_or_default(), vt.is_some(), no_color());
                install_panic_hook(panic_restore(&mode));
                let countdown = Countdown::new(io::stderr(), mode)
                    .with_format(look.format.unwrap_or_default().into())
                    .with_charset(select_charset(
                        look.charset.unwrap_or_default(),
                        guess_charset(cfg!(windows), |name| env::var(name).ok()),
                    ))
                    .track_width(terminal_width);
                match look.style.unwrap_or_default() {
                    Style::Countdown => Box::new(countdown),
                    Style::Bar => Box::new(countdown.with_bar(BAR_WIDTH)),
                    Style::Spinner => Box::new(countdown.with_spinner()),
                }
            } else {
                Box::new(Silent)
            };

            match wait {
                Wait::For(nanos) => sleep_for(Duration::from_nanos(nanos), output.as_mut(), &stop),
                Wait::Until(time) => match until_clock_time(&ZonedDateTime::now(), time) {
                    Ok(wait) => sleep_until_wall_clock(wait, output.as_mut(), &stop),
                    Err(error) => {
                        eprintln!("zizz: {error}");
                        ExitCode::FAILURE
                    }
                },
                Wait::UntilDateTime(date_time) => {
                    match until_date_time(&ZonedDateTime::now(), date_time) {
                        Ok(Some(wait)) => sleep_until_wall_clock(wait, output.as_mut(), &stop),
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

/// Bytes that leave the terminal usable when zizz panics mid-countdown.
fn panic_restore(mode: &Mode) -> &'static str {
    match mode {
        Mode::Styled | Mode::Ansi => "\r\x1b[K\x1b[?25h",
        Mode::Spaces => "\n",
    }
}

/// Writes `restore` to stderr before the default panic message.
fn install_panic_hook(restore: &'static str) {
    let default_hook = panic::take_hook();
    panic::set_hook(Box::new(move |info| {
        let _ = io::stderr().write_all(restore.as_bytes());
        default_hook(info);
    }));
}

fn sleep_for(wait: Duration, output: &mut dyn Output, stop: &Receiver<()>) -> ExitCode {
    exit_code(sleep_until_or_stop(
        Instant::now() + wait,
        FRAME,
        output,
        stop,
    ))
}

/// Sleeps until `wait` from now on the wall clock, meaning a suspend or a clock
/// change doesn't move the end.
fn sleep_until_wall_clock(
    wait: Duration,
    output: &mut dyn Output,
    stop: &Receiver<()>,
) -> ExitCode {
    // Targets end at year 9999 at the latest, well inside `SystemTime`'s range.
    let target = SystemTime::now() + wait;
    let time_left = || target.duration_since(SystemTime::now()).unwrap_or_default();
    exit_code(count_down(time_left, FRAME, output, stop))
}

fn exit_code(wake: Wake) -> ExitCode {
    match wake {
        Wake::Deadline => ExitCode::SUCCESS,
        Wake::Stopped => ExitCode::from(INTERRUPTED),
    }
}

/// The line zizz prints for a dry-run [`Wait`].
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

/// How the countdown draws, from `--color`, whether escapes work, and `NO_COLOR`
fn select_mode(color: ColorChoice, escapes: bool, no_color: bool) -> Mode {
    if !escapes {
        return Mode::Spaces;
    }

    match color {
        ColorChoice::Always => Mode::Styled,
        ColorChoice::Never => Mode::Ansi,
        ColorChoice::Auto => {
            if no_color {
                Mode::Ansi
            } else {
                Mode::Styled
            }
        }
    }
}

/// The characters to draw with, from `--charset`.
fn select_charset(choice: CharsetChoice, guessed: Charset) -> Charset {
    match choice {
        CharsetChoice::Auto => guessed,
        CharsetChoice::Unicode => Charset::Unicode,
        CharsetChoice::Ascii => Charset::Ascii,
    }
}

/// Whether the terminal can probably draw block elements and braille,
/// from environment variables read through `var`.
fn guess_charset(windows: bool, var: impl Fn(&str) -> Option<String>) -> Charset {
    let set = |name: &str| var(name).filter(|value| !value.is_empty());

    if windows {
        // The classic console sets neither
        // Windows Terminal, VS Code, and other modern hosts set one of them
        if set("WT_SESSION").is_some() || set("TERM_PROGRAM").is_some() {
            Charset::Unicode
        } else {
            Charset::Ascii
        }
    } else if set("TERM").as_deref() == Some("linux") {
        // The Linux text console's font has no braille
        Charset::Ascii
    } else {
        match ["LC_ALL", "LC_CTYPE", "LANG"].into_iter().find_map(set) {
            Some(locale) => {
                let locale = locale.to_ascii_lowercase();
                if locale.contains("utf-8") || locale.contains("utf8") {
                    Charset::Unicode
                } else {
                    Charset::Ascii
                }
            }
            // macOS terminals can run without a locale and still draw Unicode
            None => Charset::Unicode,
        }
    }
}

/// Whether zizz draws anything at all: only on a terminal, not with
/// `--quiet`, and not in a terminal that says it can't move the cursor.
fn should_draw(terminal: bool, quiet: bool, term: Option<&str>) -> bool {
    terminal && !quiet && term != Some("dumb")
}

#[cfg(test)]
mod tests;
