use std::{
    error::Error,
    fs,
    path::{Path, PathBuf},
};

pub(crate) struct ProjectCrate {
    directory: PathBuf,
    edition: String,
}

impl ProjectCrate {
    pub(crate) fn new(directory: String, edition: String) -> Result<Self, Box<dyn Error>> {
        if directory != "."
            && (directory.is_empty()
                || directory.split('/').any(|part| {
                    part.is_empty()
                        || part == "."
                        || part == ".."
                        || !part.bytes().all(|byte| {
                            byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_'
                        })
                }))
        {
            return Err("invalid crate directory".into());
        }

        if edition != "inherit" && !Self::valid_edition(&edition) {
            return Err("invalid crate edition".into());
        }

        Ok(Self {
            directory: PathBuf::from(directory),
            edition,
        })
    }

    pub(crate) fn valid_edition(edition: &str) -> bool {
        edition.len() == 4
            && edition.bytes().all(|byte| byte.is_ascii_digit())
            && edition.parse::<u32>().is_ok_and(|year| year >= 2024)
    }

    pub(crate) fn directory(&self) -> &Path {
        &self.directory
    }

    pub(crate) fn inherits_edition(&self) -> bool {
        self.edition == "inherit"
    }

    pub(crate) fn prepare(
        &self,
        root: &Path,
        index: usize,
        workspace: bool,
    ) -> Result<(), Box<dyn Error>> {
        let directory = root.join(&self.directory);

        fs::create_dir_all(directory.join("src"))?;

        let edition = if self.inherits_edition() {
            "edition.workspace = true".to_owned()
        } else {
            format!("edition = \"{}\"", self.edition)
        };

        let boundary = if workspace { "" } else { "\n[workspace]\n" };

        fs::write(
            directory.join("Cargo.toml"),
            format!(
                "[package]\nname = \"test-crate-{index}\"\n\
                 version = \"0.1.0\"\n{edition}\n{boundary}"
            ),
        )?;

        fs::write(
            directory.join("src/lib.rs"),
            "pub async fn example() {\n    println!(\"example\");\n}\n",
        )?;

        Ok(())
    }
}
