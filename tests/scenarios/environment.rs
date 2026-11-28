use std::fs;

use crate::support::RepositoryInspector;

#[test]
fn prepared_repositories_are_independent() {
    let first = RepositoryInspector::new("tracked");
    let second = RepositoryInspector::new("tracked");

    assert_ne!(first.root(), second.root());

    fs::write(first.root().join("example.rs"), "modified\n")
        .expect("failed to modify test repository");

    assert_ne!(first.read("example.rs"), second.read("example.rs"));

    second.assert_status("example.rs", "A ");
}

#[test]
fn repository_inspector_contains_a_cargo_project() {
    let repository = RepositoryInspector::new("untracked");

    assert!(repository.exists("Cargo.toml"));
    assert!(repository.exists("main.rs"));

    assert_eq!(
        repository.git(&["show", "HEAD:Cargo.toml"]),
        repository.read("Cargo.toml")
    );

    assert_eq!(repository.read("main.rs"), "fn main() {}\n");

    assert_eq!(
        repository.git(&["check-ignore", "main.rs"]).trim(),
        "main.rs"
    );
}

#[test]
fn git_configuration_is_isolated_during_preparation() {
    let repository = RepositoryInspector::new("tracked");

    for (key, expected) in [
        ("commit.gpgsign", "false"),
        ("core.autocrlf", "false"),
        ("core.hooksPath", ".git/test-hooks"),
        ("core.excludesFile", ".git/test-excludes"),
    ] {
        assert_eq!(
            repository.git(&["config", "--local", "--get", key]).trim(),
            expected
        );
    }

    assert!(repository.exists(".git/test-hooks"));
    assert_eq!(repository.read(".git/test-global-config"), "");
    assert_eq!(repository.read(".git/test-excludes"), "");
}

#[test]
fn original_scenarios_do_not_create_standardizer_configuration() {
    for scenario in [
        "untracked",
        "tracked",
        "unstaged",
        "partial",
        "conflict",
        "invalid",
        "deletion-unstaged",
        "deletion-staged",
        "deletion-with-modification",
        "deletion-with-untracked",
    ] {
        let repository = RepositoryInspector::new(scenario);

        assert!(!repository.exists(".standardizer/team.json"));
        assert!(!repository.exists(".standardizer/dev.json"));
    }
}
