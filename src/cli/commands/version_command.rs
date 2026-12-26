use std::{error::Error, ffi::OsString};

pub(crate) struct VersionCommand;

impl VersionCommand {
    pub(crate) fn new(
        mut arguments: impl Iterator<Item = OsString>,
    ) -> Result<Self, Box<dyn Error>> {
        if arguments.next().is_some() {
            return Err("unexpected additional argument".into());
        }

        Ok(Self)
    }

    pub(crate) fn execute(self) {
        println!("{} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
    }
}
