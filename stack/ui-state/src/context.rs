//! Values a component makes available to its descendants by type.
//! A child inherits its parent's bindings. A nearer provider hides only
//! the binding of the same type, and only in that subtree.

use std::any::{Any, TypeId, type_name};
use std::collections::BTreeMap;
use std::fmt;
use std::rc::Rc;

/// No ancestor provided the requested type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Missing(pub &'static str);

impl fmt::Display for Missing {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "no context provider for {}", self.0)
    }
}

impl std::error::Error for Missing {}

/// An immutable scope. Cloning a scope shares its table. Adding a provider
/// copies the table of handles, so the values themselves need not be Clone.
#[derive(Clone, Default)]
pub struct Context {
    values: Rc<BTreeMap<TypeId, Rc<dyn Any>>>,
}

impl Context {
    pub fn new() -> Self {
        Self::default()
    }

    /// Use the returned scope when building the provider's subtree.
    #[must_use]
    pub fn provide<T: Any>(&self, value: T) -> Self {
        let mut values = (*self.values).clone();
        values.insert(TypeId::of::<T>(), Rc::new(value));
        Self {
            values: Rc::new(values),
        }
    }

    /// Borrow the nearest value of exactly this type. For a signal, read
    /// the returned handle through the memo or effect's tracking context.
    pub fn get<T: Any>(&self) -> Result<&T, Missing> {
        self.values
            .get(&TypeId::of::<T>())
            .and_then(|value| value.downcast_ref::<T>())
            .ok_or_else(|| Missing(type_name::<T>()))
    }
}
