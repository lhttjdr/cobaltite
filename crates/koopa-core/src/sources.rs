//! Token sources (`koopa.core.sources`).
//!
//! A source produces a stream of [`Data`]. Parsers may push data back onto a
//! source with [`Source::unshift`] when they backtrack.

use std::any::Any;
use std::collections::VecDeque;

use crate::data::Data;

pub trait Source: Any {
    /// The next piece of data, or `None` at the end.
    fn next(&mut self) -> Option<Data>;

    /// Push data back to the front of this source.
    fn unshift(&mut self, data: Data);

    /// Release any underlying resources.
    fn close(&mut self) {}

    /// The source this one reads from, if any (for `find_source`).
    fn inner(&mut self) -> Option<&mut dyn Source> {
        None
    }

    fn as_any_mut(&mut self) -> &mut dyn Any;
}

impl dyn Source {
    /// Finds a source of the given type in this chain of sources
    /// (`Source.getSource(Class)` in Java).
    pub fn find_source<S: Source>(&mut self) -> Option<&mut S> {
        if self.as_any_mut().is::<S>() {
            return self.as_any_mut().downcast_mut::<S>();
        }
        match self.inner() {
            Some(inner) => inner.find_source::<S>(),
            None => None,
        }
    }
}

/// Implements the `unshift` buffer shared by most sources
/// (`koopa.core.sources.BasicSource`).
#[derive(Default)]
pub struct Unseen(VecDeque<Data>);

impl Unseen {
    pub fn pop(&mut self) -> Option<Data> {
        self.0.pop_front()
    }

    pub fn push(&mut self, d: Data) {
        self.0.push_front(d)
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

/// A source over a fixed list of data (`ListSource`).
#[derive(Default)]
pub struct ListSource {
    data: VecDeque<Data>,
}

impl ListSource {
    pub fn new(data: impl IntoIterator<Item = Data>) -> ListSource {
        ListSource { data: data.into_iter().collect() }
    }

    pub fn add_all(&mut self, data: impl IntoIterator<Item = Data>) {
        self.data.extend(data)
    }

    pub fn clear(&mut self) {
        self.data.clear()
    }
}

impl Source for ListSource {
    fn next(&mut self) -> Option<Data> {
        self.data.pop_front()
    }

    fn unshift(&mut self, data: Data) {
        self.data.push_front(data)
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

/// A source which never yields anything (`NullSource`).
#[derive(Default)]
pub struct NullSource {
    unseen: Unseen,
}

impl Source for NullSource {
    fn next(&mut self) -> Option<Data> {
        self.unseen.pop()
    }

    fn unshift(&mut self, data: Data) {
        self.unseen.push(data)
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}
