//! The keys of an `InlineEdit`.

/// What a key in an [`InlineEdit`](crate::InlineEdit)'s field does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum EditKey {
    Commit,
    Cancel,
    /// Left to the field (a letter, a newline in long text).
    Type,
}

/// What `key` does in an inline edit's field: Escape cancels; Enter
/// commits a line, and Ctrl or Cmd+Enter long text, where Enter alone is a
/// newline. A press while composing is the input method's.
pub fn edit_key(key: &str, multiline: bool, mod_held: bool, composing: bool) -> EditKey {
    match key {
        _ if composing => EditKey::Type,
        "Escape" => EditKey::Cancel,
        "Enter" if !multiline || mod_held => EditKey::Commit,
        _ => EditKey::Type,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_commit_a_line_and_long_text_by_their_own_chords() {
        assert_eq!(edit_key("Enter", false, false, false), EditKey::Commit);
        assert_eq!(edit_key("Enter", true, false, false), EditKey::Type);
        assert_eq!(edit_key("Enter", true, true, false), EditKey::Commit);
        assert_eq!(edit_key("Escape", true, false, false), EditKey::Cancel);
        assert_eq!(
            edit_key("Enter", false, false, true),
            EditKey::Type,
            "composing"
        );
        assert_eq!(edit_key("a", false, false, false), EditKey::Type);
    }
}
