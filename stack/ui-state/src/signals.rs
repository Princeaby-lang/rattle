//! Signals: values that remember who read them, so a write wakes exactly
//! those readers.
//!
//! Owns: `Signals<T>`, the `Signal` handle, subscriptions and the woken list.
//! Never absorbs: rendering or message scheduling, which are `runtime.rs`.
//! The properties it keeps, tested in `tests.rs` and to become contracts:
//! a write wakes every reader of that signal once, in the order they first
//! read it, and no one else; a handle to a dropped signal reads nothing,
//! never the value that later took its slot.

/// A handle to one signal. The generation tells a dropped signal from the
/// one that reuses its slot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Signal {
    slot: usize,
    generation: u32,
}

/// Whoever reads signals: a component, an effect. The caller picks the ids.
pub type Reader = usize;

/// The handle names a signal that was dropped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Dropped(pub Signal);

struct Slot<T> {
    value: Option<T>,
    generation: u32,
    readers: Vec<Reader>,
}

/// Every signal of one value type, with their readers.
pub struct Signals<T> {
    slots: Vec<Slot<T>>,
    free: Vec<usize>,
    woken: Vec<Reader>,
}

impl<T> Default for Signals<T> {
    fn default() -> Self {
        Signals::new()
    }
}

impl<T> Signals<T> {
    pub fn new() -> Signals<T> {
        Signals { slots: Vec::new(), free: Vec::new(), woken: Vec::new() }
    }

    /// A new signal holding `value`.
    pub fn create(&mut self, value: T) -> Signal {
        match self.free.pop() {
            Some(slot) => {
                let it = &mut self.slots[slot];
                it.value = Some(value);
                Signal { slot, generation: it.generation }
            }
            None => {
                self.slots.push(Slot { value: Some(value), generation: 0, readers: Vec::new() });
                Signal { slot: self.slots.len() - 1, generation: 0 }
            }
        }
    }

    fn live(&self, signal: Signal) -> Option<&Slot<T>> {
        let it = self.slots.get(signal.slot)?;
        (it.generation == signal.generation && it.value.is_some()).then_some(it)
    }

    fn live_mut(&mut self, signal: Signal) -> Result<&mut Slot<T>, Dropped> {
        match self.slots.get_mut(signal.slot) {
            Some(it) if it.generation == signal.generation && it.value.is_some() => Ok(it),
            _ => Err(Dropped(signal)),
        }
    }

    /// Drops a signal and gives back its value. Its readers are not woken:
    /// whoever drops a signal has stopped showing it.
    pub fn drop_signal(&mut self, signal: Signal) -> Result<T, Dropped> {
        let it = self.live_mut(signal)?;
        let value = it.value.take().ok_or(Dropped(signal))?;
        it.readers.clear();
        it.generation = it.generation.wrapping_add(1);
        self.free.push(signal.slot);
        Ok(value)
    }

    /// The value, without subscribing.
    pub fn peek(&self, signal: Signal) -> Option<&T> {
        self.live(signal)?.value.as_ref()
    }

    /// The value, and `reader` is woken by the next write to it.
    pub fn read(&mut self, signal: Signal, reader: Reader) -> Option<&T> {
        let it = self.live_mut(signal).ok()?;
        if !it.readers.contains(&reader) {
            it.readers.push(reader);
        }
        it.value.as_ref()
    }

    /// Replaces the value and wakes its readers. A woken reader reads again
    /// to stay subscribed, so what it depends on can change from run to run.
    pub fn set(&mut self, signal: Signal, value: T) -> Result<(), Dropped> {
        let it = self.live_mut(signal)?;
        it.value = Some(value);
        let readers = std::mem::take(&mut it.readers);
        for reader in readers {
            if !self.woken.contains(&reader) {
                self.woken.push(reader);
            }
        }
        Ok(())
    }

    /// Sets the value to `f` of the old one. `f` is pure, so it is where an
    /// app's own contract goes.
    pub fn update(&mut self, signal: Signal, f: impl FnOnce(&T) -> T) -> Result<(), Dropped> {
        let next = f(self.peek(signal).ok_or(Dropped(signal))?);
        self.set(signal, next)
    }

    /// Forgets every subscription of `reader`, as when a component goes away.
    pub fn unsubscribe(&mut self, reader: Reader) {
        for it in &mut self.slots {
            it.readers.retain(|&r| r != reader);
        }
        self.woken.retain(|&r| r != reader);
    }

    /// The readers woken since the last call, each once, in the order they
    /// were first woken.
    pub fn take_woken(&mut self) -> Vec<Reader> {
        std::mem::take(&mut self.woken)
    }
}
