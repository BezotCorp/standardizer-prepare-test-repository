use std::process::Command;

#[test]
fn missing_scenario_is_rejected() {
    let output = Command::new(env!("CARGO_BIN_EXE_standardizer-prepare-test-repository"))
        .output()
        .expect("failed to execute repository preparer");

    assert!(!output.status.success());
    assert!(output.stdout.is_empty());

    assert!(String::from_utf8_lossy(&output.stderr).contains("usage:"));
}

#[test]
fn unknown_scenario_is_rejected() {
    let output = Command::new(env!("CARGO_BIN_EXE_standardizer-prepare-test-repository"))
        .arg("unknown-scenario")
        .output()
        .expect("failed to execute repository preparer");

    assert!(!output.status.success());
    assert!(output.stdout.is_empty());

    assert!(String::from_utf8_lossy(&output.stderr).contains("unknown preparation scenario"));
}

#[test]
fn additional_arguments_are_rejected() {
    let output = Command::new(env!("CARGO_BIN_EXE_standardizer-prepare-test-repository"))
        .args(["tracked", "unexpected"])
        .output()
        .expect("failed to execute repository preparer");

    assert!(!output.status.success());
    assert!(output.stdout.is_empty());

    assert!(String::from_utf8_lossy(&output.stderr).contains("unexpected additional argument"));
}
