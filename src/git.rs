use std::{env, error::Error, path::Path, process::Command};

pub(crate) fn command(root: &Path) -> Command {
    let mut command = Command::new("git");
    command.current_dir(root);

    for (key, _) in env::vars_os() {
        if key.to_string_lossy().starts_with("GIT_") {
            command.env_remove(key);
        }
    }

    command.env("GIT_CONFIG_NOSYSTEM", "1");
    command.env("GIT_CONFIG_GLOBAL", root.join(".git/test-global-config"));
    command.env("LC_ALL", "C");

    command
}

pub(crate) fn run(root: &Path, arguments: &[&str]) -> Result<String, Box<dyn Error>> {
    let output = command(root).args(arguments).output()?;

    if !output.status.success() {
        return Err(format!(
            "git {arguments:?} failed: {}",
            String::from_utf8_lossy(&output.stderr)
        )
        .into());
    }

    Ok(String::from_utf8(output.stdout)?)
}
