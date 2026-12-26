use std::{error::Error, ffi::OsString};

use crate::{
    configuration, conflict, deletion, invalid, partial, project::Project, repository, tracked,
    unstaged, untracked,
};

pub(crate) struct InitiateCommand {
    scenario: OsString,
    project: Project,
}

impl InitiateCommand {
    pub(crate) fn new(
        mut arguments: impl Iterator<Item = OsString>,
    ) -> Result<Self, Box<dyn Error>> {
        let scenario = arguments.next().ok_or("missing preparation scenario")?;

        let project = Project::from_arguments(arguments)?;

        Ok(Self { scenario, project })
    }

    pub(crate) fn execute(self) -> Result<(), Box<dyn Error>> {
        let prepare = match self.scenario.to_str() {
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

        let path = repository::prepare(
            prepare,
            &self.project,
            self.scenario.to_str() == Some("tracked"),
        )?;

        println!("{}", path.display());
        Ok(())
    }
}
