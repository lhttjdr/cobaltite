//! Token sources (`koopa.core.sources`).
//!
//! A source produces a stream of [`Data`]. Parsers may push data back onto a
//! source with [`Source::unshift`] when they backtrack.

use std::any::Any;
use std::collections::VecDeque;
use std::rc::Rc;

use crate::data::{Data, Tag};

mod chaining;
mod java_chars;
pub mod line_endings;
mod line_splitter;
mod separation;
mod source_bytes;
mod stack;

pub use chaining::{AsReplacing, BashStyleComments, Printing, TagAll};
pub use line_endings::LineEnding;
pub use line_splitter::{canonical_name, from_here, LineSplitter};
pub use separation::{is_java_digit, is_java_letter, EndingHyphens, TokenSeparationLogic, TokenSeparator};
pub use source_bytes::{CharCode, CharCodes, SourceBytes};
pub use stack::StackOfSources;

/// Reads data up to and including the next end of line token (`Sources.getLine`).
/// Returns `None` if the source has no more data.
pub fn get_line(source: &mut dyn Source) -> Option<Vec<Data>> {
    let mut line: Option<Vec<Data>> = None;
    loop {
        let Some(d) = source.next() else {
            return line;
        };
        let eol = matches!(&d, Data::Token(t) if t.has_tag(Tag::END_OF_LINE));
        line.get_or_insert_with(Vec::new).push(d);
        if eol {
            return line;
        }
    }
}

/// The basic tokenizer: lines, tagged as program text, split into tokens
/// (`BasicTokens`).
pub struct BasicTokens;

impl BasicTokens {
    /// `LineSplitter` (default line endings) -> `TagAll(PROGRAM_TEXT_AREA)` ->
    /// `TokenSeparator`.
    pub fn new_source(resource: Option<Rc<str>>, text: &str) -> Box<dyn Source> {
        let line_splitter = LineSplitter::new(resource, text);
        let tag_all = TagAll::new(Box::new(line_splitter), &[Tag::PROGRAM_TEXT_AREA]);
        Box::new(TokenSeparator::new(Box::new(tag_all)))
    }
}

/// [`BasicTokens::new_source`] followed by [`BashStyleComments`]: the
/// tokenizer of the KG and stage grammars (`KGTokens` / `StageTokens`).
pub fn bash_style_tokens(resource: Option<Rc<str>>, text: &str) -> Box<dyn Source> {
    Box::new(BashStyleComments::new(BasicTokens::new_source(resource, text)))
}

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

    /// All sources this one reads from, in the order `find_source` should
    /// search them. Defaults to [`Source::inner`]; only sources reading from
    /// several others (e.g. [`StackOfSources`]) need to override this.
    fn upstream(&mut self) -> Vec<&mut dyn Source> {
        self.inner().into_iter().collect()
    }

    fn as_any_mut(&mut self) -> &mut dyn Any;
}

impl dyn Source {
    /// Finds a source of the given type in this chain of sources
    /// (`Source.getSource(Class)` in Java): this source itself, or else
    /// (depth first) any of its [`upstream`](Source::upstream) sources.
    pub fn find_source<S: Source>(&mut self) -> Option<&mut S> {
        if self.as_any_mut().is::<S>() {
            return self.as_any_mut().downcast_mut::<S>();
        }
        for inner in self.upstream() {
            if let Some(found) = inner.find_source::<S>() {
                return Some(found);
            }
        }
        None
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
