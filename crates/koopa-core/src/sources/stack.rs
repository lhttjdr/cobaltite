//! `koopa.core.sources.StackOfSources`.

use std::any::Any;

use super::{Source, Unseen};
use crate::data::Data;

/// A stack of sources acting as one. Whenever the top source is depleted it
/// gets closed and popped off the stack, and the next one in line is used.
///
/// [`find_source`](trait.Source.html#method.find_source) searches all sources
/// on the stack, from the bottom up (the order Java uses), following each
/// one's chain of upstream sources before moving to the next.
#[derive(Default)]
pub struct StackOfSources {
    /// Bottom first.
    sources: Vec<Box<dyn Source>>,
    unseen: Unseen,
}

impl StackOfSources {
    pub fn new() -> StackOfSources {
        StackOfSources::default()
    }

    pub fn push(&mut self, source: Box<dyn Source>) {
        self.sources.push(source)
    }

    /// Removes the top source (without closing it) and returns it.
    pub fn pop(&mut self) -> Option<Box<dyn Source>> {
        self.sources.pop()
    }

    /// The top source.
    pub fn peek(&mut self) -> Option<&mut dyn Source> {
        match self.sources.last_mut() {
            Some(s) => Some(s.as_mut()),
            None => None,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.sources.is_empty()
    }

    pub fn len(&self) -> usize {
        self.sources.len()
    }

    fn nxt1(&mut self) -> Option<Data> {
        while let Some(top) = self.sources.last_mut() {
            if let Some(d) = top.next() {
                return Some(d);
            }
            top.close();
            self.sources.pop();
        }
        None
    }
}

impl Source for StackOfSources {
    fn next(&mut self) -> Option<Data> {
        match self.unseen.pop() {
            Some(d) => Some(d),
            None => self.nxt1(),
        }
    }

    fn unshift(&mut self, data: Data) {
        self.unseen.push(data)
    }

    fn close(&mut self) {
        while let Some(mut top) = self.sources.pop() {
            top.close();
        }
    }

    /// The bottom source.
    fn inner(&mut self) -> Option<&mut dyn Source> {
        match self.sources.first_mut() {
            Some(s) => Some(s.as_mut()),
            None => None,
        }
    }

    /// All sources, bottom first.
    fn upstream(&mut self) -> Vec<&mut dyn Source> {
        self.sources.iter_mut().map(|s| s.as_mut() as &mut dyn Source).collect()
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use super::*;
    use crate::data::Tag;
    use crate::sources::{BasicTokens, LineSplitter, TagAll, TokenSeparator};

    #[test]
    fn pops_depleted_sources_and_finds_through_stack() {
        let mut stack = StackOfSources::new();
        stack.push(Box::new(LineSplitter::new(Some(Rc::from("main")), "a\nb")));
        stack.push(Box::new(LineSplitter::new(Some(Rc::from("copy")), "x")));
        let tagged = TagAll::new(Box::new(stack), &[Tag::PROGRAM_TEXT_AREA]);
        let mut chain: Box<dyn Source> = Box::new(TokenSeparator::new(Box::new(tagged)));

        // Bottom first, as in Java.
        let splitter = chain.find_source::<LineSplitter>().unwrap();
        assert_eq!(splitter.resource().map(|r| &**r), Some("main"));
        assert_eq!(chain.find_source::<StackOfSources>().unwrap().len(), 2);

        let texts: Vec<String> = std::iter::from_fn(|| chain.next()).map(|d| d.as_token().unwrap().text().to_string()).collect();
        assert_eq!(texts, vec!["x", "a", "\n", "b"]);
        assert!(chain.find_source::<StackOfSources>().unwrap().is_empty());
        assert!(chain.find_source::<LineSplitter>().is_none());
        assert!(BasicTokens::new_source(None, "").find_source::<LineSplitter>().is_some());
    }
}
