use std::{error::Error, path::Path};

pub(crate) fn prepare(root: &Path) -> Result<(), Box<dyn Error>> {
    crate::deletion::prepare_unstaged(root)?;

    crate::git::run(root, &["add", "--", "example.rs"])?;

    Ok(())
}
