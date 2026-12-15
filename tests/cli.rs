//! Tests of the command-line binary's behavior (contracts/cli.md).

use std::process::{Command, Output};

/// Runs the binary with `args` and with `RUST_LOG` unset.
fn run_cli(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_rust-template-repo"))
        .args(args)
        .env_remove("RUST_LOG")
        .output()
        .expect("failed to run the binary")
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

#[test]
fn no_arguments_greets_the_world() {
    let output = run_cli(&[]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), "Hello, world!\n");
}

#[test]
fn name_option_greets_that_name() {
    let output = run_cli(&["--name", "Ada"]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), "Hello, Ada!\n");
}

#[test]
fn version_prints_name_and_version() {
    let output = run_cli(&["--version"]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output).trim_end(), "rust-template-repo 0.1.0");
}

#[test]
fn help_lists_the_name_option() {
    let output = run_cli(&["--help"]);
    assert_eq!(output.status.code(), Some(0));
    assert!(stdout(&output).contains("--name"));
}

#[test]
fn blank_name_fails_with_actionable_error() {
    let output = run_cli(&["--name", "  "]);
    assert_eq!(output.status.code(), Some(1));
    let err = stderr(&output);
    assert!(err.contains("name must not be empty"), "stderr: {err}");
    assert!(err.contains("--name <NAME>"), "stderr: {err}");
    assert!(output.stdout.is_empty());
}

#[test]
fn unknown_option_is_a_usage_error() {
    let output = run_cli(&["--bogus"]);
    assert_eq!(output.status.code(), Some(2));
}

#[test]
fn verbose_does_not_change_stdout() {
    let output = run_cli(&["-vv"]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output), "Hello, world!\n");
}
