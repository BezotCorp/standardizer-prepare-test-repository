use crate::support::RepositoryInspector;

#[test]
fn team_configuration_is_indexed() {
    let repository = RepositoryInspector::new("configuration-team");

    let path = ".standardizer/team.json";

    repository.assert_status(path, "A ");

    assert_eq!(repository.read(path), "{\"deletion\":\"ignore\"}\n");

    assert_eq!(repository.index(path), repository.read(path));
    assert!(!repository.exists(".standardizer/dev.json"));
}

#[test]
fn developer_configuration_is_untracked() {
    let repository = RepositoryInspector::new("configuration-developer");

    let path = ".standardizer/dev.json";

    repository.assert_status(path, "??");

    assert_eq!(repository.read(path), "{\"deletion\":\"ignore\"}\n");

    assert!(!repository.exists(".standardizer/team.json"));
}

#[test]
fn team_and_developer_configurations_coexist() {
    let repository = RepositoryInspector::new("configuration-both");

    repository.assert_status(".standardizer/team.json", "A ");
    repository.assert_status(".standardizer/dev.json", "??");

    assert_eq!(
        repository.read(".standardizer/team.json"),
        "{\"deletion\":\"ignore\"}\n"
    );

    assert_eq!(repository.read(".standardizer/dev.json"), "{}\n");
}

#[test]
fn invalid_configuration_contains_malformed_json() {
    let repository = RepositoryInspector::new("configuration-invalid");

    let path = ".standardizer/team.json";

    repository.assert_status(path, "A ");

    assert_eq!(repository.read(path), "{\n");
    assert_eq!(repository.index(path), repository.read(path));
}

#[test]
fn tracked_developer_configuration_is_indexed() {
    let repository = RepositoryInspector::new("configuration-tracked-developer");

    let path = ".standardizer/dev.json";

    repository.assert_status(path, "A ");

    assert_eq!(repository.read(path), "{\"deletion\":\"ignore\"}\n");

    assert_eq!(repository.index(path), repository.read(path));
}
