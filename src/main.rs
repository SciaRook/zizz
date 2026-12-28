//! Entry point for `zizz`.

mod cli;
mod config;
mod run;

use std::env;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().collect();

    match cli::parse(&args) {
        Ok(cmd) => run::execute(cmd),
        Err(error) => {
            let _ = error.print();
            ExitCode::from(error.exit_code() as u8)
        }
    }
}
