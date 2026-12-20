//! Renderer-independent events. A renderer supplies the target's path in
//! the tree it has applied, and honors the control flags on the native event.

use crate::runtime::Runaway;
use ui::diff::Patch;
use ui::element::Element;

/// Text belongs to the renderer for the duration of the dispatch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event<'a> {
    Click { x: i32, y: i32 },
    Input { value: &'a str },
    Submit,
    KeyDown { key: &'a str },
}

impl Event<'_> {
    /// Find the whole route before invoking a handler. A missing child or
    /// text target must not accidentally trigger an ancestor.
    pub(super) fn handlers<'a>(self, mut tree: &'a Element, path: &[usize]) -> Vec<&'a str> {
        let attribute = match self {
            Self::Click { .. } => "data-on-click",
            Self::Input { .. } => "data-on-input",
            Self::Submit => "data-on-submit",
            Self::KeyDown { .. } => "data-on-keydown",
        };
        let mut names = Vec::new();
        let mut steps = path.iter();
        while let Element::Node(node) = tree {
            if let Some((_, name)) = node.attrs().iter().find(|(key, _)| key == attribute) {
                names.push(name.as_str());
            }
            let Some(&index) = steps.next() else {
                return names;
            };
            let Some(child) = node.children().get(index) else {
                break;
            };
            tree = child;
        }
        Vec::new()
    }
}

/// Shared by the handlers for one event. Cancelling the default action
/// still lets ancestors run. Stopping propagation leaves the default alone.
#[derive(Default, Debug)]
pub struct Control {
    stopped: bool,
    prevented: bool,
}

impl Control {
    pub fn stop_propagation(&mut self) {
        self.stopped = true;
    }

    pub fn prevent_default(&mut self) {
        self.prevented = true;
    }

    pub fn propagation_stopped(&self) -> bool {
        self.stopped
    }

    pub fn default_prevented(&self) -> bool {
        self.prevented
    }
}

/// The renderer can honor cancellation even if a chain of messages ran away.
#[must_use]
pub struct EventResult {
    pub control: Control,
    pub patches: Result<Vec<Patch>, Runaway>,
}
