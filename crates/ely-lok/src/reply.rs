//! Errors for logs: only bare system errors keep their words.

use std::io;

/// `error` for a log: words only from the system itself.
pub fn logged(error: &io::Error) -> String {
    // Any payload may hold a worker reply or document text.
    match error.get_ref() {
        None => error.to_string(),
        Some(_) => format!("{:?} (words withheld)", error.kind()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_bare_system_error_keeps_its_words() {
        let reply = io::Error::other("cell A1 says Q4 salary");
        let parsed = io::Error::new(
            io::ErrorKind::InvalidData,
            r#"a layer has no bounds: {"text":"Q4 salary"}"#,
        );
        let wrapped = io::Error::other(format!("tab 3: {reply}"));
        for error in [&reply, &parsed, &wrapped] {
            let line = logged(error);
            assert!(!line.contains("Q4"), "{line}");
        }
        assert_eq!(logged(&parsed), "InvalidData (words withheld)");
        let system = io::Error::from_raw_os_error(2);
        assert_eq!(logged(&system), system.to_string());
        assert_eq!(
            logged(&io::Error::from(io::ErrorKind::TimedOut)),
            io::Error::from(io::ErrorKind::TimedOut).to_string()
        );
    }
}
