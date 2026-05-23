use assert_cmd::Command;
use predicates::prelude::*;

fn command() -> Command {
    Command::cargo_bin(env!("CARGO_PKG_NAME")).unwrap()
}

#[test]
fn greet_defaults_to_world() {
    let mut cmd = command();

    cmd.arg("greet")
        .assert()
        .success()
        .stdout(predicate::str::contains("Hello, world!"));
}

#[test]
fn greet_outputs_json() {
    let mut cmd = command();

    cmd.args(["greet", "--name", "Kota", "--format", "json"])
        .assert()
        .success()
        .stdout(predicate::str::contains("\"name\": \"Kota\""))
        .stdout(predicate::str::contains("\"message\": \"Hello, Kota!\""));
}
