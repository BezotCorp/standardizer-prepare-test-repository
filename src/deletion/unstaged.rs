use std::{error::Error, fs, path::Path};

pub(crate) fn prepare(root: &Path) -> Result<(), Box<dyn Error>> {
    fs::write(
        root.join("example.rs"),
        "fn main(){println!(\"example\");}\n",
    )?;

    fs::write(root.join("other.rs"), "fn main() {}\n")?;

    crate::git::run(root, &["add", "--", "example.rs", "other.rs"])?;

    crate::git::run(
        root,
        &["commit", "--quiet", "-m", "chore: add test fixtures"],
    )?;

    fs::remove_file(root.join("example.rs"))?;

    Ok(())
}
