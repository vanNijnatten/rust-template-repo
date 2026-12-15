//! Rust Template Repo starter library.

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
    #[should_panic(expected = "name must not be empty")]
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
