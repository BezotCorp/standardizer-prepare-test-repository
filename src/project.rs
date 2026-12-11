use crate::project_crate::ProjectCrate;
use std::{error::Error, ffi::OsString, fs, path::Path};

pub(crate) enum Project {
    Historical,
    NoCargo,
    Cargo {
        crates: Vec<ProjectCrate>,
        workspace: Option<String>,
    },
}

impl Project {
    pub(crate) fn from_arguments(
        mut arguments: impl Iterator<Item = OsString>,
    ) -> Result<Self, Box<dyn Error>> {
        let mut crates = Vec::new();
        let mut workspace = None;
        let mut no_cargo = false;

        while let Some(argument) = arguments.next() {
            match argument.to_str() {
                Some("--crate") => {
                    let directory = Self::argument(&mut arguments, "missing crate directory")?;

                    let edition = Self::argument(&mut arguments, "missing crate edition")?;

                    crates.push(ProjectCrate::new(directory, edition)?);
                }
                Some("--workspace") => {
                    if workspace.is_some() {
                        return Err("duplicate workspace argument".into());
                    }

                    let edition = Self::argument(&mut arguments, "missing workspace edition")?;

                    if !ProjectCrate::valid_edition(&edition) {
                        return Err("invalid workspace edition".into());
                    }

                    workspace = Some(edition);
                }
                Some("--no-cargo") if !no_cargo => {
                    no_cargo = true;
                }
                _ => return Err("unexpected additional argument".into()),
            }
        }

        if no_cargo {
            if !crates.is_empty() || workspace.is_some() {
                return Err("no-cargo conflicts with Cargo arguments".into());
            }

            return Ok(Self::NoCargo);
        }

        if crates.is_empty() {
            if workspace.is_some() {
                return Err("workspace requires at least one crate".into());
            }

            return Ok(Self::Historical);
        }

        for (index, current) in crates.iter().enumerate() {
            if workspace.is_some() && current.directory() == Path::new(".") {
                return Err("root crate conflicts with virtual workspace".into());
            }

            if current.inherits_edition() && workspace.is_none() {
                return Err("inherited edition requires a workspace".into());
            }

            for previous in &crates[..index] {
                if current.directory() == previous.directory() {
                    return Err("duplicate crate directory".into());
                }
            }
        }

        Ok(Self::Cargo { crates, workspace })
    }

    fn argument(
        arguments: &mut impl Iterator<Item = OsString>,
        error: &'static str,
    ) -> Result<String, Box<dyn Error>> {
        arguments
            .next()
            .and_then(|value| value.into_string().ok())
            .ok_or_else(|| error.into())
    }

    pub(crate) fn prepare_tracked_sources(&self, root: &Path) -> Result<(), Box<dyn Error>> {
        if let Self::Cargo { crates, .. } = self {
            for item in crates {
                let source = item.directory().join("src/lib.rs");

                fs::write(
                    root.join(&source),
                    "pub async fn example(){println!(\"example\");}\n",
                )?;

                let source = source.to_str().ok_or("invalid Rust source path")?;

                crate::git::run(root, &["add", "--", source])?;
            }
        }

        Ok(())
    }

    pub(crate) fn prepare(&self, root: &Path) -> Result<(), Box<dyn Error>> {
        match self {
            Self::Historical => {
                fs::write(
                    root.join("Cargo.toml"),
                    "[package]\nname = \"test-project\"\n\
                     version = \"0.1.0\"\nedition = \"2024\"\n\n\
                     [[bin]]\nname = \"test-project\"\n\
                     path = \"main.rs\"\n\n[workspace]\n",
                )?;

                fs::write(root.join("main.rs"), "fn main() {}\n")?;

                crate::git::run(root, &["add", "--", "Cargo.toml"])?;
            }
            Self::NoCargo => {
                fs::write(root.join(".gitkeep"), "")?;
                crate::git::run(root, &["add", "--", ".gitkeep"])?;
            }
            Self::Cargo { crates, workspace } => {
                if let Some(edition) = workspace {
                    let members = crates
                        .iter()
                        .map(|item| {
                            format!(
                                "\"{}\"",
                                item.directory().to_string_lossy().replace('\\', "/")
                            )
                        })
                        .collect::<Vec<_>>()
                        .join(", ");

                    fs::write(
                        root.join("Cargo.toml"),
                        format!(
                            "[workspace]\nmembers = [{members}]\n\
                             resolver = \"2\"\n\n\
                             [workspace.package]\nedition = \"{edition}\"\n"
                        ),
                    )?;
                }

                for (index, item) in crates.iter().enumerate() {
                    item.prepare(root, index, workspace.is_some())?;
                }

                crate::git::run(root, &["add", "--all"])?;
            }
        }

        Ok(())
    }
}
