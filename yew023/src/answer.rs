//! The answer a confirm put to its host resolves with.

use std::cell::RefCell;
use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;
use std::task::{Context, Poll, Waker};

#[derive(Default)]
struct Slot {
    value: Option<bool>,
    waker: Option<Waker>,
}

/// The sending end of an [`Answer`].
#[derive(Clone, Default)]
pub(crate) struct Reply(Rc<RefCell<Slot>>);

impl Reply {
    /// The first answer stands.
    pub(crate) fn send(&self, value: bool) {
        let mut slot = self.0.borrow_mut();
        if slot.value.is_none() {
            slot.value = Some(value);
            if let Some(waker) = slot.waker.take() {
                waker.wake();
            }
        }
    }
}

/// What [`ask`](crate::ask) returns: `true` when the user accepted, `false` when they
/// cancelled, or another question replaced theirs.
pub struct Answer(Reply);

impl Answer {
    /// What `reply` is sent.
    pub(crate) fn to(reply: Reply) -> Self {
        Self(reply)
    }
}

impl Future for Answer {
    type Output = bool;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<bool> {
        let mut slot = (self.0).0.borrow_mut();
        match slot.value {
            Some(value) => Poll::Ready(value),
            None => {
                slot.waker = Some(cx.waker().clone());
                Poll::Pending
            }
        }
    }
}

/// The question showing, and who is waiting for its answer.
#[derive(Default)]
pub(crate) struct Showing(Option<Reply>);

impl Showing {
    /// Shows another question; the one showing is answered `false`.
    pub(crate) fn replace(&mut self, reply: Reply) {
        if let Some(old) = self.0.replace(reply) {
            old.send(false);
        }
    }

    pub(crate) fn resolve(&mut self, value: bool) {
        if let Some(reply) = self.0.take() {
            reply.send(value);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(answer: Answer) -> Option<bool> {
        let mut answer = std::pin::pin!(answer);
        match answer
            .as_mut()
            .poll(&mut Context::from_waker(Waker::noop()))
        {
            Poll::Ready(value) => Some(value),
            Poll::Pending => None,
        }
    }

    #[test]
    fn the_host_resolves_confirm_and_cancel() {
        let mut showing = Showing::default();
        for (value, expected) in [(true, true), (false, false)] {
            let reply = Reply::default();
            let answer = Answer(reply.clone());
            showing.replace(reply);
            assert_eq!(run(Answer(answer.0.clone())), None);
            showing.resolve(value);
            assert_eq!(run(answer), Some(expected));
        }
    }

    #[test]
    fn a_new_question_cancels_the_one_showing() {
        let mut showing = Showing::default();
        let (first, second) = (Reply::default(), Reply::default());
        showing.replace(first.clone());
        showing.replace(second.clone());
        assert_eq!(run(Answer(first)), Some(false));
        assert_eq!(run(Answer(second.clone())), None);
        showing.resolve(true);
        assert_eq!(run(Answer(second)), Some(true));
    }

    #[test]
    fn the_first_answer_stands() {
        let reply = Reply::default();
        reply.send(true);
        reply.send(false);
        assert_eq!(run(Answer(reply)), Some(true));
    }
}
