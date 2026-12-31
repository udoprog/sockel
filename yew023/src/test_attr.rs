//! The attribute every framework's components write their test ids to:
//! `data-testid` unless the app builds with `SOCKEL_TEST_ID_ATTR` set.

/// The attribute name test ids are written to.
pub(crate) const ATTR: &str = {
    let name = match option_env!("SOCKEL_TEST_ID_ATTR") {
        Some(name) => name,
        None => "data-testid",
    };
    assert!(
        valid(name),
        "SOCKEL_TEST_ID_ATTR is not a valid attribute name (letters, digits, `_`, `:`, `.`, `-`; not starting with a digit, `.` or `-`)"
    );
    name
};

/// Whether `name` is usable as an HTML attribute name written to the DOM:
/// non-empty, ASCII, starting with a letter, `_` or `:`, then letters,
/// digits, `_`, `:`, `.` or `-`.
const fn valid(name: &str) -> bool {
    let mut bytes = name.as_bytes();
    if bytes.is_empty() {
        return false;
    }
    let mut first = true;
    while let [b, tail @ ..] = bytes {
        let b = *b;
        let head = b.is_ascii_alphabetic() || b == b'_' || b == b':';
        let rest = b.is_ascii_digit() || b == b'.' || b == b'-';
        if !(head || (!first && rest)) {
            return false;
        }
        first = false;
        bytes = tail;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_names() {
        assert!(valid("data-testid"));
        assert!(valid("data-test"));
        assert!(valid("x:y.z_1"));
        assert!(!valid(""));
        assert!(!valid("1a"));
        assert!(!valid("-a"));
        assert!(!valid("a b"));
        assert!(!valid("a=b"));
        assert!(!valid("a\"b"));
        assert!(!valid("é"));
    }
}
