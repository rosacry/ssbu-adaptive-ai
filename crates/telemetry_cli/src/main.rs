mod adaptive_cli;
mod adaptive_learning;
mod cli;
mod focused;
mod host;
mod host_cli;
mod memory;
mod signatures;
mod util;
mod yuzu_cli;
mod yuzu_memory;

use std::{env, process::ExitCode};

use crate::adaptive_cli::handle_command as handle_adaptive_command;
use crate::cli::parse_command;
use crate::host_cli::handle_command as handle_host_command;
use crate::yuzu_cli::handle_command as handle_yuzu_command;

#[cfg(test)]
use std::path::PathBuf;
#[cfg(test)]
use crate::focused::*;
#[cfg(test)]
use crate::yuzu_memory::*;

fn main() -> ExitCode {
    match run(env::args().skip(1).collect()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::from(1)
        }
    }
}

fn run(args: Vec<String>) -> Result<(), String> {
    let command = parse_command(&args)?;

    if handle_host_command(&command)? {
        return Ok(());
    }

    if handle_adaptive_command(&command)? {
        return Ok(());
    }

    if handle_yuzu_command(&command)? {
        return Ok(());
    }

    Err("internal command dispatch bug: command was not handled".to_string())
}

#[cfg(test)]
mod tests;

