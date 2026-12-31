//! A timeout as a hook.

use yew::prelude::*;

use crate::timer::{Latest, Timer};

/// A hook that tells `expired` the `generation` after `ms` while `armed`,
/// restarted whenever the generation changes and cancelled when it goes.
/// The newest `expired` is the one told.
#[hook]
pub(crate) fn use_timeout(armed: bool, generation: u32, ms: u32, expired: Callback<u32>) {
    let latest = use_memo((), |()| Latest::new(Callback::<u32>::noop()));
    latest.set(expired);
    use_effect_with((armed, generation, ms), move |&(armed, generation, ms)| {
        let latest = (*latest).clone();
        let timer = armed
            .then(|| Timer::start(ms, move || latest.get().emit(generation)))
            .flatten();
        move || drop(timer)
    });
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use super::*;

    #[test]
    fn latest_callback_is_the_one_emitted() {
        let hits = Rc::new(RefCell::new(Vec::new()));
        let make = |tag: &'static str| {
            let hits = hits.clone();
            Callback::from(move |g: u32| hits.borrow_mut().push((tag, g)))
        };
        let latest = Latest::new(make("old"));
        let timer_side = latest.clone();
        latest.set(make("new"));
        timer_side.get().emit(7);
        assert_eq!(*hits.borrow(), [("new", 7)]);
    }
}
