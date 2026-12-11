use crate::support::RepositoryInspector;
use std::process::Command;

fn metadata(repository: &RepositoryInspector, manifest: &str) -> String {
    let output = Command::new("cargo")
        .current_dir(repository.root())
        .args([
            "metadata",
            "--manifest-path",
            manifest,
            "--no-deps",
            "--format-version=1",
            "--locked",
            "--offline",
        ])
        .output()
        .expect("failed to execute cargo metadata");

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );

    String::from_utf8(output.stdout).expect("invalid metadata")
}

#[test]
fn independent_crates_without_root_manifest() {
    let repository = RepositoryInspector::with_arguments(&[
        "tracked", "--crate", "first", "2024", "--crate", "second", "2024",
    ]);

    assert!(!repository.exists("Cargo.toml"));

    for (directory, edition) in [("first", "2024"), ("second", "2024")] {
        let manifest = format!("{directory}/Cargo.toml");
        let source = format!("{directory}/src/lib.rs");

        assert!(repository.exists(&manifest));
        assert!(repository.read(&source).contains("async fn"));
        assert_eq!(repository.index(&source), repository.read(&source));
        repository.assert_status(&source, "M ");

        assert!(metadata(&repository, &manifest).contains(&format!("\"edition\":\"{edition}\"")));
    }

    repository.assert_status("example.rs", "A ");
}

#[test]
fn workspace_with_inherited_edition() {
    let repository = RepositoryInspector::with_arguments(&[
        "tracked",
        "--workspace",
        "2024",
        "--crate",
        "first",
        "inherit",
        "--crate",
        "second",
        "2024",
    ]);

    assert!(repository.exists("Cargo.toml"));

    assert!(
        repository
            .read("first/Cargo.toml")
            .contains("edition.workspace = true")
    );

    let result = metadata(&repository, "Cargo.toml");

    assert!(result.contains("\"edition\":\"2024\""));
}

#[test]
fn repository_without_cargo() {
    let repository = RepositoryInspector::with_arguments(&["tracked", "--no-cargo"]);

    assert!(!repository.exists("Cargo.toml"));
    assert!(!repository.exists("main.rs"));
    repository.assert_status("example.rs", "A ");
}

#[test]
fn inherited_edition_without_workspace_is_rejected() {
    let output = Command::new(env!("CARGO_BIN_EXE_standardizer-prepare-test-repository"))
        .args(["tracked", "--crate", "first", "inherit"])
        .output()
        .expect("failed to execute repository preparer");

    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
}

#[test]
fn duplicate_crate_directory_is_rejected() {
    let output = Command::new(env!("CARGO_BIN_EXE_standardizer-prepare-test-repository"))
        .args([
            "tracked", "--crate", "first", "2024", "--crate", "first", "2024",
        ])
        .output()
        .expect("failed to execute repository preparer");

    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
}

#[test]
fn root_crate_with_nested_independent_crate() {
    let repository = RepositoryInspector::with_arguments(&[
        "tracked", "--crate", ".", "2024", "--crate", "nested", "2024",
    ]);

    assert!(repository.exists("Cargo.toml"));
    assert!(repository.exists("nested/Cargo.toml"));

    assert!(metadata(&repository, "Cargo.toml").contains("test-crate-0"));
    assert!(metadata(&repository, "nested/Cargo.toml").contains("test-crate-1"));

    repository.assert_status("src/lib.rs", "M ");
    repository.assert_status("nested/src/lib.rs", "M ");
}

#[test]
fn earlier_editions_are_accepted_by_the_preparer() {
    for edition in ["2015", "2018", "2021", "2023"] {
        let expected = format!("edition = \"{edition}\"");

        let repository =
            RepositoryInspector::with_arguments(&["tracked", "--crate", "first", edition]);

        assert!(repository.read("first/Cargo.toml").contains(&expected));

        let repository = RepositoryInspector::with_arguments(&[
            "tracked",
            "--workspace",
            edition,
            "--crate",
            "first",
            "inherit",
        ]);

        assert!(repository.read("Cargo.toml").contains(&expected));
        assert!(
            repository
                .read("first/Cargo.toml")
                .contains("edition.workspace = true")
        );
    }
}

#[test]
fn malformed_editions_are_rejected() {
    for edition in ["", "24", "20240", "abcd", "20a4"] {
        for arguments in [
            vec!["tracked", "--crate", "first", edition],
            vec![
                "tracked",
                "--workspace",
                edition,
                "--crate",
                "first",
                "inherit",
            ],
        ] {
            let output = Command::new(env!("CARGO_BIN_EXE_standardizer-prepare-test-repository"))
                .args(arguments)
                .output()
                .expect("failed to execute repository preparer");

            assert!(!output.status.success());
            assert!(output.stdout.is_empty());
        }
    }
}

#[test]
fn future_editions_are_accepted_by_the_preparer() {
    let repository = RepositoryInspector::with_arguments(&["tracked", "--crate", "future", "2027"]);

    assert!(
        repository
            .read("future/Cargo.toml")
            .contains("edition = \"2027\"")
    );
}
