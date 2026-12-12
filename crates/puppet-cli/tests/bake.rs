use std::process::Command;

fn bake() -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_puppet"));
    command.arg("bake").env_remove("PUPPET_INPUT");
    command
}

#[test]
fn uses_input_from_environment() {
    let output = bake().env("PUPPET_INPUT", "env.puppet").output().unwrap();

    assert!(output.status.success(), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stderr).contains("env.puppet"));
}

#[test]
fn positional_input_overrides_environment() {
    let output = bake()
        .arg("cli.puppet")
        .env("PUPPET_INPUT", "env.puppet")
        .output()
        .unwrap();

    assert!(output.status.success(), "{output:?}");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("cli.puppet"), "{stderr}");
    assert!(!stderr.contains("env.puppet"), "{stderr}");
}

#[test]
fn rejects_missing_input() {
    let output = bake().output().unwrap();

    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("<INPUT>"));
}
