mod action;
mod error;
use std::{process::ExitCode, str::FromStr};

use crate::{action::Action, error::XTaskError};

fn main() -> std::process::ExitCode {
    if let Err(error) = process_command() {
        eprintln!("{error}");
        return ExitCode::FAILURE;
    }

    ExitCode::SUCCESS
}

fn process_command() -> Result<(), XTaskError> {
    let args: Vec<String> = std::env::args().collect();

    // args[0] === xtask actual arguments start at index 1
    if args.len() != 3 {
        return Err(XTaskError::UsageError);
    }

    let mut action = Action::from_str(&args[1])?;

    action.execute_with_cli_args(args)?;
    Ok(())
}
