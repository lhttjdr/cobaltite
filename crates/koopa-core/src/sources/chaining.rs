//! Simple chaining sources: `TagAll`, `BashStyleComments`, `AsReplacing`,
//! `Printing`.

use std::any::Any;
use std::rc::Rc;

use super::{Source, Unseen};
use crate::data::{Data, Replaced, Tag};

/// Implements [`Source`] for a chaining source with fields `source` and
/// `unseen` and a method `nxt1`.
macro_rules! chaining_source {
    ($t:ty) => {
        impl Source for $t {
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
                self.source.close()
            }

            fn inner(&mut self) -> Option<&mut dyn Source> {
                Some(self.source.as_mut())
            }

            fn as_any_mut(&mut self) -> &mut dyn Any {
                self
            }
        }
    };
}

/// Tags all tokens coming from the source with the given tags (`TagAll`).
pub struct TagAll {
    source: Box<dyn Source>,
    tags: Vec<Tag>,
    unseen: Unseen,
}

impl TagAll {
    pub fn new(source: Box<dyn Source>, tags: &[Tag]) -> TagAll {
        TagAll { source, tags: tags.to_vec(), unseen: Unseen::default() }
    }

    fn nxt1(&mut self) -> Option<Data> {
        match self.source.next()? {
            Data::Token(t) => Some(Data::Token(t.with_tags(&self.tags))),
            d => Some(d),
        }
    }
}

chaining_source!(TagAll);

/// Marks bash-style comments (from a `#` token up to the end of the line) in
/// the program text as [`Tag::COMMENT`] (`BashStyleComments`).
pub struct BashStyleComments {
    source: Box<dyn Source>,
    in_comment: bool,
    unseen: Unseen,
}

impl BashStyleComments {
    pub fn new(source: Box<dyn Source>) -> BashStyleComments {
        BashStyleComments { source, in_comment: false, unseen: Unseen::default() }
    }

    fn nxt1(&mut self) -> Option<Data> {
        let t = match self.source.next()? {
            Data::Token(t) => t,
            d => return Some(d),
        };
        if !t.has_tag(Tag::PROGRAM_TEXT_AREA) {
            return Some(Data::Token(t));
        }
        if self.in_comment {
            if !t.has_tag(Tag::END_OF_LINE) {
                return Some(Data::Token(t.with_tags(&[Tag::COMMENT]).without_tags(&[Tag::PROGRAM_TEXT_AREA])));
            }
            self.in_comment = false;
            Some(Data::Token(t))
        } else {
            if t.text() != "#" {
                return Some(Data::Token(t));
            }
            self.in_comment = true;
            Some(Data::Token(t.with_tags(&[Tag::COMMENT]).without_tags(&[Tag::PROGRAM_TEXT_AREA])))
        }
    }
}

chaining_source!(BashStyleComments);

/// Marks all tokens as replacing something (`AsReplacing`).
pub struct AsReplacing {
    source: Box<dyn Source>,
    replaced: Rc<Replaced>,
    unseen: Unseen,
}

impl AsReplacing {
    pub fn new(source: Box<dyn Source>, replaced: Rc<Replaced>) -> AsReplacing {
        AsReplacing { source, replaced, unseen: Unseen::default() }
    }

    pub fn replaced(&self) -> &Rc<Replaced> {
        &self.replaced
    }

    fn nxt1(&mut self) -> Option<Data> {
        match self.source.next()? {
            Data::Token(t) => Some(Data::Token(t.as_replacing(Some(&self.replaced)))),
            d => Some(d),
        }
    }
}

chaining_source!(AsReplacing);

/// Prints everything passing through to stdout, with a prefix (`Printing`).
/// The end of the stream is printed as `null`, as in Java.
pub struct Printing {
    source: Box<dyn Source>,
    prefix: String,
    unseen: Unseen,
}

impl Printing {
    pub fn new(source: Box<dyn Source>, prefix: impl Into<String>) -> Printing {
        Printing { source, prefix: prefix.into(), unseen: Unseen::default() }
    }

    fn nxt1(&mut self) -> Option<Data> {
        let data = self.source.next();
        match &data {
            Some(d) => println!("{}{}", self.prefix, d),
            None => println!("{}null", self.prefix),
        }
        data
    }
}

chaining_source!(Printing);
