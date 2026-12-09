//! Execution of parsed CLI commands, dry-run formatting, and process exit codes.

use jiff::ZonedDateTime;
use std::io::{self, IsTerminal};
use std::process::ExitCode;
use std::time::{Duration, Instant};
use zizz::{
    Countdown, Erase, Output, Silent, enable_virtual_terminal, sleep_until, until_clock_time,
    until_date_time,
};

use crate::cli::{Command, Wait};

/// How often zizz wakes up while sleeping
const TICK: Duration = Duration::from_millis(50);

/// Executes a parsed [`Command`] and returns the corresponding process [`ExitCode`].
pub fn execute(cmd: Command) -> ExitCode {
    let mut output: Box<dyn Output> = if io::stderr().is_terminal() {
        let erase = if enable_virtual_terminal() {
            Erase::Ansi
        } else {
            Erase::Spaces
        };
        Box::new(Countdown::new(io::stderr(), erase))
    } else {
        Box::new(Silent)
    };

    match cmd {
        Command::DryRun(wait) => {
            println!("{}", describe(&wait));
            ExitCode::SUCCESS
        }
        Command::Sleep(Wait::For(nanos)) => {
            sleep_for(Duration::from_nanos(nanos), output.as_mut());
            ExitCode::SUCCESS
        }
        Command::Sleep(Wait::Until(time)) => match until_clock_time(&ZonedDateTime::now(), time) {
            Ok(wait) => {
                sleep_for(wait, output.as_mut());
                ExitCode::SUCCESS
            }
            Err(error) => {
                eprintln!("zizz: {error}");
                ExitCode::FAILURE
            }
        },
        Command::Sleep(Wait::UntilDateTime(date_time)) => {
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
    sleep_until(Instant::now() + wait, TICK, output);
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

#[cfg(test)]
mod tests;
