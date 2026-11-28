use std::{error::Error, fs, path::Path};

pub(crate) fn prepare(root: &Path) -> Result<(), Box<dyn Error>> {
    crate::configuration::prepare_team(root)?;

    fs::write(root.join(".standardizer/dev.json"), "{}\n")?;

    Ok(())
}
