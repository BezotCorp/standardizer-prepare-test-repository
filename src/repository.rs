use std::{
    env,
    error::Error,
    fs, io,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};

static NEXT_ID: AtomicU64 = AtomicU64::new(0);

fn create() -> Result<PathBuf, Box<dyn Error>> {
    let timestamp = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();

    for _ in 0..100 {
        let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);

        let path = env::temp_dir().join(format!(
            "standardizer-test-{}-{timestamp}-{id}",
            std::process::id()
        ));

        match fs::create_dir(&path) {
            Ok(()) => return Ok(path),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
                continue;
            }
            Err(error) => return Err(error.into()),
        }
    }

    Err("cannot create a unique temporary directory".into())
}

fn initialize(path: &Path) -> Result<(), Box<dyn Error>> {
    let git = |arguments: &[&str]| crate::git::run(path, arguments);

    git(&["init", "--quiet", "--initial-branch=main", "--template="])?;

    fs::write(path.join(".git/test-global-config"), "")?;
    fs::write(path.join(".git/test-excludes"), "")?;
    fs::create_dir(path.join(".git/test-hooks"))?;
    fs::create_dir_all(path.join(".git/info"))?;

    git(&["config", "user.name", "Standardizer Tests"])?;
    git(&["config", "user.email", "tests@example.invalid"])?;
    git(&["config", "commit.gpgsign", "false"])?;
    git(&["config", "core.autocrlf", "false"])?;
    git(&[
        "config",
        "core.filemode",
        if cfg!(unix) { "true" } else { "false" },
    ])?;
    git(&["config", "core.excludesFile", ".git/test-excludes"])?;
    git(&["config", "core.hooksPath", ".git/test-hooks"])?;

    fs::write(
        path.join(".git/info/exclude"),
        "/target/\n/Cargo.lock\n/main.rs\n",
    )?;

    fs::write(
        path.join("Cargo.toml"),
        "[package]\nname = \"test-project\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[[bin]]\nname = \"test-project\"\npath = \"main.rs\"\n\n[workspace]\n",
    )?;

    fs::write(path.join("main.rs"), "fn main() {}\n")?;

    git(&["add", "--", "Cargo.toml"])?;
    git(&[
        "commit",
        "--quiet",
        "-m",
        "chore: initialize test repository",
    ])?;

    Ok(())
}

pub(crate) fn prepare(
    scenario: fn(&Path) -> Result<(), Box<dyn Error>>,
) -> Result<PathBuf, Box<dyn Error>> {
    let path = create()?;

    let result = initialize(&path).and_then(|()| scenario(&path));

    if let Err(error) = result {
        if let Err(cleanup_error) = fs::remove_dir_all(&path) {
            return Err(format!(
                "{error}; cleanup failed for {}: {cleanup_error}",
                path.display()
            )
            .into());
        }

        return Err(error);
    }

    Ok(path)
}
