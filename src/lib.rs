//! Rust Template Repo starter library.
//!
//! Builds greetings. The library never prints or exits on its own: [`run`] writes to any
//! [`std::io::Write`], and errors are returned as [`Error`].

use std::io::Write;

/// Errors returned by the library.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// The name to greet was empty or only whitespace.
    #[error("name must not be empty")]
    EmptyName,
    /// Writing the output failed.
    #[error("failed to write output")]
    Io(#[from] std::io::Error),
}

/// Builds the greeting for `name`.
///
/// The name is used as given; it is only checked, not trimmed.
///
/// # Errors
///
/// Returns [`Error::EmptyName`] when `name` is empty after trimming whitespace.
///
/// # Examples
///
/// ```
/// use rust_template_repo::greeting;
///
/// assert_eq!(greeting("Ada")?, "Hello, Ada!");
/// # Ok::<(), rust_template_repo::Error>(())
/// ```
pub fn greeting(name: &str) -> Result<String, Error> {
    if name.trim().is_empty() {
        return Err(Error::EmptyName);
    }
    tracing::debug!(name, "building greeting");
    Ok(format!("Hello, {name}!"))
}

/// Writes the greeting for `name` and a newline to `out`.
///
/// Takes any [`Write`], so tests can pass a `Vec<u8>` instead of stdout.
///
/// # Errors
///
/// Returns [`Error::EmptyName`] for a blank name, or [`Error::Io`] when writing fails.
pub fn run(name: &str, out: &mut impl Write) -> Result<(), Error> {
    let text = greeting(name)?;
    writeln!(out, "{text}")?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn greeting_keeps_surrounding_whitespace() {
        assert_eq!(greeting(" Ada ").unwrap(), "Hello,  Ada !");
    }

    #[test]
    fn greeting_rejects_whitespace_only() {
        assert!(matches!(greeting(" \t\n"), Err(Error::EmptyName)));
    }

    #[test]
    // `unwrap` panics with the Debug form of the error, i.e. the variant name.
    #[should_panic(expected = "EmptyName")]
    fn greeting_of_empty_name_panics_on_unwrap() {
        greeting("").unwrap();
    }

    #[test]
    fn greeting_works_with_question_mark() -> Result<(), Error> {
        assert_eq!(greeting("Grace")?, "Hello, Grace!");
        Ok(())
    }

    #[test]
    fn run_writes_into_test_double() {
        let mut out: Vec<u8> = Vec::new();
        run("Ada", &mut out).unwrap();
        assert_eq!(out, b"Hello, Ada!\n");
    }
}
