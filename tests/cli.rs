use assert_cmd::Command;
use predicates::prelude::*;

#[test]
fn dies_no_arg() {
    let mut cmd = Command::cargo_bin("echor").unwrap();
    cmd.assert()
        .failure()
        .stderr(predicate::str::contains("Usage"));
}

#[test]
fn run() {
    let mut cmd = Command::cargo_bin("echor").unwrap();
    cmd.arg("hhello").assert().success();
}
