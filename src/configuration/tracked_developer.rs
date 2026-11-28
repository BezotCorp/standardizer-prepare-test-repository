use std::{error::Error, path::Path};

pub(crate) fn prepare(root: &Path) -> Result<(), Box<dyn Error>> {
    crate::configuration::prepare_developer(root)?;

    crate::git::run(root, &["add", "--", ".standardizer/dev.json"])?;

    Ok(())
}
