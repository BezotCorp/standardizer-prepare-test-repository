use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};

pub(crate) struct RepositoryInspector {
    root: PathBuf,
}

impl RepositoryInspector {
    pub(crate) fn new(scenario: &str) -> Self {
        Self::with_arguments(&[scenario])
    }

    pub(crate) fn with_arguments(arguments: &[&str]) -> Self {
        let output = Command::new(env!("CARGO_BIN_EXE_standardizer-prepare-test-repository"))
            .arg("--initiate")
            .args(arguments)
            .output()
            .expect("failed to execute repository preparer");

        assert!(
            output.status.success(),
            "preparation failed for {arguments:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );

        let stdout = String::from_utf8(output.stdout).expect("invalid preparer output");

        let repository = Self {
            root: PathBuf::from(stdout.trim()),
        };

        assert!(repository.root.is_dir());
        assert!(repository.root.join(".git").is_dir());

        assert_eq!(
            repository
                .git(&["rev-parse", "--is-inside-work-tree"])
                .trim(),
            "true"
        );

        repository
    }

    pub(crate) fn root(&self) -> &Path {
        &self.root
    }

    pub(crate) fn git(&self, arguments: &[&str]) -> String {
        let mut command = Command::new("git");

        command.current_dir(&self.root).args(arguments);

        for (key, _) in env::vars_os() {
            if key.to_string_lossy().starts_with("GIT_") {
                command.env_remove(key);
            }
        }

        command.env("GIT_CONFIG_NOSYSTEM", "1");
        command.env(
            "GIT_CONFIG_GLOBAL",
            self.root.join(".git/test-global-config"),
        );
        command.env("LC_ALL", "C");

        let output = command.output().expect("failed to execute Git");

        assert!(
            output.status.success(),
            "git {arguments:?} failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );

        String::from_utf8(output.stdout).expect("invalid Git output")
    }

    pub(crate) fn read(&self, path: &str) -> String {
        fs::read_to_string(self.root.join(path)).expect("failed to read prepared file")
    }

    pub(crate) fn exists(&self, path: &str) -> bool {
        self.root.join(path).exists()
    }

    pub(crate) fn status(&self) -> String {
        self.git(&["status", "--porcelain=v1", "--untracked-files=all"])
    }

    pub(crate) fn assert_status(&self, path: &str, status: &str) {
        let expected = format!("{status} {path}");
        let actual = self.status();

        assert!(
            actual.lines().any(|line| line == expected),
            "expected {expected:?}, actual Git status:\n{actual}"
        );
    }

    pub(crate) fn index(&self, path: &str) -> String {
        self.git(&["show", &format!(":{path}")])
    }
}

impl Drop for RepositoryInspector {
    fn drop(&mut self) {
        if let Err(error) = fs::remove_dir_all(&self.root) {
            eprintln!(
                "failed to remove test repository {}: {error}",
                self.root.display()
            );
        }
    }
}
