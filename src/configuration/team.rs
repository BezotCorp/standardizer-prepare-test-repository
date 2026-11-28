use std::{error::Error, fs, path::Path};

pub(crate) fn prepare(root: &Path) -> Result<(), Box<dyn Error>> {
    crate::tracked::prepare(root)?;

    fs::create_dir_all(root.join(".standardizer"))?;
    fs::write(
        root.join(".standardizer/team.json"),
        "{\"deletion\":\"ignore\"}\n",
    )?;

    crate::git::run(root, &["add", "--", ".standardizer/team.json"])?;

    Ok(())
}
