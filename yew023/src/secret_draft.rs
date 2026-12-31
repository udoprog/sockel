//! What is typed in a `SecretInput` with `commit` and not yet the owner's.

use crate::Str;

/// The text the field shows in place of the owner's value, if any.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Draft {
    text: Option<Str>,
    typing: Option<Typing>,
}

/// An edit that is neither committed nor left.
#[derive(Clone, Debug, PartialEq)]
struct Typing {
    /// What the field showed before it.
    from: Str,
    /// Whether the owner's value changed since.
    behind: bool,
}

impl Draft {
    pub(crate) fn text(&self) -> Option<&Str> {
        self.text.as_ref()
    }

    /// `text` was typed over `shown`.
    pub(crate) fn typed(self, shown: Str, text: Str) -> Self {
        let from = Typing {
            from: shown,
            behind: false,
        };
        Self {
            text: Some(text),
            typing: self.typing.or(Some(from)),
        }
    }

    /// The owner's value changed: it replaces the text, but not while that
    /// is being typed.
    pub(crate) fn given(self) -> Self {
        match self.typing {
            Some(typing) => Self {
                text: self.text,
                typing: Some(Typing {
                    behind: true,
                    ..typing
                }),
            },
            None => Self::default(),
        }
    }

    /// `text` went to the owner. It is shown until the owner's value changes.
    pub(crate) fn committed(self, text: Str) -> Self {
        Self {
            text: Some(text),
            typing: None,
        }
    }

    /// The field lost the focus. An edit that came back to the text it
    /// started from is not committed, so it ends here. Any other is kept:
    /// a window that loses the focus blurs its field without a commit.
    pub(crate) fn left(self) -> Self {
        match &self.typing {
            Some(typing) if self.text.as_ref() == Some(&typing.from) => Self {
                text: self.text.filter(|_| !typing.behind),
                typing: None,
            },
            _ => self,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn typed(from: &str, text: &str) -> Draft {
        Draft::default().typed(from.to_owned().into(), text.to_owned().into())
    }

    fn shown(draft: &Draft) -> Option<&str> {
        draft.text().map(|text| &**text)
    }

    #[test]
    fn typed_text_outlives_a_new_value_until_it_is_committed() {
        let draft = typed("old", "ne").given();
        assert_eq!(shown(&draft), Some("ne"));
        let draft = draft.typed("ne".to_owned().into(), "new".to_owned().into());
        assert_eq!(shown(&draft.clone().given()), Some("new"));

        let draft = draft.committed("new".to_owned().into());
        assert_eq!(shown(&draft), Some("new"), "until the owner answers");
        assert_eq!(shown(&draft.given()), None);
    }

    #[test]
    fn a_field_nobody_types_in_follows_the_owner() {
        assert_eq!(shown(&Draft::default().given()), None);
        let cleared = typed("old", "ol").committed(String::new().into());
        assert_eq!(shown(&cleared), Some(""));
        assert_eq!(shown(&cleared.given()), None);
    }

    #[test]
    fn leaving_an_edit_that_was_undone_shows_the_owners_value() {
        let undone = typed("old", "ol").typed("ol".to_owned().into(), "old".to_owned().into());
        assert_eq!(shown(&undone.clone().given().left()), None);
        assert_eq!(shown(&undone.left().given()), None);
    }

    #[test]
    fn a_window_that_loses_the_focus_drops_nothing() {
        let draft = typed("old", "ne").given().left();
        assert_eq!(shown(&draft), Some("ne"));
        assert_eq!(shown(&draft.given()), Some("ne"));
    }
}
