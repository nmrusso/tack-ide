/// Whether `a` and `b` name the same environment variable: regardless of case on Windows, where
/// the user's search path is usually spelled `Path` and every program reads it as `PATH`;
/// exactly elsewhere.
pub fn is_same_variable(a: &str, b: &str) -> bool {
    if cfg!(windows) {
        a.eq_ignore_ascii_case(b)
    } else {
        a == b
    }
}

/// The value of the last variable of `variables` named `name` ([`is_same_variable`]).
pub fn variable_value<'a>(variables: &'a [(String, String)], name: &str) -> Option<&'a str> {
    variables
        .iter()
        .rev()
        .find(|(key, _)| is_same_variable(key, name))
        .map(|(_, value)| value.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_is_the_same_variable_as_itself() {
        assert!(is_same_variable("PATH", "PATH"));
        assert!(!is_same_variable("PATH", "HOME"));
    }

    #[test]
    fn the_case_of_a_name_matters_only_off_windows() {
        assert_eq!(is_same_variable("Path", "PATH"), cfg!(windows));
    }

    #[test]
    fn the_last_variable_of_a_name_is_its_value() {
        let variables = vec![
            ("PATH".to_owned(), "/a".to_owned()),
            ("HOME".to_owned(), "/home".to_owned()),
            ("PATH".to_owned(), "/b".to_owned()),
        ];

        assert_eq!(variable_value(&variables, "PATH"), Some("/b"));
        assert_eq!(variable_value(&variables, "SHELL"), None);
    }

    #[test]
    fn on_windows_the_path_is_found_whatever_its_case() {
        let variables = vec![("Path".to_owned(), r"C:\Windows".to_owned())];

        let expected = cfg!(windows).then_some(r"C:\Windows");
        assert_eq!(variable_value(&variables, "PATH"), expected);
    }
}
