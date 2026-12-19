//! The app runtime: messages in, patches out.
//!
//! Owns: the `App` trait, `Outbox` and `Runtime`, which runs an app's
//! messages in order and diffs the view once they are all handled.
//! Never absorbs: any platform call. A renderer passes events in by name and
//! applies the patches that come back; only that step is trusted.
//! The properties it keeps, tested in `tests.rs`: messages run first in,
//! first out, follow-ups included; applying the patches to what was shown
//! gives the view of the new state; a run that never settles stops at
//! `MAX_MESSAGES` and changes nothing that is shown.

use ui::diff::{diff, Patch};
use ui::element::Element;

/// The most messages one dispatch handles, follow-ups included.
pub const MAX_MESSAGES: usize = 10_000;

/// Messages an update sends on, handled after it in the same dispatch.
pub struct Outbox<M> {
    queued: Vec<M>,
}

impl<M> Outbox<M> {
    pub fn send(&mut self, msg: M) {
        self.queued.push(msg);
    }
}

/// An app in the Elm style that RFC 0058 prefers for proofs: state, the
/// messages that change it, and a pure view.
pub trait App {
    type State;
    type Msg;

    /// Handles one message. Pure but for `state` and `send`.
    fn update(state: &mut Self::State, msg: Self::Msg, send: &mut Outbox<Self::Msg>);

    /// What the state looks like.
    fn view(state: &Self::State) -> Element;

    /// The message an event names. An element asks for one with an attribute
    /// such as `data-on-click="add"`; the renderer passes `"add"` here.
    fn message(name: &str) -> Option<Self::Msg>;
}

/// A dispatch sent messages on forever.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Runaway;

/// An app, its state and the tree on screen.
pub struct Runtime<A: App> {
    state: A::State,
    shown: Element,
}

impl<A: App> Runtime<A> {
    /// Starts an app. The tree to show first is `shown()`.
    pub fn new(state: A::State) -> Runtime<A> {
        let shown = A::view(&state);
        Runtime { state, shown }
    }

    pub fn state(&self) -> &A::State {
        &self.state
    }

    pub fn shown(&self) -> &Element {
        &self.shown
    }

    /// Handles `msg` and every message it sends on, then gives the patches
    /// from the tree shown to the new view. On `Runaway` the state has the
    /// messages handled so far, and the tree shown is unchanged.
    pub fn dispatch(&mut self, msg: A::Msg) -> Result<Vec<Patch>, Runaway> {
        let mut queue = std::collections::VecDeque::from([msg]);
        let mut handled = 0;
        while let Some(next) = queue.pop_front() {
            if handled == MAX_MESSAGES {
                return Err(Runaway);
            }
            handled += 1;
            let mut outbox = Outbox { queued: Vec::new() };
            A::update(&mut self.state, next, &mut outbox);
            queue.extend(outbox.queued);
        }
        let view = A::view(&self.state);
        let patches = diff(&self.shown, &view);
        self.shown = view;
        Ok(patches)
    }

    /// Handles the event an element named. `None` when the app knows no
    /// such message, which changes nothing.
    pub fn event(&mut self, name: &str) -> Option<Result<Vec<Patch>, Runaway>> {
        let msg = A::message(name)?;
        Some(self.dispatch(msg))
    }
}
