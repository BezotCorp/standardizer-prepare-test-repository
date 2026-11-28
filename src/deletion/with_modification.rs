use std::{error::Error, fs, path::Path};

pub(crate) fn prepare(root: &Path) -> Result<(), Box<dyn Error>> {
    crate::deletion::prepare_unstaged(root)?;

    fs::write(
        root.join("other.rs"),
        "fn main(){println!(\"modified\");}\n",
    )?;

    Ok(())
}
