//! Code in messages.

const CODE_LENGTH: usize = 60;

/// Returns the code on one line, without its end if it is long.
pub(crate) fn shorten(code: &[u8]) -> String {
    let code = String::from_utf8_lossy(code).split_whitespace().collect::<Vec<_>>().join(" ");
    if code.chars().count() <= CODE_LENGTH {
        return code;
    }

    let start: String = code.chars().take(CODE_LENGTH - 3).collect();

    format!("{}...", start.trim_end())
}

#[cfg(test)]
mod tests {
    use pretty_assertions::assert_eq;

    use super::*;

    #[test]
    fn code_is_on_one_line_and_within_the_limit() {
        assert_eq!(shorten(b"$a\n    + $b"), "$a + $b");
        assert_eq!(shorten("é".repeat(60).as_bytes()), "é".repeat(60));
        assert_eq!(shorten("é".repeat(61).as_bytes()), format!("{}...", "é".repeat(57)));
    }
}
