mod cli;
mod configuration;
mod conflict;
mod deletion;
mod git;
mod invalid;
mod partial;
mod project;
mod project_crate;
mod repository;
mod tracked;
mod unstaged;
mod untracked;

use std::{env, error::Error, process::ExitCode};

use crate::cli::Command;

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("standardizer-prepare-test-repository: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    Command::new(env::args_os().skip(1))?.execute()
}
