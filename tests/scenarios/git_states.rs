use crate::support::RepositoryInspector;

#[test]
fn untracked_files_are_not_indexed() {
    let repository = RepositoryInspector::new("untracked");

    for path in [
        "example.rs",
        "example.js",
        "example.jsx",
        "example.ts",
        "example.tsx",
        "example.json",
        "example.jsonc",
        "example.css",
        "example.graphql",
        "example.gql",
        "example.txt",
    ] {
        assert!(repository.exists(path));
        repository.assert_status(path, "??");
    }
}

#[test]
fn tracked_files_are_added_to_the_index() {
    let repository = RepositoryInspector::new("tracked");

    for path in [
        "example.rs",
        "example.js",
        "example.jsx",
        "example.ts",
        "example.tsx",
        "example.json",
        "example.jsonc",
        "example.css",
        "example.graphql",
        "example.gql",
        "example.txt",
    ] {
        repository.assert_status(path, "A ");
        assert_eq!(repository.index(path), repository.read(path));
    }
}

#[test]
fn unstaged_changes_are_not_added_to_the_index() {
    let repository = RepositoryInspector::new("unstaged");

    repository.assert_status("example.rs", "AM");

    assert_eq!(repository.index("example.rs"), "fn main() {}\n");
    assert_eq!(
        repository.read("example.rs"),
        "fn main(){println!(\"modified\");}\n"
    );
}

#[test]
fn partially_staged_changes_preserve_both_versions() {
    let repository = RepositoryInspector::new("partial");

    repository.assert_status("example.rs", "MM");

    assert_eq!(
        repository.git(&["show", "HEAD:example.rs"]),
        "fn main() {}\n"
    );

    assert_eq!(
        repository.index("example.rs"),
        "fn main(){println!(\"staged\");}\n"
    );

    assert_eq!(
        repository.read("example.rs"),
        "fn main(){println!(\"working\");}\n"
    );
}

#[test]
fn conflict_contains_unresolved_git_entries() {
    let repository = RepositoryInspector::new("conflict");

    repository.assert_status("example.rs", "UU");

    let entries = repository.git(&["ls-files", "--unmerged"]);

    assert_eq!(entries.lines().count(), 3);
    assert!(repository.exists(".git/MERGE_HEAD"));

    let content = repository.read("example.rs");

    assert!(content.contains("<<<<<<<"));
    assert!(content.contains("======="));
    assert!(content.contains(">>>>>>>"));
}

#[test]
fn invalid_rust_source_is_indexed() {
    let repository = RepositoryInspector::new("invalid");

    repository.assert_status("example.rs", "A ");

    assert_eq!(repository.read("example.rs"), "fn main( {\n");
    assert_eq!(
        repository.index("example.rs"),
        repository.read("example.rs")
    );
}
