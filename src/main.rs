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
    let mut arguments = env::args_os().skip(1);

    let scenario = arguments
        .next()
        .ok_or("usage: standardizer-prepare-test-repository <scenario>")?;

    let project = project::Project::from_arguments(arguments)?;

    let prepare = match scenario.to_str() {
        Some("untracked") => untracked::prepare,
        Some("tracked") => tracked::prepare,
        Some("unstaged") => unstaged::prepare,
        Some("partial") => partial::prepare,
        Some("conflict") => conflict::prepare,
        Some("invalid") => invalid::prepare,
        Some("deletion-unstaged") => deletion::prepare_unstaged,
        Some("deletion-staged") => deletion::prepare_staged,
        Some("deletion-with-modification") => deletion::prepare_with_modification,
        Some("deletion-with-untracked") => deletion::prepare_with_untracked,
        Some("configuration-team") => configuration::prepare_team,
        Some("configuration-developer") => configuration::prepare_developer,
        Some("configuration-both") => configuration::prepare_both,
        Some("configuration-invalid") => configuration::prepare_invalid,
        Some("configuration-tracked-developer") => configuration::prepare_tracked_developer,
        _ => return Err("unknown preparation scenario".into()),
    };

    let path = repository::prepare(prepare, &project, scenario.to_str() == Some("tracked"))?;
    println!("{}", path.display());
    Ok(())
}
