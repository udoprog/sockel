//! The shared tone vocabulary, compiled with every feature.

use crate::class;

/// The one tone vocabulary of marks and messages: a modifier class that
/// only sets `--tone` (from `--accent`, `--success`, `--warning` or
/// `--danger`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum Tone {
    /// The muted text colour; no class.
    #[default]
    Neutral,
    Accent,
    Success,
    Warning,
    Danger,
    /// The accent, its dot pulsing while the work runs.
    Busy,
    /// A value that is not set: outlined, no fill.
    Unset,
}

impl Tone {
    pub(crate) fn class(self) -> Option<&'static str> {
        match self {
            Tone::Neutral => None,
            Tone::Accent => Some(class::ACCENT),
            Tone::Success => Some(class::SUCCESS),
            Tone::Warning => Some(class::WARNING),
            Tone::Danger => Some(class::DANGER),
            Tone::Busy => Some(class::BUSY),
            Tone::Unset => Some(class::UNSET),
        }
    }
}
