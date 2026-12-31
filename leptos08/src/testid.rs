//! The attribute the components write their test ids to.

use leptos::prelude::*;

use crate::props::own;
pub(crate) use crate::test_attr::ATTR;

/// `testid` with `part` after it.
pub(crate) fn part_testid(testid: MaybeProp<String>, part: &'static str) -> MaybeProp<String> {
    MaybeProp::derive(move || own(testid).map(|testid| format!("{testid}-{part}")))
}
