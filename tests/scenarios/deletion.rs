use crate::support::RepositoryInspector;

#[test]
fn unstaged_deletion_preserves_the_index_entry() {
    let repository = RepositoryInspector::new("deletion-unstaged");

    assert!(!repository.exists("example.rs"));
    assert!(repository.exists("other.rs"));

    assert_eq!(repository.status(), " D example.rs\n");

    assert_eq!(
        repository.index("example.rs"),
        repository.git(&["show", "HEAD:example.rs"])
    );

    assert_eq!(repository.index("other.rs"), repository.read("other.rs"));
}

#[test]
fn staged_deletion_removes_the_index_entry() {
    let repository = RepositoryInspector::new("deletion-staged");

    assert!(!repository.exists("example.rs"));
    assert!(repository.exists("other.rs"));

    assert_eq!(repository.status(), "D  example.rs\n");

    assert!(repository.git(&["ls-files", "--", "example.rs"]).is_empty());

    assert_eq!(
        repository.git(&["show", "HEAD:example.rs"]),
        "fn main(){println!(\"example\");}\n"
    );

    assert_eq!(repository.index("other.rs"), repository.read("other.rs"));
}

#[test]
fn unstaged_deletion_coexists_with_unstaged_modification() {
    let repository = RepositoryInspector::new("deletion-with-modification");

    assert!(!repository.exists("example.rs"));

    assert_eq!(repository.status(), " D example.rs\n M other.rs\n");

    assert_eq!(
        repository.index("example.rs"),
        repository.git(&["show", "HEAD:example.rs"])
    );

    assert_eq!(repository.index("other.rs"), "fn main() {}\n");

    assert_eq!(
        repository.read("other.rs"),
        "fn main(){println!(\"modified\");}\n"
    );
}

#[test]
fn unstaged_deletion_coexists_with_untracked_file() {
    let repository = RepositoryInspector::new("deletion-with-untracked");

    assert!(!repository.exists("example.rs"));

    assert_eq!(repository.status(), " D example.rs\n?? untracked.rs\n");

    assert_eq!(
        repository.index("example.rs"),
        repository.git(&["show", "HEAD:example.rs"])
    );

    assert_eq!(
        repository.read("untracked.rs"),
        "fn main(){println!(\"untracked\");}\n"
    );

    assert!(
        repository
            .git(&["ls-files", "--", "untracked.rs"])
            .is_empty()
    );

    assert_eq!(repository.index("other.rs"), repository.read("other.rs"));
}
