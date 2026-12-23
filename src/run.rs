//! Execution of parsed CLI commands, dry-run formatting, and process exit codes.

use jiff::ZonedDateTime;
use std::io::{self, IsTerminal};
use std::process::ExitCode;
use std::time::{Duration, Instant};
use zizz::{
    Charset, Countdown, Mode, Output, Silent, enable_virtual_terminal, no_color, sleep_until,
    terminal_width, until_clock_time, until_date_time,
};

use crate::cli::{CharsetChoice, ColorChoice, Command, Style, Wait};

/// Target interval between countdown frame updates while sleeping.
const FRAME: Duration = Duration::from_millis(50);

/// Cells in the progress bar when the terminal doesn't say how wide it is.
const BAR_WIDTH: usize = 20;

/// Executes a parsed [`Command`] and returns the corresponding process [`ExitCode`].
pub fn execute(cmd: Command) -> ExitCode {
    match cmd {
        Command::DryRun(wait) => {
            println!("{}", describe(&wait));
            ExitCode::SUCCESS
        }
        Command::Sleep(wait, look) => {
            let terminal = io::stderr().is_terminal();
            let vt = if terminal {
                enable_virtual_terminal()
            } else {
                None
            };
            let mut output: Box<dyn Output> = if terminal {
                let countdown = Countdown::new(
                    io::stderr(),
                    select_mode(look.color, vt.is_some(), no_color()),
                )
                .with_format(look.format.into())
                .with_charset(select_charset(look.charset));
                match look.style {
                    Style::Countdown => Box::new(countdown),
                    Style::Bar => {
                        let countdown = countdown.with_bar(BAR_WIDTH);
                        match terminal_width() {
                            Some(columns) => Box::new(countdown.fit_to(columns)),
                            None => Box::new(countdown),
                        }
                    }
                    Style::Spinner => Box::new(countdown.with_spinner()),
                }
            } else {
                Box::new(Silent)
            };

            match wait {
                Wait::For(nanos) => {
                    sleep_for(Duration::from_nanos(nanos), output.as_mut());
                    ExitCode::SUCCESS
                }
                Wait::Until(time) => match until_clock_time(&ZonedDateTime::now(), time) {
                    Ok(wait) => {
                        sleep_for(wait, output.as_mut());
                        ExitCode::SUCCESS
                    }
                    Err(error) => {
                        eprintln!("zizz: {error}");
                        ExitCode::FAILURE
                    }
                },
                Wait::UntilDateTime(date_time) => {
                    match until_date_time(&ZonedDateTime::now(), date_time) {
                        Ok(Some(wait)) => {
                            sleep_for(wait, output.as_mut());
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

fn sleep_for(wait: Duration, output: &mut dyn Output) {
    sleep_until(Instant::now() + wait, FRAME, output);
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
fn select_charset(choice: CharsetChoice) -> Charset {
    match choice {
        // Until I implement functionality to teach auto mode to guess, assume terminals can draw them.
        CharsetChoice::Auto | CharsetChoice::Unicode => Charset::Unicode,
        CharsetChoice::Ascii => Charset::Ascii,
    }
}

#[cfg(test)]
mod tests;
