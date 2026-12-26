use std::{error::Error, ffi::OsString};

use crate::cli::commands::{InitiateCommand, VersionCommand};

pub(crate) enum Command {
    Initiate(InitiateCommand),
    Version(VersionCommand),
}

impl Command {
    const USAGE: &'static str = "usage: standardizer-prepare-test-repository --initiate <scenario> [project arguments] | --version | -V";

    pub(crate) fn new(
        mut arguments: impl Iterator<Item = OsString>,
    ) -> Result<Self, Box<dyn Error>> {
        let command = arguments.next().ok_or(Self::USAGE)?;

        match command.to_str() {
            Some("--initiate") => Ok(Self::Initiate(InitiateCommand::new(arguments)?)),
            Some("--version" | "-V") => Ok(Self::Version(VersionCommand::new(arguments)?)),
            _ => Err(Self::USAGE.into()),
        }
    }

    pub(crate) fn execute(self) -> Result<(), Box<dyn Error>> {
        match self {
            Self::Initiate(command) => command.execute(),
            Self::Version(command) => {
                command.execute();
                Ok(())
            }
        }
    }
}
