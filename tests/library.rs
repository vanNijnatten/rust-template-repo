//! Integration tests of the public library API.

use rust_template_repo::{Error, greeting, run};

/// Fixture: the name used by the tests below.
fn test_name() -> &'static str {
    "Ada"
}

#[test]
fn greeting_returns_hello_name() {
    assert_eq!(greeting(test_name()).unwrap(), "Hello, Ada!");
}

#[test]
fn greeting_rejects_blank_name() {
    assert!(matches!(greeting("  "), Err(Error::EmptyName)));
}

#[test]
fn run_writes_greeting_and_newline() {
    let mut out = Vec::new();
    run(test_name(), &mut out).unwrap();
    assert_eq!(String::from_utf8(out).unwrap(), "Hello, Ada!\n");
}

#[test]
#[ignore = "slow: run with cargo nextest run --run-ignored only"]
fn greeting_many_times() {
    for _ in 0..100_000 {
        assert_eq!(greeting(test_name()).unwrap(), "Hello, Ada!");
    }
}
