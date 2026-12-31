//! A constant per class sockel's Sass styles, from sockel-style.
//!
//! This is a class module of the crate's own so that trug reads the crate's
//! components as a library's: `[style] prune` then drops the classes of those
//! an app never renders. Re-exporting the module instead keeps them all.

pub use sockel_style::class::*;
