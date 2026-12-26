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
        .args(["--initiate", "unknown-scenario"])
        .output()
        .expect("failed to execute repository preparer");

    assert!(!output.status.success());
    assert!(output.stdout.is_empty());

    assert!(String::from_utf8_lossy(&output.stderr).contains("unknown preparation scenario"));
}

#[test]
fn additional_arguments_are_rejected() {
    let output = Command::new(env!("CARGO_BIN_EXE_standardizer-prepare-test-repository"))
        .args(["--initiate", "tracked", "unexpected"])
        .output()
        .expect("failed to execute repository preparer");

    assert!(!output.status.success());
    assert!(output.stdout.is_empty());

    assert!(String::from_utf8_lossy(&output.stderr).contains("unexpected additional argument"));
}

#[test]
fn initiate_without_scenario_is_rejected() {
    let output = Command::new(env!("CARGO_BIN_EXE_standardizer-prepare-test-repository"))
        .arg("--initiate")
        .output()
        .expect("failed to execute repository preparer");

    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).contains("missing preparation scenario"));
}

#[test]
fn implicit_initiation_is_rejected() {
    let output = Command::new(env!("CARGO_BIN_EXE_standardizer-prepare-test-repository"))
        .arg("tracked")
        .output()
        .expect("failed to execute repository preparer");

    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).contains("usage:"));
}

#[test]
fn version_is_reported() {
    let expected = format!("{} {}\n", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));

    for argument in ["--version", "-V"] {
        let output = Command::new(env!("CARGO_BIN_EXE_standardizer-prepare-test-repository"))
            .arg(argument)
            .output()
            .expect("failed to execute repository preparer");

        assert!(output.status.success());
        assert!(output.stderr.is_empty());
        assert_eq!(
            String::from_utf8(output.stdout)
                .expect("invalid version output")
                .trim_end(),
            expected.trim_end()
        );
    }
}

#[test]
fn version_with_additional_arguments_is_rejected() {
    for argument in ["--version", "-V"] {
        let output = Command::new(env!("CARGO_BIN_EXE_standardizer-prepare-test-repository"))
            .args([argument, "unexpected"])
            .output()
            .expect("failed to execute repository preparer");

        assert!(!output.status.success());
        assert!(output.stdout.is_empty());
        assert!(String::from_utf8_lossy(&output.stderr).contains("unexpected additional argument"));
    }
}
